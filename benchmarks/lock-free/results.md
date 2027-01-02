# Managed coordination measurements

The [workloads](README.md) at `36a211619` ran with Stage 3 from
`23c81df50` on a Linux AMD EPYC 9V74 VM with five visible CPUs and four
CPUs of quota. The [raw trials](samples.json) include source, compiler
and binary hashes. The toolchains were LLVM and Clang 20.1.8 and Rust
1.100.0. The runners compiled each provider with `--release`,
removed its temporary source and emitted release client IR for Clang -O2.
The eight package test suites passed eight times each with one and four scheduler
threads and leak checking enabled (128 executions).

Each case uses one warmup block and 21 measured blocks, each in shuffled
language order. A common timer runs from last arrival to last completion,
including scheduling delays. Workers have no CPU pinning. Columns show
median rates in millions per second. Ratios divide Cinch throughput by
reference throughput within a block and report the median with the sixth
and sixteenth ordered values in brackets. This is a sign-test interval
with 97.3% nominal coverage per comparison under independent sampling.
Shared VM load may correlate rounds. There is no adjustment for multiple
comparisons. Ratios above one favor Cinch.

## Findings

Throughput of typed fetch-add in a client is a poor predictor of these
public APIs. Inspecting the separately emitted release `library.ll` for
`lock-free/word` shows calls to the imported U64 load and CAS wrappers
inside the borrowed `try-add` entry. The success path constructs an
`Applied` result using `alloc.ctor.8`. At four shared workers the counter
completed 24.53 million successful increments per second, versus 70.55
in Rust and 59.83 in C++. Counting attempts alone overstates progress.

The SPSC ring reached 5.82 million transfers/s at capacity 1,024, compared
with 229.05 for rtrb and 277.53 for Rigtorp. Both Cinch cursors are checked
on each attempt. The emitted `poll` body contains atomic wrapper calls,
reference-count operations, `arrayGet` and allocation of a successful
result. The ring stores separate managed cells. The references can cache
cursor positions and use contiguous storage. Neither the timing nor IR
isolates the contribution of any individual cost.

Even with no collisions in the Cinch table, the four-worker shared word
map handled 9.25 million operations/s versus 47.95 for DashMap and 44.33
for parallel-hashmap. The Cinch hit path still builds an optional result.

Across the 60 workloads every paired median was below one against both
references. The highest ratios were 0.603 against Rust for a one-slot
SPSC ring and 0.642 against C++ for the four-worker shared mailbox.
The lowest were 0.008 and 0.016 for the one-reader snapshot, where the
allocation and copy contract differs most. For two producers and two
consumers the short deque delivered 1.53 million transfers/s versus
13.96 for Crossbeam and 14.26 for Rigtorp. The bounded deque pays for
slot acquisition and return in addition to the update of its order word.

These results leave a large gap to competitive throughput. A useful next
experiment would measure eliminating short-lived result allocations and
specializing inside provider builds independently, then compare contiguous
managed storage against per-slot allocations with the same queue protocol.
No runtime changes were made for these trials.

Clang warned that it was overriding the IR target triple for the host.
The linker also warned about text relocations in the linked provider
(`data/sql` symbols in a PIE). All controls and measured clients ran to
completion. The separate [default-provider run](default-provider-samples.json)
used the same workloads and an earlier build configuration. Its samples
are excluded from the following tables.

## Word protocols

Each worker makes one million attempts. Cells show attempts / successes
per second in millions. Ratios use successes. A ready-set drain can
consume multiple bits. Counter, mailbox and slot attempts can lose races.

| Case | Cinch | Rust | C++ | Cinch / Rust | Cinch / C++ |
| --- | ---: | ---: | ---: | ---: | ---: |
| counter-1-shared | 21.43 / 21.43 | 165.45 / 165.45 | 159.82 / 159.82 | 0.140 [0.097, 0.149] | 0.124 [0.097, 0.168] |
| counter-2-private | 43.15 / 43.15 | 420.62 / 420.62 | 391.75 / 391.75 | 0.094 [0.076, 0.104] | 0.093 [0.086, 0.115] |
| counter-2-shared | 30.28 / 24.92 | 80.09 / 57.15 | 90.04 / 60.14 | 0.430 [0.347, 0.547] | 0.367 [0.323, 0.510] |
| counter-4-private | 48.79 / 48.79 | 415.60 / 415.60 | 405.83 / 405.83 | 0.120 [0.082, 0.165] | 0.114 [0.102, 0.167] |
| counter-4-shared | 34.51 / 24.53 | 94.89 / 70.55 | 86.34 / 59.83 | 0.349 [0.287, 0.546] | 0.400 [0.308, 0.495] |
| mailbox-1-shared | 20.19 / 20.19 | 120.21 / 120.21 | 120.79 / 120.79 | 0.182 [0.123, 0.244] | 0.147 [0.122, 0.225] |
| mailbox-2-private | 33.10 / 33.10 | 250.41 / 250.41 | 284.02 / 284.02 | 0.129 [0.108, 0.148] | 0.121 [0.104, 0.137] |
| mailbox-2-shared | 21.19 / 14.76 | 47.84 / 38.63 | 50.86 / 35.47 | 0.436 [0.361, 0.517] | 0.472 [0.390, 0.504] |
| mailbox-4-private | 33.43 / 33.43 | 253.05 / 253.05 | 257.80 / 257.80 | 0.122 [0.104, 0.149] | 0.123 [0.093, 0.159] |
| mailbox-4-shared | 25.66 / 18.19 | 46.67 / 31.06 | 45.58 / 30.75 | 0.569 [0.475, 0.727] | 0.642 [0.464, 0.717] |
| ready-1-shared | 45.77 / 45.77 | 137.96 / 137.96 | 121.64 / 121.64 | 0.359 [0.294, 0.418] | 0.381 [0.335, 0.470] |
| ready-2-private | 70.89 / 70.89 | 197.11 / 197.11 | 171.07 / 171.07 | 0.385 [0.345, 0.497] | 0.391 [0.356, 0.496] |
| ready-2-shared | 19.72 / 19.72 | 51.90 / 51.90 | 53.79 / 53.79 | 0.396 [0.312, 0.484] | 0.379 [0.300, 0.489] |
| ready-4-private | 60.77 / 60.77 | 152.24 / 152.24 | 148.19 / 148.19 | 0.354 [0.268, 0.520] | 0.445 [0.305, 0.511] |
| ready-4-shared | 20.44 / 20.44 | 46.39 / 46.39 | 45.70 / 45.70 | 0.401 [0.384, 0.532] | 0.474 [0.336, 0.496] |
| slots-1-shared | 18.46 / 18.46 | 98.97 / 98.97 | 111.14 / 111.14 | 0.193 [0.150, 0.219] | 0.170 [0.135, 0.180] |
| slots-2-private | 19.98 / 19.98 | 122.29 / 122.29 | 109.48 / 109.48 | 0.154 [0.119, 0.208] | 0.149 [0.118, 0.221] |
| slots-2-shared | 23.78 / 15.83 | 50.01 / 29.45 | 52.13 / 32.65 | 0.543 [0.477, 0.649] | 0.475 [0.409, 0.566] |
| slots-4-private | 17.87 / 17.87 | 125.51 / 125.51 | 122.87 / 122.87 | 0.151 [0.115, 0.198] | 0.159 [0.108, 0.205] |
| slots-4-shared | 19.96 / 12.95 | 43.22 / 29.05 | 43.09 / 28.89 | 0.434 [0.380, 0.592] | 0.403 [0.351, 0.497] |

## Data structures

An SPSC trial delivers one million words. Map and radix trials perform
one million operations per worker on preloaded keys. The Cinch keys have
distinct home buckets in the linear table. The two controls for radix
are general maps. Snapshot trials perform 100,000 reads or publications
per worker. The Cinch reader copies eight words into an immutable array.
Each remaining trial transfers 120,000 tickets total, counting a push
and its removal together once. See the [capacity, checks and retry
rules](README.md) before comparing different algorithms.

| Case | Cinch | Rust | C++ | Cinch / Rust | Cinch / C++ |
| --- | ---: | ---: | ---: | ---: | ---: |
| spsc-1 | 5.35 | 8.87 | 9.70 | 0.603 [0.467, 0.677] | 0.507 [0.442, 0.591] |
| spsc-8 | 5.29 | 50.52 | 56.25 | 0.106 [0.091, 0.133] | 0.110 [0.088, 0.130] |
| spsc-64 | 5.92 | 155.80 | 201.99 | 0.032 [0.025, 0.050] | 0.029 [0.020, 0.050] |
| spsc-1024 | 5.82 | 229.05 | 277.53 | 0.024 [0.022, 0.037] | 0.024 [0.014, 0.028] |
| spsc-4096 | 6.22 | 175.72 | 239.42 | 0.026 [0.022, 0.040] | 0.023 [0.017, 0.055] |
| map-1-shared | 6.83 | 42.86 | 70.06 | 0.154 [0.120, 0.182] | 0.101 [0.078, 0.117] |
| map-2-private | 8.01 | 68.66 | 103.57 | 0.126 [0.107, 0.137] | 0.084 [0.077, 0.091] |
| map-2-shared | 8.16 | 50.57 | 37.63 | 0.150 [0.132, 0.179] | 0.176 [0.146, 0.227] |
| map-4-private | 14.13 | 92.83 | 141.28 | 0.135 [0.120, 0.176] | 0.095 [0.075, 0.118] |
| map-4-shared | 9.25 | 47.95 | 44.33 | 0.180 [0.165, 0.241] | 0.220 [0.203, 0.240] |
| radix-1-shared | 5.55 | 52.59 | 72.36 | 0.105 [0.089, 0.134] | 0.087 [0.064, 0.099] |
| radix-2-private | 7.24 | 72.92 | 104.45 | 0.105 [0.091, 0.123] | 0.071 [0.060, 0.085] |
| radix-2-shared | 7.08 | 65.68 | 57.21 | 0.108 [0.099, 0.133] | 0.118 [0.093, 0.135] |
| radix-4-private | 9.08 | 79.74 | 109.92 | 0.123 [0.104, 0.134] | 0.090 [0.078, 0.098] |
| radix-4-shared | 8.09 | 59.90 | 42.32 | 0.135 [0.119, 0.162] | 0.182 [0.148, 0.216] |
| snapshot-1r-0w | 1.00 | 140.74 | 69.75 | 0.008 [0.006, 0.012] | 0.016 [0.007, 0.029] |
| snapshot-1r-1w | 1.21 | 10.86 | 22.57 | 0.107 [0.084, 0.124] | 0.054 [0.041, 0.059] |
| snapshot-2r-0w | 1.38 | 135.09 | 16.19 | 0.012 [0.008, 0.015] | 0.071 [0.061, 0.095] |
| snapshot-3r-1w | 1.54 | 15.23 | 19.66 | 0.102 [0.081, 0.141] | 0.075 [0.064, 0.101] |
| snapshot-4r-0w | 1.42 | 105.89 | 17.99 | 0.014 [0.009, 0.020] | 0.072 [0.060, 0.098] |
| fifo-1 | 5.04 | 131.79 | 92.26 | 0.036 [0.029, 0.046] | 0.052 [0.046, 0.059] |
| fifo-2 | 4.73 | 106.29 | 72.53 | 0.039 [0.036, 0.052] | 0.062 [0.050, 0.080] |
| fifo-4 | 3.52 | 94.93 | 64.90 | 0.035 [0.027, 0.045] | 0.059 [0.050, 0.074] |
| fifo-8 | 2.91 | 65.30 | 53.15 | 0.049 [0.029, 0.127] | 0.059 [0.046, 0.078] |
| fifo-12 | 3.11 | 83.11 | 39.60 | 0.037 [0.030, 0.059] | 0.058 [0.051, 0.093] |
| mpmc-1p-2c | 1.58 | 14.34 | 22.97 | 0.082 [0.056, 0.165] | 0.078 [0.043, 0.111] |
| mpmc-1p-3c | 1.24 | 10.09 | 12.51 | 0.107 [0.079, 0.155] | 0.107 [0.073, 0.152] |
| mpmc-2p-1c | 0.85 | 13.22 | 12.59 | 0.069 [0.049, 0.097] | 0.076 [0.050, 0.171] |
| mpmc-2p-2c | 1.53 | 13.96 | 14.26 | 0.083 [0.057, 0.144] | 0.113 [0.075, 0.152] |
| mpmc-3p-1c | 0.88 | 12.07 | 8.67 | 0.071 [0.049, 0.100] | 0.090 [0.061, 0.144] |
| stack-1-shared | 3.83 | 35.17 | 39.49 | 0.116 [0.093, 0.151] | 0.095 [0.071, 0.133] |
| stack-2-private | 4.76 | 45.45 | 69.71 | 0.098 [0.077, 0.134] | 0.059 [0.041, 0.097] |
| stack-2-shared | 2.43 | 13.50 | 14.69 | 0.199 [0.100, 0.345] | 0.162 [0.068, 0.294] |
| stack-4-private | 4.96 | 52.06 | 73.03 | 0.102 [0.092, 0.122] | 0.077 [0.065, 0.095] |
| stack-4-shared | 2.45 | 10.43 | 16.01 | 0.239 [0.189, 0.282] | 0.152 [0.131, 0.242] |
| steal-1-mixed | 2.83 | 20.43 | 24.78 | 0.128 [0.099, 0.284] | 0.102 [0.078, 0.197] |
| steal-1-remote | 2.23 | 14.63 | 21.57 | 0.159 [0.107, 0.194] | 0.120 [0.084, 0.145] |
| steal-2-mixed | 1.82 | 9.60 | 23.12 | 0.182 [0.104, 0.332] | 0.086 [0.051, 0.164] |
| steal-2-remote | 1.30 | 7.32 | 10.89 | 0.180 [0.145, 0.218] | 0.116 [0.086, 0.181] |
| steal-3-remote | 1.03 | 6.01 | 5.74 | 0.170 [0.127, 0.196] | 0.157 [0.114, 0.325] |
