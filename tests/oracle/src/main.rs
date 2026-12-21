// Copyright 2026 The hdrhistogram-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `hdrhistogram` 7.6.0.
//!
//! A case is a line `OP S A B C : R...`, with all numbers in base 10. S says which of four histograms it is about. R
//! are the results, and a `-` is one that isn't compared. A float is given by its bits, and an error by the number of
//! its kind, where 0 stands for `Ok`. A digest is made of several numbers, as `mix` does it. The operations are:
//!
//! - `n` new_with_bounds(A, B, C), `N` new(A), `a` auto(A == 1)
//! - `r` record_n(A, B), `o` record(A), `s` saturating_record_n(A, B), `c` record_n_correct(A, B, C)
//! - `A` add S A, `S` subtract, `T` set_to, `F` new_from, `C` clone, `=` whether S and A are equal
//! - `z` clear, `Z` reset, `m` len and count_at(A), for counts that are full
//! - `?` len, min, max, min_nz, high, distinct_values, buckets, low, sigfig, is_auto_resize, mean, stdev
//! - `e` for the value A: lowest_equivalent, highest_equivalent, median_equivalent, next_non_equivalent,
//!   equivalent_range, count_at, quantile_below, percentile_below
//! - `b` count_between(A, B), `q` value_at_quantile(A), `p` value_at_percentile(A)
//! - `i` how many items iter_recorded has, and a digest of them, `l` the same of iter_all, `L` of iter_linear(A), `G`
//!   of iter_log(A, B)
//!
//! Where this port means to give another answer than the crate, `Slot` works out what it should be. The page has the
//! list under "How it differs".

use hdrhistogram::iterators::{HistogramIterator, IterationValue, PickyIterator};
use hdrhistogram::{CreationError, Histogram, SubtractionError};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    /// A number of random size, up to `end`.
    fn value(&mut self, end: u64) -> u64 {
        let v = self.next() >> self.below(64);
        if v > end { self.below(end) } else { v }
    }
}

struct Slot {
    h: Histogram<u64>,
    /// Whether `clear` was called since the last reset, so that the least and greatest value may be stale.
    stale: bool,
    /// Whether anything was recorded since the last reset.
    seen: bool,
}

impl Slot {
    /// The crate gives 2^64 - 2 for the values that are counted with 2^64 - 1.
    fn highest(&self, value: u64) -> u64 {
        let high = self.h.highest_equivalent(value);
        if high == u64::MAX - 1 && self.h.lowest_equivalent(value) == self.h.lowest_equivalent(u64::MAX) {
            u64::MAX
        } else {
            high
        }
    }

    /// Whether the greatest value is counted with 2^64 - 1.
    fn full_range(&self) -> bool {
        self.seen && self.h.lowest_equivalent(self.h.max()) == self.h.lowest_equivalent(u64::MAX)
    }

    /// The crate gives 0 for a histogram with no value but 0, and the highest value equivalent to 0 after a reset.
    fn max(&self) -> u64 {
        if self.seen { self.highest(self.h.max()) } else { 0 }
    }

    fn min_nz(&self) -> u64 {
        let least = self.h.min_nz();
        if least == u64::MAX && self.full_range() { self.h.lowest_equivalent(least) } else { least }
    }

    fn min(&self) -> u64 {
        if self.h.is_empty() || self.h.count_at(0) != 0 { 0 } else { self.min_nz() }
    }

    fn high(&self) -> u64 {
        if self.h.high() == u64::MAX - 1 { u64::MAX } else { self.h.high() }
    }
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn bits(x: f64) -> u64 {
    if x.is_nan() { 0 } else { x.to_bits() }
}

fn digest<P: PickyIterator<u64>>(slot: &Slot, items: HistogramIterator<u64, P>, buckets: bool) -> [u64; 2] {
    let mut result = [0, 0];
    for item in items {
        let item: IterationValue<u64> = item;
        let value = item.value_iterated_to();
        result[0] += 1;
        for x in [
            if buckets { slot.highest(value) } else { value },
            item.count_at_value(),
            item.count_since_last_iteration(),
            bits(item.quantile()),
            bits(item.percentile()),
        ] {
            result[1] = mix(result[1], x);
        }
    }
    result
}

fn kind(error: CreationError) -> u64 {
    match error {
        CreationError::LowIsZero => 1,
        CreationError::LowExceedsMax => 2,
        CreationError::HighLessThanTwiceLow => 3,
        CreationError::SigFigExceedsMax => 4,
        CreationError::CannotRepresentSigFigBeyondLow => 5,
        CreationError::UsizeTypeTooSmall => 6,
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
    slots: Vec<Slot>,
    random: Random,
    count: u64,
}

impl Cases {
    fn case(&mut self, op: char, s: usize, args: [u64; 3], results: &[u64]) {
        write!(self.out, "{op} {s} {} {} {} :", args[0], args[1], args[2]).unwrap();
        for r in results {
            write!(self.out, " {r}").unwrap();
        }
        writeln!(self.out).unwrap();
        self.count += 1;
    }

    fn new_with_bounds(&mut self, s: usize, low: u64, high: u64, digits: u8) -> bool {
        let made = Histogram::new_with_bounds(low, high, digits);
        let status = match made {
            Ok(h) => {
                self.slots[s] = Slot { h, stale: false, seen: false };
                0
            }
            Err(e) => kind(e),
        };
        self.case('n', s, [low, high, digits as u64], &[status]);
        status == 0
    }

    fn auto(&mut self, s: usize, on: bool) {
        self.slots[s].h.auto(on);
        self.case('a', s, [on as u64, 0, 0], &[]);
    }

    fn record(&mut self, s: usize, value: u64, n: u64) {
        let status = self.slots[s].h.record_n(value, n).is_err() as u64;
        self.slots[s].seen |= status == 0;
        self.case(if n == 1 { 'o' } else { 'r' }, s, [value, n, 0], &[status]);
    }

    fn saturating(&mut self, s: usize, value: u64, n: u64) {
        self.slots[s].h.saturating_record_n(value, n);
        self.slots[s].seen = true;
        self.case('s', s, [value, n, 0], &[]);
    }

    fn correct(&mut self, s: usize, value: u64, n: u64, interval: u64) {
        let status = self.slots[s].h.record_n_correct(value, n, interval).is_err() as u64;
        self.slots[s].seen |= status == 0;
        self.case('c', s, [value, n, interval], &[status]);
    }

    fn all(&mut self, s: usize) {
        let x = &self.slots[s];
        let h = &x.h;
        let results = [
            h.len(),
            x.min(),
            x.max(),
            x.min_nz(),
            x.high(),
            h.distinct_values() as u64,
            h.buckets() as u64,
            h.low(),
            h.sigfig() as u64,
            h.is_auto_resize() as u64,
            bits(h.mean()),
            bits(h.stdev()),
        ];
        let items = digest(x, h.iter_recorded(), true);
        let bins = if h.distinct_values() <= 20_000 { Some(digest(x, h.iter_all(), true)) } else { None };
        self.case('?', s, [0; 3], &results);
        self.case('i', s, [0; 3], &items);
        if let Some(bins) = bins {
            self.case('l', s, [0; 3], &bins);
        }
    }

    fn steps(&mut self, s: usize) {
        let x = &self.slots[s];
        // Beyond this, the crate's sum of the levels can overflow.
        if x.h.max() > 1 << 62 || x.stale {
            return;
        }
        let top = x.h.max();
        let step = 1 + top / (1 + self.random.below(60)) + self.random.below(5) + x.h.equivalent_range(top) / 7;
        let start = 1 + self.random.value(top / 2 + 1);
        let base = [2.0, 1.5, 10.0, 1.1, 3.7][self.random.below(5) as usize];
        let x = &self.slots[s];
        let one = digest(x, x.h.iter_linear(step), false);
        let two = digest(x, x.h.iter_log(start, base), false);
        self.case('L', s, [step, 0, 0], &one);
        self.case('G', s, [start, f64::to_bits(base), 0], &two);
    }

    fn value(&mut self, s: usize, value: u64) {
        let x = &self.slots[s];
        let h = &x.h;
        let results = [
            h.lowest_equivalent(value),
            x.highest(value),
            h.median_equivalent(value),
            h.next_non_equivalent(value),
            h.equivalent_range(value),
            h.count_at(value),
            bits(h.quantile_below(value)),
            bits(h.percentile_below(value)),
        ];
        self.case('e', s, [value, 0, 0], &results);
    }

    fn between(&mut self, s: usize, low: u64, high: u64) {
        let count = self.slots[s].h.count_between(low, high);
        self.case('b', s, [low, high, 0], &[count]);
    }

    fn quantile(&mut self, s: usize, q: f64) {
        let x = &self.slots[s];
        if x.h.len() > 1 << 53 {
            return;
        }
        let fix = |q: f64, v: u64| if x.h.is_empty() || q == 0.0 { v } else { x.highest(v) };
        let one = fix(q, x.h.value_at_quantile(q));
        let two = fix(q, x.h.value_at_percentile(q * 100.0));
        self.case('q', s, [q.to_bits(), 0, 0], &[one]);
        self.case('p', s, [(q * 100.0).to_bits(), 0, 0], &[two]);
    }

    /// Quantiles at the end of each bucket in use, and the floats beside them.
    fn quantiles(&mut self, s: usize, most: usize) {
        for q in [0.0, -0.0, 1.0, 0.5, 0.9, 0.99, 0.999, 1e-300, -1.0, 2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            self.quantile(s, q);
        }
        let total = self.slots[s].h.len();
        let mut ends = Vec::new();
        let mut sum = 0u64;
        for item in self.slots[s].h.iter_recorded().take(most) {
            sum = sum.saturating_add(item.count_at_value());
            ends.push(sum);
        }
        for end in ends {
            let q = end as f64 / total as f64;
            for q in [f64::from_bits(q.to_bits() - 1), q, f64::from_bits(q.to_bits() + 1)] {
                self.quantile(s, q);
            }
        }
    }

    /// Each value at a border of a bucket, up to `most` buckets, and the one beyond the last bucket.
    fn borders(&mut self, s: usize, most: usize) {
        let top = self.slots[s].h.distinct_values();
        let mut value = 0;
        for _ in 0..most.min(top) {
            let x = &self.slots[s];
            let last = x.highest(value);
            self.value(s, value);
            if last != value {
                self.value(s, last);
            }
            if last == u64::MAX {
                return;
            }
            value = last + 1;
        }
        self.value(s, value);
    }

    /// Two at once. `add` of this port asks whether there is a bucket for the lowest value of the other one's last
    /// bucket, and the crate for the highest.
    fn pair(&mut self, s: usize, t: usize) {
        if s == t || self.slots[s].stale || self.slots[t].stale {
            return;
        }
        let (a, b) = (self.slots[s].h.clone(), self.slots[t].h.clone());
        let peak = b.lowest_equivalent(b.max());
        let mut quiet = a.clone();
        quiet.auto(false);
        let inside = quiet.record(peak).is_ok();
        let whole = quiet.record(b.max()).is_ok() && !self.slots[t].full_range();
        match self.random.below(4) {
            0 | 1 => {
                let mut sum = a.clone();
                let status = if b.is_empty() || (whole && inside) || !(inside || self.slots[t].full_range()) {
                    sum.add(&b).is_err() as u64
                } else if inside {
                    for item in b.iter_recorded() {
                        sum.record_n(b.lowest_equivalent(item.value_iterated_to()), item.count_at_value()).unwrap();
                    }
                    0
                } else {
                    return;
                };
                self.slots[s].h = sum;
                self.slots[s].seen |= status == 0 && !b.is_empty();
                self.case('A', s, [t as u64, 0, 0], &[status]);
            }
            2 => {
                if (inside && !whole) || self.slots[t].full_range() {
                    return;
                }
                let mut rest = a.clone();
                let status = match rest.subtract(&b) {
                    Ok(()) => 0,
                    Err(SubtractionError::SubtrahendValueExceedsMinuendRange) => 1,
                    Err(SubtractionError::SubtrahendCountExceedsMinuendCount) => 2,
                };
                if status == 0 {
                    if rest.is_empty() {
                        rest.reset();
                    }
                    self.slots[s].seen = !rest.is_empty();
                    self.slots[s].h = rest;
                }
                self.case('S', s, [t as u64, 0, 0], &[status]);
            }
            _ => {
                // Two with nothing but 0 in them have different greatest values in the crate if one was reset.
                if a.max() == b.max() || (self.slots[s].max() != self.slots[t].max()) {
                    self.equal(s, t);
                }
            }
        }
    }

    /// The crate's `a == b` can differ from `b == a` if one has more buckets.
    fn equal(&mut self, s: usize, t: usize) {
        let (a, b) = (&self.slots[s].h, &self.slots[t].h);
        let same = a == b || b == a;
        self.case('=', s, [t as u64, 0, 0], &[same as u64]);
    }

    fn copy(&mut self, s: usize, t: usize) {
        if s == t || self.slots[t].stale {
            return;
        }
        match self.random.below(3) {
            0 => {
                let mut clean = self.slots[s].h.clone();
                clean.reset();
                let mut quiet = clean.clone();
                quiet.auto(false);
                let b = &self.slots[t].h;
                if !b.is_empty() && (quiet.record(b.max()).is_err() || self.slots[t].full_range()) {
                    return;
                }
                let status = clean.add(b).is_err() as u64;
                let seen = !b.is_empty();
                self.slots[s] = Slot { h: clean, stale: false, seen };
                self.case('T', s, [t as u64, 0, 0], &[status]);
            }
            1 => {
                let h = Histogram::new_from(&self.slots[t].h);
                self.slots[s] = Slot { h, stale: false, seen: false };
                self.case('F', s, [t as u64, 0, 0], &[]);
            }
            _ => {
                let x = &self.slots[t];
                self.slots[s] = Slot { h: x.h.clone(), stale: x.stale, seen: x.seen };
                self.case('C', s, [t as u64, 0, 0], &[]);
                self.equal(s, t);
                let value = self.random.value(1000);
                self.record(s, value, 1);
                self.equal(s, t);
                self.record(t, value, 1);
                self.equal(s, t);
            }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let empty = || Slot { h: Histogram::new(0).unwrap(), stale: false, seen: false };
    let mut c = Cases {
        out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()),
        slots: (0..4).map(|_| empty()).collect(),
        random: Random { state: 7 },
        count: 0,
    };
    for s in 0..4 {
        c.case('N', s, [0; 3], &[0]);
    }

    // Settings that are refused, and the first ones that aren't
    for digits in [0, 1, 3, 5, 6, 255] {
        for low in [0, 1, 2, 3, 1000, (1 << 46) - 1, 1 << 46, 1 << 47, 1 << 58, 1 << 62, u64::MAX / 2, u64::MAX / 2 + 1, u64::MAX] {
            for high in [0, 1, 2, 3, 4, 1999, 2000, 1 << 47, (1 << 63) - 1, 1 << 63, u64::MAX] {
                // For 2^k - 1 with k from 49 on, the crate takes the unit 2^k.
                if low == u64::MAX / 2 {
                    continue;
                }
                c.new_with_bounds(0, low, high, digits);
            }
        }
    }

    // Each border of each bucket, for each number of digits and several units
    for digits in 0..=2 {
        for low in [1, 2, 7, 1000, 1 << 20, 1 << 40] {
            c.new_with_bounds(0, low, u64::MAX, digits);
            for _ in 0..50 {
                let value = c.random.value(u64::MAX - 1);
                let n = 1 + c.random.below(9);
                c.record(0, value, n);
            }
            c.borders(0, usize::MAX);
            c.quantiles(0, usize::MAX);
            c.all(0);
        }
    }
    for digits in 3..=5 {
        for low in [1, 1000] {
            c.new_with_bounds(0, low, u64::MAX, digits);
            c.record(0, 5, 1);
            c.borders(0, 6_000);
            // Around the places where the width doubles
            for k in 0..64 {
                for value in [(1u64 << k) - 1, 1 << k, (1 << k) + 1, (1 << k) + (1 << k) / 2] {
                    c.value(0, value);
                    c.record(0, value, 1);
                }
            }
            c.quantiles(0, usize::MAX);
            c.all(0);
        }
    }

    // Operations in any order, on four histograms with settings that are sometimes the same
    for round in 0..6_000 {
        let s = c.random.below(4) as usize;
        let t = c.random.below(4) as usize;
        if round % 6 == 0 || c.slots[s].stale {
            let digits = [0, 1, 1, 2, 2, 2, 3, 3, 4, 5][c.random.below(if round % 200 == 0 { 10 } else { 8 }) as usize];
            let low = if c.random.below(2) == 0 { 1 } else { 1 + c.random.value(1 << 45) };
            let span = c.random.value(u64::MAX / 2 / low);
            let high = (low * 2 + c.random.value(1 + span * low / 2)).min(u64::MAX - 5);
            if c.random.below(3) == 0 {
                c.slots[s] = Slot { h: Histogram::new(digits).unwrap(), stale: false, seen: false };
                c.case('N', s, [digits as u64, 0, 0], &[0]);
            } else {
                c.new_with_bounds(s, low, high, digits);
                if c.random.below(3) == 0 {
                    c.auto(s, true);
                }
            }
        }
        let high = c.slots[s].h.high();
        for _ in 0..1 + c.random.below(30) {
            let near = high.saturating_mul(2).min(u64::MAX - 1);
            let value = if c.random.below(20) == 0 { c.random.value(near) } else { c.random.value(high) };
            let n = if c.random.below(3) == 0 { 1 + c.random.value(1 << 40) } else { 1 };
            match c.random.below(12) {
                0 => c.saturating(s, value, n),
                1 => {
                    let interval = value / (1 + c.random.below(20)) + c.random.below(3);
                    c.correct(s, value, n, interval);
                }
                2 => {
                    let zero = c.random.below(4);
                    c.record(s, zero, 1);
                }
                _ => c.record(s, value, n),
            }
        }
        if c.random.below(40) == 0 && c.slots[s].h.is_auto_resize() && c.slots[s].h.sigfig() < 4 {
            c.record(s, u64::MAX, 3);
        }
        c.pair(s, t);
        c.pair(t, s);
        if c.random.below(4) == 0 {
            c.copy(s, t);
        }
        c.all(s);
        c.steps(s);
        c.quantiles(s, 12);
        c.borders(s, 5);
        for _ in 0..8 {
            let near = c.slots[s].h.high().saturating_mul(3);
            let low = c.random.value(near);
            let high = c.random.value(near);
            let low = c.slots[s].h.lowest_equivalent(low);
            c.value(s, low);
            c.value(s, low.saturating_sub(1));
            c.between(s, low, high);
            c.between(s, low, low);
        }
        match c.random.below(12) {
            0 => {
                c.slots[s].h.reset();
                c.slots[s].seen = false;
                c.slots[s].stale = false;
                c.case('Z', s, [0; 3], &[]);
                c.all(s);
            }
            1 => {
                c.slots[s].h.clear();
                c.slots[s].stale = true;
                c.case('z', s, [0; 3], &[]);
                c.all(s);
                c.value(s, 1);
                c.quantile(s, 0.5);
            }
            _ => {}
        }
    }

    // Counts and totals that are too large for a u64 stay at its largest value.
    c.new_with_bounds(0, 1, 1000, 2);
    for (value, n) in [(5, u64::MAX - 3), (5, 2), (5, 2), (5, 9), (700, 40), (700, u64::MAX)] {
        c.record(0, value, n);
        let results = [c.slots[0].h.len(), c.slots[0].h.count_at(value)];
        c.case('m', 0, [value, 0, 0], &results);
    }

    c.out.flush().unwrap();
    println!("{} cases", c.count);
}
