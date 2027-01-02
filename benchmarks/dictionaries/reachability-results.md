# Reachability and imported specialization measurements

Compared GitHub main `548a73bd0` with `23c81df50` on an AMD EPYC 9V74
Linux VM with five visible CPUs and four CPUs of quota. The [raw samples](reachability-samples.json)
include artifact hashes. See the [audit and protocol](README.md) for what
changed and the limits on specialization.

## Reproduction

Use the same Stage 3 seed for two separate `--no-pgo` bootstrap checks.
Set `BASE` and `NEW` to the resulting stage3 directories. From the
candidate checkout with Clang and LLVM 20.1.8 and Rust 1.100.0, run

```sh
measure() {
    output="$1"
    shift
    python3 tooling/bench_dictionaries.py "$BASE" "$NEW" "$output" \
        --discard-executables --runs 21 --builds 7 --count 8000000 "$@"
}
measure rebuilt --cases atomic1 atomic2 atomic4 --window returned --rebuild-atomic
measure imported --cases atomic1 atomic2 atomic4 --window discarded
measure local --cases recursive nested chain mutual cycle
```

* **Rebuilt** uses separate copies of the atomic provider compiled from
  standard-library source by the respective compiler. Both produced identical
  object and interface hashes. The one-off builds took 21.48 and 19.32 seconds.
  They are excluded from the client timings. Each worker sums returned tickets
  locally. The generic version also has a typeclass for converting each ticket
  to I64. Both the combined sum and final counter must match.
* **Imported** uses the ordinary prebuilt `effect/concurrent/atomic` import
  and discards the old value. This changes two variables relative to rebuilt.
  Compare compilers within a row. Both groups measure 8 million relaxed
  increments per worker on one shared I64. The suffix is the worker count.
  One common timer measures from last arrival to last completion, including
  scheduling within the window. No CPU affinity was set.
* **Local** measures 8 million recurrence steps including process startup and
  teardown. All versions check the result. Mono denotes handwritten concrete
  Cinch in each experiment.

Builds ran sequentially in shuffled blocks of four, with fresh client
directories on tmpfs and warm filesystem caches. Clean includes release IR,
Clang -O2 and linking. Edit measures a changed failure return code through
IR emission in a freshly warmed developer session. Text counts executable
sections of the client object. Executable size includes the provider and
runtime. Sizes are from the last build. Each runtime block shuffles all
variants, with one warmup block excluded. No bootstrap, tests or other
benchmark groups ran alongside these trials.

## Validation

Both N−1 bootstraps reached a Stage 2/3 fixed point and passed the smoke,
interface and changed-source checks. The compiler executable shrank from
35,687,648 to 35,672,984 bytes. Its `.text` grew by 864 bytes to 20,431,950.
Both builds warned about CPU and memory relative to the repository telemetry
reference. Stage 3 recorded 3,050.9 and 3,206.9 CPU seconds, with 2.39 and
2.44 GiB peak RSS respectively. Build concurrency differed (two versus four
jobs) and other validation overlapped. These are diagnostics only.

All 18 focused Stage 3 tests passed across dictionary specialization, atomic
lowering, concurrency primitives, mutation wire and region rank-2 tests.
A mutation swapping acquire and sequentially consistent load destinations
failed the order assertion even though the program still returned 42.
The unused-caller regression failed on the baseline. The imported queue
regression caught a leak in an intermediate compiler when a partially
applied recursive call was fused into a back edge. Its final version passes
with leak checking.

The Rust seed debug library run passed 855 of 856 tests. The unchanged
50,000-row join produced the correct count but exceeded its two-second
budget at 7.64 seconds. Three isolated reruns passed and another took
2.91 seconds. The threshold is unchanged.

## What changed in the loop

For rebuilt providers, generic throughput improved in all three worker
regimes. The baseline already used a direct borrowed call. For instance,
`llvm-objdump -dr bench.o` shows the one-worker generic loop calling
`bench/atomic.AtomicNum_I64.fetch-add.lent` within a 27-byte back edge.
The candidate eliminates the provider call. The loop now contains eight
unrolled `lock xadd` instructions and no calls. The one-worker generic and
concrete loops occupy 112 and 113 bytes respectively. In the two- and
four-worker clients every such loop is 113 bytes and byte-identical across
generic and concrete variants, measured from the branch target through the
backward branch. This does not imply identical whole clients or timings.

Generic client text grew by 192–384 bytes. The four-worker median clean
build increased from 14.87 to 19.06 seconds. Paired build intervals are
wide, including both gains and losses. At four workers both Rust and C++
had higher median throughput than generic Cinch.

Cross-compiling the candidate's one-worker generic IR with
`clang -target aarch64-linux-gnu -O2 -S` selected an `ldxr`/`stxr`
retry loop with `-march=armv8-a` and `ldadd` with `-march=armv8.1-a+lse`.
This checks instruction selection only. Runtime trials used x86-64.

For ordinary imports each candidate loop spans 46 bytes including ten
`lock incq` instructions, with no calls. At two and four workers those
bytes match the concrete version. At one worker the register assignment
differs. The paired throughput change for generic Cinch was positive at
two and four workers, with an inconclusive one-worker result. The generic
client text grew by 96–160 bytes and its four-worker executable grew by
4,160 bytes. In all six atomic cases the paired generic versus handwritten
throughput interval includes zero. The earlier throughput
figures from the lost workspace lack a recovered harness for direct comparison.

## Local controls

The direct recursive loop produced the same object file for all four
builds. All ten links in the generic chain have specialized workers.
The generic and concrete chain objects differ, but the bytes extracted
with `llvm-objcopy --dump-section .text` match before relocation.

In the nested test, both compilers reduce the generic loop to the same
object as direct recursion. Both emit two calls to `alloc.ctor.8` and
one `rc.drop.obj` in the concrete back edge, reconstructing the nested
`Wrap` value every iteration. This control measures the same source-level
work but leaves a substantial optimization opportunity. Its gap to the
generic loop was already present on main. The concrete edit time increased
in every paired trial, with a median increase of 21.8%.

Both the two-function and eight-function cycles have matching generic and
concrete `.text` before relocation. For each of the five local cases and
each source variant the whole object also matches across compilers.
For example, the generic mutual-recursion median fell from 164 to 137
million steps/s despite identical objects. All paired local throughput
intervals comparing compilers include zero. The main gain in these trials
comes from exposing previously opaque imported operations.

## Candidate and handwritten controls

Rates are millions of operations per second. Intervals use the paired
method described below. An interval crossing zero leaves the direction
uncertain. It cannot establish equivalence.

| Case | Generic | Handwritten | Rust | C++ | Generic vs handwritten |
| --- | ---: | ---: | ---: | ---: | ---: |
| rebuilt 1 | 209.67 | 223.75 | 232.79 | 196.88 | -5.5% [-13.2, +26.5] |
| rebuilt 2 | 115.95 | 86.00 | 113.30 | 103.43 | +10.0% [-14.2, +55.1] |
| rebuilt 4 | 100.66 | 114.01 | 115.34 | 124.51 | -14.8% [-17.4, +13.3] |
| imported 1 | 221.90 | 229.67 | 229.07 | 203.91 | +5.6% [-18.1, +22.6] |
| imported 2 | 118.94 | 131.34 | 116.92 | 106.37 | -5.9% [-29.7, +10.3] |
| imported 4 | 104.64 | 108.27 | 109.16 | 94.85 | +2.9% [-8.0, +12.0] |
| recursive | 125.48 | 142.91 | — | — | -6.6% [-39.8, +12.1] |
| nested | 89.56 | 19.71 | — | — | +562.6% [+284.9, +676.3] |
| chain | 82.26 | 85.03 | — | — | -0.2% [-12.0, +16.9] |
| mutual | 136.70 | 157.12 | — | — | +4.7% [-16.0, +23.0] |
| cycle | 178.60 | 155.66 | — | — | -4.3% [-10.9, +39.5] |

## Medians and sizes

Each cell shows baseline → candidate.

| Case | Client | Mops/s | Clean ms | Edit ms | Client text B | Executable B |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| rebuilt 1 | generic | 101.21 → 209.67 | 16,733.4 → 14,548.5 | 234.5 → 205.6 | 978 → 1,362 | 43,875,712 → 43,875,760 |
| rebuilt 1 | mono | 104.87 → 223.75 | 16,624.5 → 17,270.2 | 177.7 → 191.2 | 978 → 1,234 | 43,875,712 → 43,875,712 |
| rebuilt 2 | generic | 62.32 → 115.95 | 18,408.8 → 18,472.2 | 259.2 → 408.3 | 2,594 → 2,786 | 43,880,320 → 43,880,344 |
| rebuilt 2 | mono | 68.83 → 86.00 | 17,490.3 → 17,440.0 | 281.3 → 202.8 | 2,594 → 2,754 | 43,880,320 → 43,880,320 |
| rebuilt 4 | generic | 64.07 → 100.66 | 14,872.2 → 19,057.2 | 202.0 → 253.0 | 3,026 → 3,410 | 43,880,592 → 43,880,616 |
| rebuilt 4 | mono | 68.79 → 114.01 | 14,221.7 → 17,112.4 | 179.4 → 240.7 | 3,026 → 3,378 | 43,880,592 → 43,880,592 |
| imported 1 | generic | 192.17 → 221.90 | 19,472.6 → 21,180.8 | 184.9 → 195.4 | 1,122 → 1,282 | 43,799,568 → 43,799,656 |
| imported 1 | mono | 195.75 → 229.67 | 18,225.3 → 17,782.0 | 204.3 → 218.5 | 1,122 → 1,154 | 43,799,568 → 43,799,568 |
| imported 2 | generic | 78.22 → 118.94 | 16,763.8 → 16,120.4 | 212.4 → 160.2 | 2,546 → 2,642 | 43,800,152 → 43,800,216 |
| imported 2 | mono | 75.48 → 131.34 | 15,624.9 → 19,220.7 | 193.1 → 173.2 | 2,546 → 2,610 | 43,800,152 → 43,800,152 |
| imported 4 | generic | 69.93 → 104.64 | 18,971.0 → 16,338.4 | 248.4 → 191.3 | 2,978 → 3,138 | 43,800,432 → 43,804,592 |
| imported 4 | mono | 77.04 → 108.27 | 13,398.8 → 17,313.0 | 195.0 → 236.9 | 2,978 → 3,106 | 43,800,432 → 43,804,528 |
| recursive | generic | 117.31 → 125.48 | 16,790.3 → 15,207.5 | 210.0 → 162.6 | 386 → 386 | 43,798,880 → 43,798,880 |
| recursive | mono | 134.86 → 142.91 | 15,064.7 → 16,718.1 | 192.7 → 197.2 | 386 → 386 | 43,798,880 → 43,798,880 |
| nested | generic | 126.56 → 89.56 | 14,978.8 → 13,310.7 | 170.6 → 184.0 | 386 → 386 | 43,798,880 → 43,798,880 |
| nested | mono | 22.44 → 19.71 | 13,254.3 → 16,151.9 | 143.2 → 170.0 | 626 → 626 | 43,798,952 → 43,798,952 |
| chain | generic | 82.40 → 82.26 | 15,615.3 → 13,076.4 | 220.5 → 284.4 | 546 → 546 | 43,799,480 → 43,799,480 |
| chain | mono | 69.92 → 85.03 | 16,214.3 → 15,109.0 | 180.3 → 209.3 | 546 → 546 | 43,799,416 → 43,799,416 |
| mutual | generic | 163.74 → 136.70 | 16,725.5 → 14,059.0 | 238.3 → 183.4 | 402 → 402 | 43,798,992 → 43,798,992 |
| mutual | mono | 153.76 → 157.12 | 13,974.6 → 15,168.0 | 189.2 → 254.9 | 402 → 402 | 43,798,976 → 43,798,976 |
| cycle | generic | 171.80 → 178.60 | 15,791.4 → 14,807.7 | 254.8 → 258.0 | 690 → 690 | 43,799,320 → 43,799,320 |
| cycle | mono | 159.15 → 155.66 | 14,623.8 → 15,701.6 | 288.6 → 298.5 | 690 → 690 | 43,799,272 → 43,799,272 |

## Paired changes

Each cell gives the median percentage change by round, followed by its
two-sided sign-test interval. Positive means higher throughput or slower
compilation. The median of ratios can differ from the ratio of medians.
For timing builds the range covers all seven pairs. For runtime it spans
the sixth through sixteenth ordered changes among 21 pairs. Under independent
sampling the nominal coverage is 98.4% and 97.3% respectively. VM load can
correlate trials. No correction for multiple comparisons was applied.

| Case | Client | Throughput | Clean time | Edit time |
| --- | --- | ---: | ---: | ---: |
| rebuilt 1 | generic | +100.8% [+78.8, +168.1] | -6.9% [-22.9, +60.9] | -29.8% [-85.7, +77.8] |
| rebuilt 1 | mono | +91.2% [+61.9, +131.8] | +15.5% [-13.6, +39.8] | +24.6% [-89.4, +51.2] |
| rebuilt 2 | generic | +128.2% [+71.3, +184.8] | +7.9% [-31.3, +46.0] | +27.7% [-91.5, +572.2] |
| rebuilt 2 | mono | +58.1% [+38.0, +92.5] | +5.0% [-38.0, +35.3] | -21.4% [-74.4, +141.2] |
| rebuilt 4 | generic | +57.2% [+44.3, +86.7] | +25.1% [-11.3, +54.4] | +26.2% [-56.8, +571.0] |
| rebuilt 4 | mono | +80.0% [+40.9, +105.7] | +9.1% [-5.1, +49.4] | +26.8% [-44.6, +189.6] |
| imported 1 | generic | +16.6% [-9.5, +35.8] | +6.4% [-10.6, +29.2] | +28.1% [-52.4, +144.2] |
| imported 1 | mono | +11.9% [-11.4, +45.7] | -11.3% [-44.4, +54.6] | +21.8% [-78.1, +194.5] |
| imported 2 | generic | +53.8% [+29.9, +95.5] | +17.5% [-16.0, +51.9] | -16.6% [-83.8, +666.8] |
| imported 2 | mono | +78.8% [+55.7, +110.9] | +5.9% [-14.1, +69.3] | -10.3% [-55.7, +34.1] |
| imported 4 | generic | +43.0% [+26.0, +70.6] | -6.7% [-19.3, +5.9] | -10.9% [-42.2, +116.2] |
| imported 4 | mono | +35.5% [+19.4, +70.5] | +26.4% [-29.8, +52.5] | -13.1% [-20.1, +81.7] |
| recursive | generic | +6.5% [-20.6, +31.9] | -0.1% [-25.7, +21.3] | -4.4% [-74.2, +58.4] |
| recursive | mono | +1.9% [-11.0, +35.4] | +3.5% [-22.2, +54.1] | -14.3% [-75.3, +158.5] |
| nested | generic | -7.6% [-37.2, +42.7] | +4.0% [-49.6, +17.8] | +14.4% [-57.4, +114.0] |
| nested | mono | -3.5% [-26.0, +12.0] | -4.6% [-18.2, +36.8] | +21.8% [+4.8, +121.8] |
| chain | generic | +3.8% [-7.4, +17.5] | -16.4% [-39.1, +35.7] | +3.3% [-42.5, +105.5] |
| chain | mono | +12.3% [-11.4, +38.1] | +6.1% [-31.2, +15.7] | -1.4% [-25.3, +192.0] |
| mutual | generic | +2.3% [-16.4, +13.4] | -16.2% [-26.3, +4.0] | -23.0% [-83.4, +43.6] |
| mutual | mono | +1.7% [-25.6, +13.3] | +2.1% [-22.0, +36.1] | -3.5% [-48.0, +121.5] |
| cycle | generic | +7.0% [-11.0, +32.0] | -5.8% [-31.1, +19.7] | +3.2% [-37.9, +75.1] |
| cycle | mono | +1.2% [-8.9, +15.0] | +2.4% [-26.8, +24.3] | -8.6% [-49.1, +89.5] |
