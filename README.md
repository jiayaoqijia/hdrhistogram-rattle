<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">hdrhistogram-rattle</h1>

<p align="center">
  <strong>Percentiles that mean what they say, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/HdrHistogram/HdrHistogram_rust"><code>hdrhistogram</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20hdrhistogram%207.6.0-982%2C634%20cases-blue" alt="tested against hdrhistogram 7.6.0: 982,634 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/HdrHistogram/HdrHistogram_rust"><img src="https://img.shields.io/badge/port%20of-hdrhistogram-dea584?logo=rust&amp;logoColor=white" alt="port of: hdrhistogram" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Tested, but not proved:** `mean`, `stdev`, and what `iter_linear` and `iter_log` give. They are proved not to panic
> or overflow. How far a quantile's rank is from its exact value, since floats round, is [not proved
> either](#quantiles-and-floats).
> **Missing:** counters other than `u64`, the serialization and its compression, the interval log and `sync`. The
> [whole list](#what-is-missing) is below, with the places where this port [differs on purpose](#how-it-differs).

A histogram of high dynamic range counts values from 0 to 2⁶⁴ − 1 in a small table. It tells, for
instance, which time 99 % of all answers didn't exceed. The Rust crate is a port of Gil Tene's
[HdrHistogram](https://github.com/HdrHistogram/HdrHistogram), and the sources of
[Node.js](https://github.com/nodejs/node/tree/a24a9e0336ce688e73e94e570c47c229e99eaf27/deps/histogram) and
[Redis](https://github.com/redis/redis/tree/41eb2cb372fb7b90b72004f4fe455a0195823f59/deps/hdr_histogram) have a copy of
its C version. A bucket that is off by one gives a figure that is slightly wrong, and nobody notices. Here it is proved
that each value has exactly one bucket, that the bucket is as narrow as promised, and that a percentile says what it
should about the values that were recorded.

```rust
use hdrhistogram::Histogram;

// A histogram that grows as needed and keeps 3 digits
let mut times = Histogram::new(3).unwrap();
for i in 1..=10_000u32 {
    times.record(i as u64 * 7).unwrap();
}
assert!(times.len() == 10_000);
assert!(times.min() == 7 && times.max() == 70_015);
println!("p50 {}", times.value_at_quantile(0.5));               // 35007
println!("p99 {}", times.value_at_quantile(0.99));              // 69311

// The counts of another one, from a second machine
let mut others = Histogram::new_with_bounds(1, 1_000_000, 3).unwrap();
others.record_n(500_000, 200).unwrap();
times.add(&others).unwrap();
println!("p99 of both {}", times.value_at_quantile(0.99));      // 500223
```

| Claim | Basis |
|:--|:--|
| Every value is in exactly one bucket, and two values in the same one differ by at most 10⁻ᵈ of either, for d digits | **Proved**, for every setting, from `low` × 10ᵈ on |
| At least as many recorded values as the quantile asks for are up to its answer, and fewer are below the answer's bucket | **Proved**, for all values and every `f64` |
| Recording, adding, subtracting and emptying change exactly the right counts, and nothing panics or overflows | **Proved**, for every input |
| It gives the same answers as the Rust crate, in 982,634 cases | **Tested** |
| It records in 0.4 times the time of the Rust crate and finds a quantile in half. `add` takes 2.3 to 2.7 times as long | **Measured**, on one machine |

**Related work.** A search on GitHub found no other HdrHistogram in Rattle.

## Features

- **Percentiles with a theorem**: it speaks of the values that you recorded, and not of buckets.
- **Precision for every setting** that `new_with_bounds` accepts, also for a lowest value above 1.
- **Counts that are full stay full.** They don't wrap around, and neither does the total.
- **Growing**: with `auto(true)` a histogram takes any `u64`, and it is proved that no count gets lost.
- **Merging** of histograms with the same or other settings.
- **The Rust crate's names and errors**, so a program for `Histogram<u64>` needs few changes.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/hdrhistogram-rattle.git
cd hdrhistogram-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/hdr.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/hdr.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "hdrhistogram_rattle")
local_path_override(module_name = "hdrhistogram_rattle", path = "../hdrhistogram-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@hdrhistogram_rattle//hdrhistogram",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`hdrhistogram/specs`](hdrhistogram/specs), which is plain arithmetic. This is its core:

```
-- The scale for a lowest value and a number of digits: 2 ^ unit is the largest power of 2 up to `low`, and
-- 2 * 2 ^ half the smallest one from 2 * 10 ^ digits on.
scale_for low digits = record { unit = log2 low; half = log2 (2 * 10 ^ digits - 1); }

doublings s value = log2 value - (s.unit + s.half)          -- how often the width has doubled; at least 0
width s value = 2 ^ (s.unit + doublings s value)            -- the width of a value's bucket
index s value = doublings s value * 2 ^ s.half + value / width s value
lowest s value = value / width s value * width s value
highest s value = lowest s value + (width s value - 1)

-- The bucket in which the `k`th value is, if they are put in order
position _ [] = 0
position k (n ∷ rest) = cond (leb k n) 0 (suc (position (k - n) rest))
```

A histogram is its settings, the list of its counts, and the least and greatest value.

```mermaid
flowchart LR
    src["<b>hdrhistogram/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>hdrhistogram/specs</b><br/>buckets and counts"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>hdrhistogram/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new_with_bounds`, `new_with_max`, `new` | An empty histogram with these settings and a bucket for `high`, or the error that the first violated condition has |
| `record`, `record_n` | The count of the value's bucket rises by that much, or to 2⁶⁴ − 1. No other changes. Without a bucket the histogram grows if it may, and else there is an error and nothing changes |
| `saturating_record`, `_n` | The same, with `high` in place of a value that has no bucket |
| `record_correct`, `record_n_correct` | The value, and also `value - interval`, `value - 2 * interval` and so on, down to `interval` |
| `add` | Each count of the other histogram is added where the lowest value of its bucket belongs. There is an error exactly if the last such value has no bucket and the histogram may not grow |
| `subtract` | The counts are taken away in the same way. If there are too few somewhere, there is an error and nothing changes |
| `set_to`, `new_from`, `clone`, `auto`, `clear`, `reset` | The new state, exactly. After `reset`, or from `new_from`, it is that of a new histogram of this size |
| `len`, `is_empty` | The sum of all counts, or 2⁶⁴ − 1 if it is larger |
| `min`, `min_nz`, `max` | The lowest and highest value of the first and last bucket in use |
| `value_at_quantile`, `value_at_percentile` | The highest value of the bucket that has the value of this rank, or the lowest value for quantile 0 |
| `quantile_below`, `percentile_below` | The count up to the value's bucket divided by the total, as an IEEE 754 division |
| `count_at`, `count_between` | The count of a bucket, and the sum over a range of them |
| `lowest_equivalent`, `highest_equivalent`, `median_equivalent`, `next_non_equivalent`, `equivalent_range`, `equivalent` | The arithmetic above, for every `u64` |
| `iter_recorded`, `iter_all` | The list of all items, with their counts |
| `==` | Whether settings, least and greatest value and all counts are the same. It is an equivalence |

Nothing panics but `iter_linear` for a step of 0, and `iter_log` for a start of 0 or a base that isn't above 1. Every
call ends, except that nothing is said about formatting an error.

These theorems are about the definition. They are in [`hdrhistogram/specs/Lemmas`](hdrhistogram/specs/Lemmas), and a
program that uses the library can cite them:

| Lemma | Says |
|:--|:--|
| `Scales.index_in`, `Scales.index_is` | A value lies between the start of its own bucket and the start of the next one, and of no other bucket |
| `Scales.first_rises`, `Scales.first-zero` | The first bucket starts at 0, and each one starts above the one before. So there are no gaps and no overlaps |
| `Scales.close` | If v and w are counted together and w ≥ `low` × 10ᵈ, then they differ by at most w × 10⁻ᵈ |
| `Scales.narrow` | A bucket is 2^unit wide, which is at most `low`, or its lowest value is at least 10ᵈ times its width |
| `Recorded.after_record_holds`, `Recorded.added_holds` | After `record`, a histogram holds one value more, and after `add` of one with the same `low` and digits it holds the values of both. *Holds* means that up to each border of a bucket it has as many counts as there are values |
| `Recorded.quantile_law` | If a histogram holds some values, then at least k of them are up to the value at a quantile or equivalent to it, and fewer than k are below its bucket. k is the quantile's rank |
| `Recorded.count_law` | A count is the number of values between the ends of its bucket |
| `Extremes.max_law`, `Extremes.min_law` | No value is above `max` or below `min`, and one at least is equivalent to each of them |
| `Extremes.max_at_one` | `max` is the value at quantile 1, for any total up to 2⁶⁴ − 1 |

The laws about values that were recorded need a total of at most 2⁶⁴ − 1. The last two need that `least` and `greatest`
are exact, which every operation keeps but `clear`.

[`example`](example) uses them. Its function finds a percentile of a list of times, and its contract speaks of nothing
but the list: at least k of the times are up to the answer, and fewer than k are more than 0.1 % below it.

### Quantiles and floats

The rank of a quantile q among n values should be q × n, rounded up. The crate computes it with 64-bit floats, and so
does this port. The contract gives this computation step by step, as operations of IEEE 754: n is rounded to a float,
the product is rounded to a float, and that is rounded up to a whole number and kept between 1 and n. From q = 1 on, the
rank is n itself. A NaN and a negative quantile have rank 1.

So it is proved which float operations give the rank, and what the answer means for that rank. It isn't proved how far
the result is from the exact product. For instance, 0.07 × 100 is 7.000000000000001 in floats, so the rank is 8 and not
7. Beyond 2⁵³ values, the rank can be off by more. For quantile 0 the answer is the lowest value of a bucket in place of
the highest, and that its rank is 1 is only tested.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`hdrhistogram/src`](hdrhistogram/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 946 | 490 | 3,504 |

Most of the proofs are about three things: the arithmetic of buckets with logarithms and powers of 2, that the least and
greatest value stay what the counts say, and `add` with another scale.

## Design

**Buckets.** The first ones are as wide as the lowest value needs. After that the width doubles each time that the value
does, so a bucket is always narrow in comparison with its values:

```mermaid
flowchart LR
    v["value"] --> z["<b>leading zeros</b><br/>how often the width doubled"]
    z --> shift["<b>shift</b><br/>the place among buckets of this width"]
    z --> start["<b>start</b><br/>of the buckets of this width"]
    shift --> i["bucket"]
    start --> i
    i --> c["count + n, at most 2⁶⁴ − 1"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class z,shift,start step
    class c done
```

With 3 digits and a lowest value of 1, values below 2,048 have a bucket each, those below 4,096 share one in pairs, and
so on. There are 1,024 buckets for each further width.

**Quantiles.** The value of rank k is in the first bucket where the counts so far reach k:

```mermaid
flowchart LR
    q["quantile"] --> k["<b>rank k</b><br/>one of 1 to n"]
    k --> eight{"next 8 counts<br/>together ≥ k?"}
    eight -- "no: k minus their sum" --> eight
    eight -- "yes" --> one{"next count ≥ k?"}
    one -- "no: k minus the count" --> one
    one -- "yes" --> top["highest value<br/>of this bucket"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class k step
    class top done
```

Adding eight counts at once can only overflow if the total did, so a full total takes the slow way, one count at a time.

**The least and greatest value** are kept as the ends of their buckets, and `max` just reads one. `add` and `subtract`
find both anew from the counts.

## API

| Part | Available |
|:--|:--|
| Making one | `new`, `new_with_max`, `new_with_bounds`, `new_from`, `clone` |
| Settings | `auto`, `is_auto_resize`, `low`, `high`, `sigfig`, `buckets`, `distinct_values` |
| Recording | `record`, `record_n`, `saturating_record`, `saturating_record_n`, `record_correct`, `record_n_correct` |
| Two histograms | `add`, `subtract`, `set_to`, `==` |
| Emptying | `clear`, `reset` |
| Reading | `len`, `is_empty`, `min`, `min_nz`, `max`, `mean`, `stdev`, `value_at_quantile`, `value_at_percentile`, `quantile_below`, `percentile_below`, `count_at`, `count_between` |
| Equivalent values | `equivalent`, `lowest_equivalent`, `highest_equivalent`, `median_equivalent`, `next_non_equivalent`, `equivalent_range` |
| Iterators | `iter_recorded`, `iter_all`, `iter_linear`, `iter_log`, with `value_iterated_to`, `count_at_value`, `count_since_last_iteration`, `quantile` and `percentile` |
| Errors | `CreationError`, `RecordError`, `AdditionError`, `SubtractionError`, with the crate's kinds and messages |

### What is missing

- Counters of 8, 16 and 32 bits. All counts here are `u64`, so there is no type parameter.
- The V2 serialization, its compression, the interval log, and `sync`.
- `iter_quantiles` and `quantile_iterated_to`, `value_at_quantiles` and `value_at_percentiles`.
- `clone_correct`, `add_correct` and `set_to_corrected`.
- The operators `+`, `-`, `+=` and `-=`, and `count`, which is an old name of `len`.

### How it differs

`hdrhistogram` 7.6.0 answers otherwise in these cases:

- **Large totals.** With more than 2⁵³ values, the crate's `value_at_quantile(1.0)` can be 0. Here it is `max`.
- **The last bucket of all.** The values that are counted with 2⁶⁴ − 1 have it as their highest equivalent value. In the
  crate that is 2⁶⁴ − 2 for all but 2⁶⁴ − 1 itself, and `add` of a histogram that holds this value fails.
- **`subtract` that fails** changes nothing. In the crate, some counts are taken away by then.
- **Recording 0 of a value** changes nothing. In the crate it changes `min` and `max`.
- **Lowest values above 1.** After `reset`, `max` is 0, and a histogram that has only the value 0 has the highest value
  of that bucket as its `max`. In the crate it is the other way round.
- **Lowest values of 2ᵏ − 1 with k ≥ 49.** The unit is the largest power of 2 up to `low`. The crate rounds up here, so
  it counts `low` together with 0.
- **`add` and `subtract` of a coarser histogram** ask whether there is a bucket for the lowest value of its last bucket,
  which is where the count goes. The crate asks for the highest.
- **`==`** ignores empty buckets at the end, so it is symmetric. In the crate, `a == b` and `b == a` can differ if one
  has more buckets.
- **`iter_linear` and `iter_log`** end at 2⁶⁴ − 1. In the crate the sum can overflow there.

As in the crate, `record` takes some values above `high`, up to the end of the last bucket, and `max` keeps its value
after `clear`.

## Use it with an AI model

[`skills/hdrhistogram-rattle`](skills/hdrhistogram-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/hdrhistogram-rattle
/plugin install hdrhistogram-rattle@hdrhistogram-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/hdrhistogram-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Record how long each request took, and prove that at most 1 % of them took longer than the p99 that we report.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`hdrhistogram/src`](hdrhistogram/src) | The code, with its contracts |
| [`hdrhistogram/specs`](hdrhistogram/specs) | The definition, and laws for callers |
| [`hdrhistogram/proofs`](hdrhistogram/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 982,634 cases, and compares each with what the Rust crate 7.6.0 gave, floats bit by bit. One
more case checks this port's own answers where it [differs](#how-it-differs). Among them are

- the lowest and highest value of every bucket, for 0, 1 and 2 digits with six lowest values from 1 to 2⁴⁰ over the
  whole range of `u64`, and of the first 6,000 buckets for 3 to 5 digits, with their counts, quantiles and equivalent
  values;
- the quantile at the end of each bucket in use, and the floats next to it;
- 792 settings at the limits, many of which are refused, and the reason;
- 6,000 rounds of recording, growing, adding, subtracting, copying, comparing and emptying, on four histograms with
  settings that are sometimes the same, with a sample of every kind of answer after each round;
- the items of all four iterators, as a digest: of `iter_all` for up to 20,000 buckets, and of `iter_linear` and
  `iter_log` for greatest values up to 2⁶².

Where the crate would answer otherwise as said above, the oracle works out what this port should give, or leaves the
case out. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time.

In the settings and the buckets:

- a highest value below twice the lowest one is taken
- six digits are taken
- a lowest value of 2⁶³ is taken
- `new` gives a histogram that doesn't grow
- there are half as many buckets of a width as 3 digits need
- the last scale that fits is refused
- a value goes one bucket too far where the width has doubled an odd number of times
- the highest equivalent value is in the middle of the bucket
- the median isn't rounded up
- the next value after the last bucket wraps around to 0

In recording:

- a value in the last bucket is refused
- one beyond the last bucket is let through
- one too many is counted
- the total grows by half of the count
- the greatest value is that of another value
- the least value is that of another value
- a value that is too large is counted with the one below `high`
- `high` is wrong after growing
- `record_n_correct` leaves out its last step
- it leaves out its first step

In `add`, `subtract`, `clear` and `reset`:

- the total is that of the other histogram
- the least value is that of the other histogram
- the other histogram's buckets are read with this one's scale
- half of a count is added
- a count that is as large as the one it is taken from is refused
- the least value is that from before the subtraction
- `clear` sets each count to 1
- `reset` starts with a greatest value of 1

In reading:

- `len` is one too small
- `min` is 0 exactly if bucket 0 is empty
- `max` gives the least value
- a quantile gives the lowest value of its bucket, and quantile 0 the highest
- a rank can be 0
- a rank can be above the total
- a quantile from 0.5 on gives the last value
- a percentile is divided by 10
- the search for a rank stops one value early
- it skips eight buckets that hold the value
- eight counts are added from the wrong place
- `quantile_below` takes half of the value
- `count_between` leaves out the last bucket
- `count_at` looks at half the place
- the last bucket in use is looked for at half the place
- `==` doesn't compare the greatest value
- `iter_recorded` gives the value of another bucket
- it says that all values so far came since the last item
- `iter_all` never adds to the sum so far

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. Twelve more were refused only, or partly, because a step had
another name. They aren't counted.

The build accepts these four, because no contract speaks of them, and the test against the Rust crate finds each: `mean`
takes the highest value of a bucket, `stdev` leaves out a square, `iter_linear` stops as soon as it reaches the greatest
value, and `iter_log` gives levels that are one too high.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `hdrhistogram` 7.6.0, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. The histogram goes up to 60 million, and
the values are like answer times in microseconds: most from 100 to 2,000, and one in a hundred much longer.

| Call | Digits | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| `record` | 2 | **2.9 ns** | 6.9 ns | 6.9 ns |
| | 3 | **2.9 ns** | 6.9 ns | 6.7 ns |
| `record_n` | 2 | **3.1 ns** | 7.1 ns | 6.9 ns |
| | 3 | **3.1 ns** | 6.9 ns | 6.9 ns |
| `value_at_quantile(0.5)` | 2 | **109 ns** | 204 ns | 203 ns |
| | 3 | **202 ns** | 423 ns | 424 ns |
| `value_at_quantile(0.99)` | 2 | **157 ns** | 322 ns | 324 ns |
| | 3 | **626 ns** | 1.24 µs | 1.24 µs |
| `value_at_quantile(0.9999)` | 2 | **488 ns** | 966 ns | 939 ns |
| | 3 | **3.23 µs** | 6.67 µs | 6.67 µs |
| `add` | 2 | 4.59 µs | **1.98 µs** | 3.55 µs |
| | 3 | 27.3 µs | **10.1 µs** | 22.4 µs |

These are the best of 75 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were using at the time, so
small differences mean little. A quantile is faster because it adds eight counts at a time. Why recording is faster was
not looked into. `add` is slower: it finds the total and the least and greatest value anew, and has no shorter way for
equal settings. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Does a p99 from here equal the exact p99?

It is the highest value that is counted with the exact one, so with 3 digits it is at most 0.1 % larger. The exact one
is the value of the rank that the float computation gives, which can be one more than the rank on paper. See [Quantiles
and floats](#quantiles-and-floats).

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `hdrhistogram` there.

### How much memory does it need?

Eight bytes for each bucket. With 3 digits, that is 184 KiB for values up to an hour in microseconds, and at most 440
KiB for all of `u64`. With 5 digits, it can be 48 MiB.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //hdrhistogram:hdrhistogram.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/hdrhistogram-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

hdrhistogram-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the errors follow [`hdrhistogram`](https://github.com/HdrHistogram/HdrHistogram_rust) by Jon Gjengset,
Marshall Pierce and others, which is under the [MIT](licenses/hdrhistogram/LICENSE-MIT) or the [Apache
2.0](licenses/hdrhistogram/LICENSE-APACHE) license. The histogram itself is Gil Tene's
[HdrHistogram](https://github.com/HdrHistogram/HdrHistogram/tree/de84b0a7de2378abfc405da503bf4898e84ea98e). Neither has
a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
