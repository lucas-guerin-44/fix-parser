use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fix_parser::{ExecutionReport, NewOrderSingle, RawMessage};

// ---------------------------------------------------------------------------
// Corpus generators
// ---------------------------------------------------------------------------

fn build_fix_message(body_fields: &[&[u8]]) -> Vec<u8> {
    let body: Vec<u8> = body_fields
        .iter()
        .flat_map(|f| f.iter().chain(b"\x01".iter()))
        .copied()
        .collect();
    let body_len = body.len();

    let header = format!("8=FIX.4.4\x019={}\x01", body_len);
    let mut msg: Vec<u8> = header.into_bytes();
    msg.extend_from_slice(&body);

    let checksum: u8 = msg.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    msg.extend_from_slice(format!("10={:03}", checksum).as_bytes());
    msg.push(b'\x01');
    msg
}

fn generate_nos_corpus(n: usize) -> Vec<Vec<u8>> {
    let mut corpus = Vec::with_capacity(n);
    for i in 0..n {
        let cl_ord_id = format!("ORD{:08}", i);
        let qty = format!("{}", 100 + (i % 900));
        let price = format!("{:.2}", 100.0 + (i % 500) as f64 * 0.01);
        let side: &[u8] = if i % 2 == 0 { b"1" } else { b"2" };

        let fields: Vec<Vec<u8>> = vec![
            format!("35=D").into_bytes(),
            format!("11={}", cl_ord_id).into_bytes(),
            b"55=AAPL".to_vec(),
            [b"54=", side].concat(),
            format!("38={}", qty).into_bytes(),
            b"40=2".to_vec(),
            format!("44={}", price).into_bytes(),
        ];

        let field_refs: Vec<&[u8]> = fields.iter().map(|v| v.as_slice()).collect();
        corpus.push(build_fix_message(&field_refs));
    }
    corpus
}

fn generate_er_corpus(n: usize) -> Vec<Vec<u8>> {
    let mut corpus = Vec::with_capacity(n);
    for i in 0..n {
        let order_id = format!("BRK{:08}", i);
        let exec_id = format!("EXC{:08}", i);
        let last_px = format!("{:.2}", 100.0 + (i % 500) as f64 * 0.01);
        let qty = format!("{}", 100 + (i % 900));

        let fields: Vec<Vec<u8>> = vec![
            b"35=8".to_vec(),
            format!("37={}", order_id).into_bytes(),
            format!("17={}", exec_id).into_bytes(),
            b"39=2".to_vec(),
            b"150=F".to_vec(),
            format!("31={}", last_px).into_bytes(),
            format!("32={}", qty).into_bytes(),
            format!("14={}", qty).into_bytes(),
            b"151=0".to_vec(),
        ];

        let field_refs: Vec<&[u8]> = fields.iter().map(|v| v.as_slice()).collect();
        corpus.push(build_fix_message(&field_refs));
    }
    corpus
}

// ---------------------------------------------------------------------------
// Benchmarks
// ---------------------------------------------------------------------------

fn bench_parse_nos(c: &mut Criterion) {
    let corpus = generate_nos_corpus(10_000);
    c.bench_function("parse_new_order_single", |b| {
        b.iter(|| {
            for msg in &corpus {
                let raw = RawMessage::parse(black_box(msg)).unwrap();
                let _ = NewOrderSingle::try_from(raw).unwrap();
            }
        })
    });
}

fn bench_parse_er(c: &mut Criterion) {
    let corpus = generate_er_corpus(10_000);
    c.bench_function("parse_execution_report", |b| {
        b.iter(|| {
            for msg in &corpus {
                let raw = RawMessage::parse(black_box(msg)).unwrap();
                let _ = ExecutionReport::try_from(raw).unwrap();
            }
        })
    });
}

fn bench_raw_parse_only(c: &mut Criterion) {
    let corpus = generate_nos_corpus(10_000);
    c.bench_function("raw_parse_only", |b| {
        b.iter(|| {
            for msg in &corpus {
                let raw = RawMessage::parse(black_box(msg)).unwrap();
                // Just iterate fields without building the typed struct
                let _ = raw.fields().count();
            }
        })
    });
}

criterion_group!(benches, bench_parse_nos, bench_parse_er, bench_raw_parse_only);
criterion_main!(benches);
