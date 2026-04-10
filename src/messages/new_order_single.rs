use crate::error::ParseError;
use crate::fields::{
    OrdType, Side, TAG_CL_ORD_ID, TAG_ORDER_QTY, TAG_ORD_TYPE, TAG_PRICE, TAG_STOP_PX, TAG_SYMBOL,
    TAG_SIDE,
};
use crate::parser::{parse_f64, RawMessage};

/// Typed representation of a FIX 4.4 NewOrderSingle (35=D) message.
///
/// All `&[u8]` fields are zero-copy slices into the original byte buffer.
#[derive(Debug)]
pub struct NewOrderSingle<'a> {
    /// Tag 11 — client order identifier
    pub cl_ord_id: &'a [u8],
    /// Tag 55 — instrument symbol
    pub symbol: &'a [u8],
    /// Tag 54 — buy or sell
    pub side: Side,
    /// Tag 38 — order quantity
    pub order_qty: f64,
    /// Tag 40 — order type (Market / Limit / Stop)
    pub ord_type: OrdType,
    /// Tag 44 — limit price (required when OrdType=Limit)
    pub price: Option<f64>,
    /// Tag 99 — stop price (required when OrdType=Stop)
    pub stop_px: Option<f64>,
}

impl<'a> TryFrom<RawMessage<'a>> for NewOrderSingle<'a> {
    type Error = ParseError;

    fn try_from(msg: RawMessage<'a>) -> Result<Self, Self::Error> {
        let mut cl_ord_id: Option<&'a [u8]> = None;
        let mut symbol: Option<&'a [u8]> = None;
        let mut side: Option<Side> = None;
        let mut order_qty: Option<f64> = None;
        let mut ord_type: Option<OrdType> = None;
        let mut price: Option<f64> = None;
        let mut stop_px: Option<f64> = None;

        for (tag, val) in msg.fields() {
            // Empty value check
            if val.is_empty() {
                return Err(ParseError::EmptyFieldValue(tag));
            }
            match tag {
                TAG_CL_ORD_ID if cl_ord_id.is_none() => cl_ord_id = Some(val),
                TAG_SYMBOL if symbol.is_none() => symbol = Some(val),
                TAG_SIDE if side.is_none() => side = Some(Side::try_from(val)?),
                TAG_ORDER_QTY if order_qty.is_none() => order_qty = Some(parse_f64(val)?),
                TAG_ORD_TYPE if ord_type.is_none() => ord_type = Some(OrdType::try_from(val)?),
                TAG_PRICE if price.is_none() => price = Some(parse_f64(val)?),
                TAG_STOP_PX if stop_px.is_none() => stop_px = Some(parse_f64(val)?),
                _ => {}
            }
        }

        let cl_ord_id = cl_ord_id.ok_or(ParseError::MissingRequiredField(TAG_CL_ORD_ID))?;
        let symbol = symbol.ok_or(ParseError::MissingRequiredField(TAG_SYMBOL))?;
        let side = side.ok_or(ParseError::MissingRequiredField(TAG_SIDE))?;
        let order_qty = order_qty.ok_or(ParseError::MissingRequiredField(TAG_ORDER_QTY))?;
        let ord_type = ord_type.ok_or(ParseError::MissingRequiredField(TAG_ORD_TYPE))?;

        // Conditional validation: Limit orders require a price
        if ord_type == OrdType::Limit && price.is_none() {
            return Err(ParseError::ConditionalFieldMissing(TAG_PRICE));
        }

        Ok(NewOrderSingle {
            cl_ord_id,
            symbol,
            side,
            order_qty,
            ord_type,
            price,
            stop_px,
        })
    }
}
