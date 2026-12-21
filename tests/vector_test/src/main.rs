// Copyright 2026 The hdrhistogram-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use hdrhistogram::iterators::IterationValue;
use hdrhistogram::{AdditionError, CreationError, Histogram, RecordError, SubtractionError};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn bits(x: f64) -> u64 {
    if x.is_nan() { 0 } else { x.to_bits() }
}

fn digest<I: Iterator<Item = IterationValue>>(items: I) -> Vec<u64> {
    let mut count = 0;
    let mut all = 0;
    for item in items {
        count += 1;
        all = mix(all, item.value_iterated_to());
        all = mix(all, item.count_at_value());
        all = mix(all, item.count_since_last_iteration());
        all = mix(all, bits(item.quantile()));
        all = mix(all, bits(item.percentile()));
    }
    vec![count, all]
}

fn creation(made: Result<Histogram, CreationError>, into: &mut Histogram) -> Vec<u64> {
    match made {
        Ok(h) => {
            *into = h;
            vec![0]
        }
        Err(CreationError::LowIsZero) => vec![1],
        Err(CreationError::LowExceedsMax) => vec![2],
        Err(CreationError::HighLessThanTwiceLow) => vec![3],
        Err(CreationError::SigFigExceedsMax) => vec![4],
        Err(CreationError::CannotRepresentSigFigBeyondLow) => vec![5],
        Err(CreationError::UsizeTypeTooSmall) => vec![6],
    }
}

fn recorded(result: Result<(), RecordError>) -> Vec<u64> {
    match result {
        Ok(()) => vec![0],
        Err(RecordError::ValueOutOfRangeResizeDisabled) => vec![1],
        Err(RecordError::ResizeFailedUsizeTypeTooSmall) => vec![2],
    }
}

fn added(result: Result<(), AdditionError>) -> Vec<u64> {
    match result {
        Ok(()) => vec![0],
        Err(AdditionError::OtherAddendValueExceedsRange) => vec![1],
        Err(AdditionError::ResizeFailedUsizeTypeTooSmall) => vec![2],
    }
}

fn subtracted(result: Result<(), SubtractionError>) -> Vec<u64> {
    match result {
        Ok(()) => vec![0],
        Err(SubtractionError::SubtrahendValueExceedsMinuendRange) => vec![1],
        Err(SubtractionError::SubtrahendCountExceedsMinuendCount) => vec![2],
    }
}

fn all(h: &Histogram) -> Vec<u64> {
    vec![
        h.len(),
        h.min(),
        h.max(),
        h.min_nz(),
        h.high(),
        h.distinct_values() as u64,
        h.buckets() as u64,
        h.low(),
        h.sigfig() as u64,
        h.is_auto_resize() as u64,
        bits(h.mean()),
        bits(h.stdev()),
    ]
}

fn value(h: &Histogram, v: u64) -> Vec<u64> {
    vec![
        h.lowest_equivalent(v),
        h.highest_equivalent(v),
        h.median_equivalent(v),
        h.next_non_equivalent(v),
        h.equivalent_range(v),
        h.count_at(v),
        bits(h.quantile_below(v)),
        bits(h.percentile_below(v)),
    ]
}

// What this library gives for a case.
fn answer(slots: &mut Vec<Histogram>, op: u8, s: usize, a: u64, b: u64, c: u64) -> Vec<u64> {
    match op {
        b'n' => creation(Histogram::new_with_bounds(a, b, c as u8), &mut slots[s]),
        b'N' => creation(Histogram::new(a as u8), &mut slots[s]),
        b'a' => {
            slots[s].auto(a == 1);
            Vec::new()
        }
        b'r' => recorded(slots[s].record_n(a, b)),
        b'o' => recorded(slots[s].record(a)),
        b's' => {
            if b == 1 { slots[s].saturating_record(a) } else { slots[s].saturating_record_n(a, b) }
            Vec::new()
        }
        b'c' => {
            if b == 1 { recorded(slots[s].record_correct(a, c)) } else { recorded(slots[s].record_n_correct(a, b, c)) }
        }
        b'A' => {
            let other = slots[a as usize].clone();
            added(slots[s].add(&other))
        }
        b'S' => {
            let other = slots[a as usize].clone();
            subtracted(slots[s].subtract(&other))
        }
        b'T' => {
            let other = slots[a as usize].clone();
            added(slots[s].set_to(&other))
        }
        b'F' => {
            let made = Histogram::new_from(&slots[a as usize]);
            slots[s] = made;
            Vec::new()
        }
        b'C' => {
            let made = slots[a as usize].clone();
            slots[s] = made;
            Vec::new()
        }
        b'=' => vec![(slots[s] == slots[a as usize]) as u64],
        b'z' => {
            slots[s].clear();
            Vec::new()
        }
        b'Z' => {
            slots[s].reset();
            Vec::new()
        }
        b'?' => all(&slots[s]),
        b'e' => value(&slots[s], a),
        b'b' => vec![slots[s].count_between(a, b)],
        b'q' => vec![slots[s].value_at_quantile(f64::from_bits(a))],
        b'p' => vec![slots[s].value_at_percentile(f64::from_bits(a))],
        b'i' => digest(slots[s].iter_recorded()),
        b'l' => digest(slots[s].iter_all()),
        b'L' => digest(slots[s].iter_linear(a)),
        b'G' => digest(slots[s].iter_log(a, f64::from_bits(b))),
        _ => vec![slots[s].len(), slots[s].count_at(a)],
    }
}

// What the Rust crate answers otherwise. The page has the list under "How it differs".
fn differences() -> bool {
    let mut top = Histogram::new(3).unwrap();
    top.record(u64::MAX).unwrap();
    let mut good = top.max() == u64::MAX && top.high() == u64::MAX && top.value_at_quantile(1.0) == u64::MAX;
    let copy = top.clone();
    good &= top.add(&copy) == Ok(()) && top.len() == 2;
    good &= top.subtract(&copy) == Ok(()) && top == copy;

    let mut many = Histogram::new_with_max(1000, 2).unwrap();
    many.record_n(5, (1 << 53) + 3).unwrap();
    good &= many.value_at_quantile(1.0) == 5;
    many.record_n(7, u64::MAX).unwrap();
    good &= many.len() == u64::MAX && many.value_at_quantile(0.0) == 5 && many.value_at_quantile(1.0) == 7;

    let mut few = Histogram::new_with_bounds(1000, 100_000, 1).unwrap();
    good &= few == few.clone() && few.max() == 0;
    few.record_n(5000, 0).unwrap();
    good &= few.is_empty() && few.max() == 0 && few.min_nz() == u64::MAX;
    few.record(0).unwrap();
    good &= few.max() == 511 && few.value_at_quantile(1.0) == 511 && few.min() == 0;
    few.reset();
    good &= few.max() == 0 && few == Histogram::new_with_bounds(1000, 100_000, 1).unwrap();

    // Nothing changes if there are too few to subtract.
    few.record_n(2000, 5).unwrap();
    few.record_n(9000, 1).unwrap();
    let before = few.clone();
    let mut more = few.clone();
    more.record(9000).unwrap();
    good &= few.subtract(&more) == Err(SubtractionError::SubtrahendCountExceedsMinuendCount) && few == before;

    let edge = Histogram::new_with_bounds((1 << 62) - 1, 1 << 63, 0).unwrap();
    good && edge.lowest_equivalent((1 << 62) - 1) == 1 << 61
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    if differences() {
        passed += 1;
    } else {
        failed += 1;
        println!("wrong: an answer that is meant to differ from the Rust crate's");
    }
    let mut slots = Vec::new();
    for _ in 0..4 {
        slots.push(Histogram::new(0).unwrap());
    }
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = data[from];
        let (s, next) = number(&data, from + 2);
        let (a, next) = number(&data, next);
        let (b, next) = number(&data, next);
        let (c, next) = number(&data, next);
        // After the colon
        let mut at = next + 1;
        let results = answer(&mut slots, op, s as usize, a, b, c);
        let mut same = true;
        for i in 0..results.len() {
            let (expected, next) = number(&data, at + 1);
            same = same && expected == results[i];
            at = next - 1;
        }
        if same && data[at] == b'\n' {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, of kind {}: {:?}", line, op as char, results);
            }
        }
        while data[at] != b'\n' {
            at += 1;
        }
        from = at + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
