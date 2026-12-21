---
name: hdrhistogram-rattle
description: "Use hdrhistogram-rattle, a proved HdrHistogram for Rattle. Use when Rattle code (.rt files) measures latencies or other values and reports percentiles such as p99, when porting Rust code that uses the `hdrhistogram` crate, or when a proof has to say what a percentile means."
license: GPL-3.0-only
---

# hdrhistogram-rattle

A histogram that counts any `u64` to a fixed number of significant digits. The contracts are proved, so your own proofs
can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `hdrhistogram-rattle`. If there is none, clone `https://github.com/jiayaoqijia/hdrhistogram-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "hdrhistogram_rattle")
   local_path_override(module_name = "hdrhistogram_rattle", path = "../hdrhistogram-rattle")
   ```

3. Add `"@hdrhistogram_rattle//hdrhistogram"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use hdrhistogram::Histogram;

let mut times = Histogram::new(3).unwrap();                       // 3 digits, and grows as needed
times.record(1200).unwrap();
times.record_n(90, 5).unwrap();                                   // five times 90
let p99 = times.value_at_quantile(0.99);                          // 1200: the highest value of the bucket

let mut others = Histogram::new_with_bounds(1, 1_000_000, 3).unwrap();  // fixed size
assert!(others.record(10_000_000).is_err());                      // there is no bucket for it
times.add(&others).unwrap();
for item in times.iter_recorded() {
    println!("up to {}: {} times", item.value_iterated_to(), item.count_at_value());
}
```

- **Which `new`?** `new(digits)` grows and never refuses a value. `new_with_bounds(low, high, digits)` never allocates
  after that, and refuses values beyond its last bucket. `auto(true)` lets it grow. `saturating_record` puts such a value
  into the bucket of `high`.
- **All counts are `u64`**, so there is no `Histogram<u64>`, only `Histogram`.
- **`max` and `value_at_quantile` give the highest value of a bucket**, so they can be a little above what was recorded:
  with 3 digits, by up to 0.1 %.
- **Merge with `add`**, best with the same `low` and `sigfig`. Don't average percentiles.
- **`clear` keeps `max` and `min_nz`.** To start again, call `reset`.
- **Closed loops**: if the program waits for one answer before it asks again, use `record_correct(value, interval)`, so
  that a long wait counts for the requests that it held up.
- There is no serialization and no `iter_quantiles`. The README has the list of what is missing and what differs.

## Prove with it

`Rattle.hdrhistogram.specs` has the definitions. A proof sees a `Histogram` as a `State` with the fields `auto`, `low`,
`high`, `digits`, `counts`, `least` and `greatest`.

| Word | Meaning |
|:--|:--|
| `scale h` | What the buckets are like, from `low` and `digits` |
| `index c v`, `first c i`, `last c i` | The bucket of a value, and the ends of a bucket |
| `lowest c v`, `highest c v` | The ends of a value's bucket |
| `total h` | The sum of the counts, at most 2^64 - 1 |
| `after_record h v n`, `added h g` | The state after `record_n` and `add` |
| `rank q n` | Which of n values in order a quantile asks for |
| `value_at_quantile h q` | The answer |

| After | The fact is |
|:--|:--|
| `h.record(v)` | `known.record.ensures.new : h.new ≡ after_record h.old v 1`, and `.result` |
| `h.value_at_quantile(q)` | `known.value_at_quantile.ensures.value : result ≡ value_at_quantile h.now q` |
| `h.add(&g)` | `known.add.ensures.new`, with `cond (accepts_all h.old g.now) (added h.old g.now) h.old` |

You rarely need to look inside. `Rattle.hdrhistogram.specs.Lemmas.Recorded` has `Holds h vs`, which says that h holds the
values in the list vs, and `below x vs`, the number of them below x:

| Lemma | Says |
|:--|:--|
| `empty_holds low high digits` | A new histogram holds `[]` |
| `after_record_holds h vs v holds accepted few` | After `record v` it holds `v ∷ vs`, if it accepts v |
| `added_holds h g vs ws …` | After `add` it holds `vs ++ ws`, if both have the same scale |
| `quantile_law h vs q holds more` | With k the rank and v the answer: `below (lowest c v) vs < k` and `k ≤ below (highest c v + 1) vs` |
| `settings_kept h v n` | `record` keeps `auto`, `low` and `digits` |

`Lemmas.Extremes` has `max_law`, `min_law` and `max_at_one`, for histograms that are `Exact`, and lemmas ending in
`_exact` that say which operations keep that. `Lemmas.Scales.narrow` bounds the width of a bucket.

A loop that records needs an invariant of the form `(done : List ℕ) × Holds now.h done × …`. Copy it from
[`example/proofs/Invariants.antt`](../../example/proofs/Invariants.antt), and the proof from
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt).

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
