use crate::error::ParseError;
use crate::fields::{
    ExecType, OrdStatus, TAG_CUM_QTY, TAG_EXEC_ID, TAG_EXEC_TYPE, TAG_LAST_PX, TAG_LAST_QTY,
    TAG_LEAVES_QTY, TAG_ORDER_ID, TAG_ORD_STATUS,
};
use crate::parser::{parse_f64, RawMessage};

/// Typed representation of a FIX 4.4 ExecutionReport (35=8) message.
///
/// All `&[u8]` fields are zero-copy slices into the original byte buffer.
#[derive(Debug)]
pub struct ExecutionReport<'a> {
    /// Tag 37 — broker-assigned order identifier
    pub order_id: &'a [u8],
    /// Tag 17 — unique execution identifier
    pub exec_id: &'a [u8],
    /// Tag 39 — current order status
    pub ord_status: OrdStatus,
    /// Tag 150 — describes the nature of the execution
    pub exec_type: ExecType,
    /// Tag 31 — price of the last fill
    pub last_px: f64,
    /// Tag 32 — quantity of the last fill
    pub last_qty: f64,
    /// Tag 14 — total quantity filled so far
    pub cum_qty: f64,
    /// Tag 151 — quantity still open
    pub leaves_qty: f64,
}

impl<'a> TryFrom<RawMessage<'a>> for ExecutionReport<'a> {
    type Error = ParseError;

    fn try_from(msg: RawMessage<'a>) -> Result<Self, Self::Error> {
        let mut order_id: Option<&'a [u8]> = None;
        let mut exec_id: Option<&'a [u8]> = None;
        let mut ord_status: Option<OrdStatus> = None;
        let mut exec_type: Option<ExecType> = None;
        let mut last_px: Option<f64> = None;
        let mut last_qty: Option<f64> = None;
        let mut cum_qty: Option<f64> = None;
        let mut leaves_qty: Option<f64> = None;

        for (tag, val) in msg.fields() {
            // Empty value check
            if val.is_empty() {
                return Err(ParseError::EmptyFieldValue(tag));
            }
            match tag {
                TAG_ORDER_ID if order_id.is_none() => order_id = Some(val),
                TAG_EXEC_ID if exec_id.is_none() => exec_id = Some(val),
                TAG_ORD_STATUS if ord_status.is_none() => {
                    ord_status = Some(OrdStatus::try_from(val)?)
                }
                TAG_EXEC_TYPE if exec_type.is_none() => {
                    exec_type = Some(ExecType::try_from(val)?)
                }
                TAG_LAST_PX if last_px.is_none() => last_px = Some(parse_f64(val)?),
                TAG_LAST_QTY if last_qty.is_none() => last_qty = Some(parse_f64(val)?),
                TAG_CUM_QTY if cum_qty.is_none() => cum_qty = Some(parse_f64(val)?),
                TAG_LEAVES_QTY if leaves_qty.is_none() => leaves_qty = Some(parse_f64(val)?),
                _ => {}
            }
        }

        Ok(ExecutionReport {
            order_id: order_id.ok_or(ParseError::MissingRequiredField(TAG_ORDER_ID))?,
            exec_id: exec_id.ok_or(ParseError::MissingRequiredField(TAG_EXEC_ID))?,
            ord_status: ord_status.ok_or(ParseError::MissingRequiredField(TAG_ORD_STATUS))?,
            exec_type: exec_type.ok_or(ParseError::MissingRequiredField(TAG_EXEC_TYPE))?,
            last_px: last_px.ok_or(ParseError::MissingRequiredField(TAG_LAST_PX))?,
            last_qty: last_qty.ok_or(ParseError::MissingRequiredField(TAG_LAST_QTY))?,
            cum_qty: cum_qty.ok_or(ParseError::MissingRequiredField(TAG_CUM_QTY))?,
            leaves_qty: leaves_qty.ok_or(ParseError::MissingRequiredField(TAG_LEAVES_QTY))?,
        })
    }
}
