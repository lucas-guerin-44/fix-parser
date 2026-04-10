use fix_parser::{ExecutionReport, ExecType, OrdStatus, ParseError, RawMessage};

fn load_er_fixture() -> Vec<u8> {
    std::fs::read("tests/conformance/execution_report.txt")
        .expect("conformance fixture not found")
}

// ---------------------------------------------------------------------------
// Happy-path: parse the conformance fixture
// ---------------------------------------------------------------------------

#[test]
fn test_parse_conformance_er() {
    let raw_bytes = load_er_fixture();
    let raw = RawMessage::parse(&raw_bytes).expect("parse failed");

    raw.validate_checksum().expect("checksum failed");
    assert_eq!(raw.msg_type().expect("no msg type"), b"8");

    let er = ExecutionReport::try_from(raw).expect("ER decode failed");

    assert_eq!(er.order_id, b"BRKORD001");
    assert_eq!(er.exec_id, b"EXEC001");
    assert_eq!(er.ord_status, OrdStatus::Filled);
    assert_eq!(er.exec_type, ExecType::Trade);
    assert!((er.last_px - 150.50).abs() < 1e-9);
    assert!((er.last_qty - 100.0).abs() < f64::EPSILON);
    assert!((er.cum_qty - 100.0).abs() < f64::EPSILON);
    assert!((er.leaves_qty - 0.0).abs() < f64::EPSILON);
}

// ---------------------------------------------------------------------------
// Error: missing required field (exec_id = tag 17)
// ---------------------------------------------------------------------------

#[test]
fn test_missing_exec_id() {
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=8",
        b"37=BRKORD001",
        // tag 17 (ExecID) intentionally absent
        b"39=2",
        b"150=F",
        b"31=150.50",
        b"32=100",
        b"14=100",
        b"151=0",
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    let err = ExecutionReport::try_from(raw).expect_err("expected error");
    assert_eq!(err, ParseError::MissingRequiredField(17));
}

// ---------------------------------------------------------------------------
// Helper
// ---------------------------------------------------------------------------

fn build_fix_message(fields: &[&[u8]]) -> Vec<u8> {
    let body_fields = &fields[2..];
    let body: Vec<u8> = body_fields
        .iter()
        .flat_map(|f| f.iter().chain(b"\x01".iter()))
        .copied()
        .collect();
    let body_len = body.len();

    let header: Vec<u8> = [
        fields[0],
        format!("9={}", body_len).as_bytes(),
    ]
    .iter()
    .flat_map(|f| f.iter().chain(b"\x01".iter()))
    .copied()
    .collect();

    let mut msg: Vec<u8> = header;
    msg.extend_from_slice(&body);

    let checksum: u8 = msg.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    msg.extend_from_slice(format!("10={:03}", checksum).as_bytes());
    msg.push(b'\x01');
    msg
}
