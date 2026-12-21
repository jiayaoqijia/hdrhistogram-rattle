// Copyright 2026 The hdrhistogram-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `hdrhistogram`, with which it compares: see README.md. There
// `Histogram` is its `Histogram<u64>`.

use crate::Histogram;
use std::hint::black_box;
use std::time::Instant;

// Like answer times in microseconds: most from 100 to 2,000, and a few up to 60 million.
fn times(len: usize) -> Vec<u64> {
    let mut state: u64 = 20261221;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 24
    };
    let mut all: Vec<u64> = Vec::new();
    for _ in 0..len {
        let usual = 100 + next() % 900 + next() % 1000;
        all.push(if next() % 100 == 0 { usual * (1 + next() % 30000) } else { usual });
    }
    all
}

const RUNS: usize = 25;

fn report(name: &str, digits: u8, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<20} {} digits {:>9}.{:02} ns", name, digits, hundredths / 100, hundredths % 100);
}

fn one(digits: u8) {
    let data = times(10000);
    let mut held = match Histogram::new_with_max(60000000, digits) {
        Ok(held) => held,
        Err(_) => return,
    };

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..20 {
            for &value in &data {
                let _ = held.record(value);
            }
            black_box(&held);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("record", digits, best, 200000);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..20 {
            for &value in &data {
                let _ = held.record_n(value, black_box(3));
            }
            black_box(&held);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("record_n", digits, best, 200000);

    let quantiles = [0.5, 0.99, 0.9999];
    let names = ["p50", "p99", "p99.99"];
    let rounds = if digits == 2 { 20000 } else { 2000 };
    for i in 0..3 {
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(held.value_at_quantile(black_box(quantiles[i])));
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report(names[i], digits, best, rounds);
    }

    let mut best = u64::MAX;
    let mut both = held.clone();
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds / 20 {
            let _ = both.add(black_box(&held));
            black_box(&both);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("add", digits, best, rounds / 20);
}

pub fn all() {
    one(2);
    one(3);
}
