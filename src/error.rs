#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingRequiredField(u32),
    InvalidChecksum { expected: u8, actual: u8 },
    UnknownMsgType,
    ConditionalFieldMissing(u32),
    EmptyFieldValue(u32),
    InvalidTagFormat,
    InvalidFieldFormat,
    MissingBeginString,
}
