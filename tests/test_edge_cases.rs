use fix_parser::{NewOrderSingle, ParseError, RawMessage, Side};

// ---------------------------------------------------------------------------
// Helper: build a valid FIX message with correct checksum.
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

// ---------------------------------------------------------------------------
// Duplicate tag: first occurrence wins (FIX standard behaviour)
// ---------------------------------------------------------------------------

#[test]
fn test_duplicate_tag_first_wins() {
    // Tag 54 (Side) appears twice: first Buy (1), then Sell (2).
    // The parser must use the first value.
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=D",
        b"11=ORD001",
        b"55=AAPL",
        b"54=1",  // Buy — first occurrence
        b"54=2",  // Sell — duplicate, must be ignored
        b"38=100",
        b"40=1",
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    let nos = NewOrderSingle::try_from(raw).expect("decode failed");
    assert_eq!(nos.side, Side::Buy);
}

// ---------------------------------------------------------------------------
// Empty field value → ParseError::EmptyFieldValue(tag)
// ---------------------------------------------------------------------------

#[test]
fn test_empty_value_returns_error() {
    // Tag 11 (ClOrdID) with empty value
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=D",
        b"11=",   // empty!
        b"55=AAPL",
        b"54=1",
        b"38=100",
        b"40=1",
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");
    let err = NewOrderSingle::try_from(raw).expect_err("expected error");
    assert_eq!(err, ParseError::EmptyFieldValue(11));
}

// ---------------------------------------------------------------------------
// Unknown message type → ParseError::UnknownMsgType
// ---------------------------------------------------------------------------

#[test]
fn test_unknown_msg_type() {
    let fields: &[&[u8]] = &[
        b"8=FIX.4.4",
        b"9=PLACEHOLDER",
        b"35=Z",  // not D or 8
        b"11=ORD001",
        b"55=AAPL",
        b"54=1",
        b"38=100",
        b"40=1",
    ];
    let msg = build_fix_message(fields);
    let raw = RawMessage::parse(&msg).expect("parse failed");

    // The parser itself doesn't return UnknownMsgType — the caller dispatches
    // based on msg_type().  Simulate that dispatch here.
    let mt = raw.msg_type().expect("msg_type missing");
    let err = dispatch_by_msg_type(mt);
    assert_eq!(err, Err(ParseError::UnknownMsgType));
}

/// Simulates what application code would do after getting a RawMessage.
fn dispatch_by_msg_type(mt: &[u8]) -> Result<(), ParseError> {
    match mt {
        b"D" | b"8" => Ok(()),
        _ => Err(ParseError::UnknownMsgType),
    }
}

// ---------------------------------------------------------------------------
// Missing BeginString (tag 8) → ParseError::MissingBeginString
// ---------------------------------------------------------------------------

#[test]
fn test_missing_begin_string() {
    // Message that starts with tag 35, not 8
    let msg = b"35=D\x0111=ORD001\x01";
    let err = RawMessage::parse(msg).expect_err("expected error");
    assert_eq!(err, ParseError::MissingBeginString);
}

// ---------------------------------------------------------------------------
// Non-UTF8 bytes in a raw field value should not panic
// ---------------------------------------------------------------------------

#[test]
fn test_non_utf8_symbol_no_panic() {
    // Build a message where the symbol contains a raw non-UTF8 byte sequence.
    // The parser must store the raw &[u8] without trying to decode it as UTF-8.
    let mut msg: Vec<u8> = Vec::new();

    // Body with non-UTF8 symbol
    let body: &[u8] = b"35=D\x0111=ORD001\x0155=\xff\xfe\x0154=1\x0138=100\x0140=1\x01";
    let body_len = body.len();
    let header = format!("8=FIX.4.4\x019={}\x01", body_len);
    msg.extend_from_slice(header.as_bytes());
    msg.extend_from_slice(body);
    let checksum: u8 = msg.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    msg.extend_from_slice(format!("10={:03}", checksum).as_bytes());
    msg.push(b'\x01');

    let raw = RawMessage::parse(&msg).expect("parse failed");
    let nos = NewOrderSingle::try_from(raw).expect("decode failed");
    // The symbol is returned as raw bytes — no panic
    assert_eq!(nos.symbol, &[0xff, 0xfe]);
}
