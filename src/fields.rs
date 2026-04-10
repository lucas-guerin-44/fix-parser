use crate::error::ParseError;

// Standard FIX header tags
pub const TAG_BEGIN_STRING: u32 = 8;
pub const TAG_BODY_LENGTH: u32 = 9;
pub const TAG_MSG_TYPE: u32 = 35;
pub const TAG_CHECKSUM: u32 = 10;

// NewOrderSingle / ExecutionReport shared
pub const TAG_CL_ORD_ID: u32 = 11;
pub const TAG_SYMBOL: u32 = 55;
pub const TAG_SIDE: u32 = 54;
pub const TAG_ORDER_QTY: u32 = 38;
pub const TAG_ORD_TYPE: u32 = 40;
pub const TAG_PRICE: u32 = 44;
pub const TAG_STOP_PX: u32 = 99;

// ExecutionReport specific
pub const TAG_ORDER_ID: u32 = 37;
pub const TAG_EXEC_ID: u32 = 17;
pub const TAG_ORD_STATUS: u32 = 39;
pub const TAG_EXEC_TYPE: u32 = 150;
pub const TAG_LAST_PX: u32 = 31;
pub const TAG_LAST_QTY: u32 = 32;
pub const TAG_CUM_QTY: u32 = 14;
pub const TAG_LEAVES_QTY: u32 = 151;

// -----------------------------------------------------------------------
// Enums
// -----------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Side {
    Buy,
    Sell,
}

impl TryFrom<&[u8]> for Side {
    type Error = ParseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            b"1" => Ok(Side::Buy),
            b"2" => Ok(Side::Sell),
            _ => Err(ParseError::InvalidFieldFormat),
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum OrdType {
    Market,
    Limit,
    Stop,
}

impl TryFrom<&[u8]> for OrdType {
    type Error = ParseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            b"1" => Ok(OrdType::Market),
            b"2" => Ok(OrdType::Limit),
            b"3" => Ok(OrdType::Stop),
            _ => Err(ParseError::InvalidFieldFormat),
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum OrdStatus {
    New,
    PartialFill,
    Filled,
    Cancelled,
    Rejected,
}

impl TryFrom<&[u8]> for OrdStatus {
    type Error = ParseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            b"0" => Ok(OrdStatus::New),
            b"1" => Ok(OrdStatus::PartialFill),
            b"2" => Ok(OrdStatus::Filled),
            b"4" => Ok(OrdStatus::Cancelled),
            b"8" => Ok(OrdStatus::Rejected),
            _ => Err(ParseError::InvalidFieldFormat),
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ExecType {
    New,
    PartialFill,
    Fill,
    Cancelled,
    Rejected,
    Trade,
}

impl TryFrom<&[u8]> for ExecType {
    type Error = ParseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            b"0" => Ok(ExecType::New),
            b"1" => Ok(ExecType::PartialFill),
            b"2" => Ok(ExecType::Fill),
            b"4" => Ok(ExecType::Cancelled),
            b"8" => Ok(ExecType::Rejected),
            b"F" => Ok(ExecType::Trade),
            _ => Err(ParseError::InvalidFieldFormat),
        }
    }
}
