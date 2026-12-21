# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every value is in exactly one bucket.** Bucket 0 starts at 0, each bucket ends where the next one starts, and a
histogram has a bucket for each value up to `high`. The lemmas are in
[`hdrhistogram/specs/Lemmas/Scales.antt`](hdrhistogram/specs/Lemmas/Scales.antt).

**Buckets are as narrow as the digits ask.** Two values in the same bucket differ by at most 10⁻ᵈ of the smaller one, if
that is at least `low` × 10ᵈ. Below that, they differ by less than `low`.

**Every operation gives the state and the result that the definition says**, for each setting that `new_with_bounds`
accepts and each argument. Counts and the total stop at 2⁶⁴ − 1. The contracts are in
[`hdrhistogram/src/lib.rt`](hdrhistogram/src/lib.rt), and what they refer to is in
[`hdrhistogram/specs/States.antt`](hdrhistogram/specs/States.antt).

**A percentile means what it should** for the values that were recorded: at least k of them are up to it or equivalent to
it, and fewer than k are below its bucket. k is the rank, for which the contract gives the float operations. The lemma
is `quantile_law` in [`hdrhistogram/specs/Lemmas/Recorded.antt`](hdrhistogram/specs/Lemmas/Recorded.antt). It is about
histograms that were made by `record` and by `add` with the same scale, and holds for up to 2⁶⁴ − 1 values.

**`iter_recorded` and `iter_all` give each bucket once, in order**, with its count and the sum so far.

**They never panic, and always end**, but for `iter_linear` with a step of 0 and `iter_log` with a start of 0 or a base
that isn't above 1. Formatting an error has no such promise.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are `mean` and `stdev` right? | They are bit for bit those of the Rust crate in every test. They have no contract, but don't panic |
| Do `iter_linear` and `iter_log` give the right items? | The tests compare them all. It is proved only that they don't overflow, and when they panic |
| How far is a quantile's rank from quantile × total? | Nothing. The contract gives the float operations, and says nothing about their error. The tests compare them with the crate |
| Is the answer for quantile 0 the least value? | It is proved to be the lowest value of a bucket. That the rank is 1 there is only tested |
| Do histograms that were merged with other settings hold the right values? | `add` puts each count where the lowest value of its bucket belongs, and that is proved. No lemma says how this adds up to the precision |
| Is an error's message right? | It is copied from the crate, and neither proved nor tested |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of buckets and counts**, in `Scales.antt`, `Counts.antt`, `States.antt`, `Floats.antt` and
  `Answers.antt` of [`hdrhistogram/specs`](hdrhistogram/specs).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
