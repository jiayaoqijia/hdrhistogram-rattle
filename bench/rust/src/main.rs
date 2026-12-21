// Copyright 2026 The hdrhistogram-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub(crate) type Histogram = hdrhistogram::Histogram<u64>;

fn main() {
    times::all();
}
