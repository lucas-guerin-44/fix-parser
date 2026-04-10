use fix_parser::{ParseError, RawMessage};

// ---------------------------------------------------------------------------
// Helper: build a syntactically valid FIX message with a correct checksum.
// ---------------------------------------------------------------------------
fn build_fix_message(fields: &[&[u8]]) -> Vec<u8> {
    let body_fields = &fields[2..];
    let body: Vec<u8> = body_fields
        .iter()
        .flat_map(|f| f.iter().chain(b"\x01".iter()))
        .copied()
        .collect();
    let body_len = body.len();

    let header: Vec<u8> = [fields[0], format!("9={}", body_len).as_bytes()]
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

fn valid_nos_fields() -> Vec<&'static [u8]> {
    vec![
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=D",
        b"11=ORD001",
        b"55=AAPL",
        b"54=1",
        b"38=100",
        b"40=1",
    ]
}

// ---------------------------------------------------------------------------
// A correctly-formed message should pass checksum validation.
// ---------------------------------------------------------------------------

#[test]
fn test_valid_checksum_passes() {
    let fields = valid_nos_fields();
    let msg = build_fix_message(&fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    raw.validate_checksum().expect("valid checksum should pass");
}

// ---------------------------------------------------------------------------
// Flip one byte in the body → checksum should no longer match.
// ---------------------------------------------------------------------------

#[test]
fn test_modified_byte_fails_checksum() {
    let fields = valid_nos_fields();
    let mut msg = build_fix_message(&fields);

    // Corrupt a byte in the middle of the message (after the header).
    // We pick a byte that is definitely in the body, not the checksum field.
    let corrupt_idx = 20; // well within the header/body area
    msg[corrupt_idx] ^= 0xFF; // flip all bits

    let raw = RawMessage::parse(&msg).expect("parse still succeeds (just bad checksum)");
    let err = raw.validate_checksum().expect_err("should fail checksum");
    assert!(matches!(err, ParseError::InvalidChecksum { .. }));
}

// ---------------------------------------------------------------------------
// Conformance fixture: load from disk and verify checksum.
// ---------------------------------------------------------------------------

#[test]
fn test_conformance_nos_checksum() {
    let bytes = std::fs::read("tests/conformance/new_order_single.txt")
        .expect("fixture missing");
    let raw = RawMessage::parse(&bytes).expect("parse failed");
    raw.validate_checksum().expect("NOS fixture checksum failed");
}

#[test]
fn test_conformance_er_checksum() {
    let bytes = std::fs::read("tests/conformance/execution_report.txt")
        .expect("fixture missing");
    let raw = RawMessage::parse(&bytes).expect("parse failed");
    raw.validate_checksum().expect("ER fixture checksum failed");
}
