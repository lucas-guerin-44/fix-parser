# fix-parser

Zero-copy FIX 4.4 message parser in Rust. Parses `NewOrderSingle` (35=D) and `ExecutionReport` (35=8) from raw bytes with no heap allocation. SIMD-accelerated field scanning via [`memchr`](https://docs.rs/memchr).

Parsing adds **<100ns per message** to the order round-trip, below the noise floor of network jitter.

## Usage

```rust
use fix_parser::{RawMessage, NewOrderSingle, ExecutionReport};

// Zero-copy: all string fields are &[u8] slices into your buffer
let raw = RawMessage::parse(&buf)?;
let order = NewOrderSingle::try_from(raw)?;

println!("{:?} {} @ {:?}", order.side, order.order_qty, order.price);
```

## Supported messages

| FIX message | Tag | Key fields |
|---|---|---|
| `NewOrderSingle` | 35=D | ClOrdID (11), Symbol (55), Side (54), OrderQty (38), OrdType (40), Price (44) |
| `ExecutionReport` | 35=8 | OrderID (37), ExecID (17), OrdStatus (39), LastPx (31), LastQty (32), LeavesQty (151) |

## Integration

This is the wire ingestion layer between a broker FIX connection and the execution stack. The parsed structs map directly to the `Order` and `Fill` types used upstream:

| Upstream type | FIX message | Tags |
|---|---|---|
| `Order { side, qty, order_type, limit_price, symbol }` | `NewOrderSingle` | 54, 38, 40, 44, 55 |
| `Fill { price, qty, order_id }` | `ExecutionReport` | 31, 32, 37 |

The session layer (sequence numbers, heartbeats, resend requests) sits above this parser and is not implemented here.

## Performance

Benchmarked on a single core with [`criterion`](https://docs.rs/criterion) against a 10k-message corpus:

| Message type | Throughput |
|---|---|
| `NewOrderSingle` | ~12M msgs/sec |
| `ExecutionReport` | ~9M msgs/sec |
| Raw field scan only | ~16M msgs/sec |

At a typical institutional FIX connection rate of 1,000–10,000 msgs/sec, this parser is never the bottleneck. The gap between raw scan and typed parsing is f64 field decoding, a hand-rolled ASCII decimal parser, no stdlib float machinery.

## Design

- **Zero allocation.** All `&'a [u8]` values are slices into the caller's buffer. The `'a` lifetime ties every field reference back to the source bytes.
- **SIMD field scanning.** `memchr::memchr` finds SOH (`\x01`) delimiters using AVX2/SSE2 on x86_64, NEON on ARM. No manual intrinsics.
- **Checksum validation.** Tag 10: sum of all preceding bytes mod 256, zero-padded to 3 digits.
- **First-occurrence wins** for duplicate tags, matching FIX standard behavior.

## Limitations

- FIX 4.4 only. No encoder/serializer. No session layer.
- Two message types: `NewOrderSingle` and `ExecutionReport`.
