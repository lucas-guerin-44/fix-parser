use fix_parser::{NewOrderSingle, OrdType, ParseError, RawMessage, Side};

/// Load the conformance fixture and return it as a Vec<u8>.
fn load_nos_fixture() -> Vec<u8> {
    // The file contains raw bytes including literal SOH (\x01) delimiters.
    std::fs::read("tests/conformance/new_order_single.txt")
        .expect("conformance fixture not found")
}

// ---------------------------------------------------------------------------
// Happy-path: parse the conformance fixture
// ---------------------------------------------------------------------------

#[test]
fn test_parse_conformance_nos() {
    let raw_bytes = load_nos_fixture();
    let raw = RawMessage::parse(&raw_bytes).expect("parse failed");

    // Validate checksum
    raw.validate_checksum().expect("checksum validation failed");

    // Message type must be D
    assert_eq!(raw.msg_type().expect("no msg type"), b"D");

    let nos = NewOrderSingle::try_from(raw).expect("NOS decode failed");

    assert_eq!(nos.cl_ord_id, b"ORD001");
    assert_eq!(nos.symbol, b"AAPL");
    assert_eq!(nos.side, Side::Buy);
    assert!((nos.order_qty - 100.0).abs() < f64::EPSILON);
    assert_eq!(nos.ord_type, OrdType::Limit);
    assert!(nos.price.is_some());
    assert!((nos.price.unwrap() - 150.50).abs() < 1e-9);
    assert!(nos.stop_px.is_none());
}

// ---------------------------------------------------------------------------
// Error: missing required field (cl_ord_id = tag 11)
// ---------------------------------------------------------------------------

#[test]
fn test_missing_required_field() {
    // Message without tag 11
    // Recompute checksum for this trimmed message
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=D",
        b"55=AAPL",
        b"54=1",
        b"38=100",
        b"40=1", // Market — no price required
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    let err = NewOrderSingle::try_from(raw).expect_err("expected error");
    assert_eq!(err, ParseError::MissingRequiredField(11));
}

// ---------------------------------------------------------------------------
// Error: Limit order without price (tag 44) → ConditionalFieldMissing
// ---------------------------------------------------------------------------

#[test]
fn test_limit_order_missing_price() {
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=D",
        b"11=ORD002",
        b"55=MSFT",
        b"54=2",
        b"38=50",
        b"40=2", // Limit — price required but absent
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    let err = NewOrderSingle::try_from(raw).expect_err("expected error");
    assert_eq!(err, ParseError::ConditionalFieldMissing(44));
}

// ---------------------------------------------------------------------------
// Helper: build a valid FIX message (correct body length + checksum)
// ---------------------------------------------------------------------------

fn build_fix_message(fields: &[&[u8]]) -> Vec<u8> {
    // Separate header (8, 9) from body fields
    let body_fields = &fields[2..]; // skip 8= and 9=
    let body: Vec<u8> = body_fields
        .iter()
        .flat_map(|f| f.iter().chain(b"\x01".iter()))
        .copied()
        .collect();
    let body_len = body.len();

    let header: Vec<u8> = [
        fields[0], // 8=FIX.4.4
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
