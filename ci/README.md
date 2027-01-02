# Running Cinch checks

From the repository root, `ci/buck package` runs `buck2 run //:package` with
Buck2 from flake.lock. In the Nix dev shell use Buck2 directly. Use a clean
checkout with Nix flakes, Git, Rust/Cargo and the Node version in
website/.node-version. Run on the target architecture. The compiler builds
on x86_64 Linux, arm64 Linux and arm64 macOS.

| Target | Work included |
| --- | --- |
| `//:diagnostics` | Compiler layout, checkout runtime unit and allocator tests, and bootstrap driver tests |
| `//:pins` | Platform check, pinned compilers and runtime |
| `//:ladder` | Pins and the checked bootstrap ladder |
| `//:native` | Ladder, seven tool crates, Stage 3 LSP and model CLI |
| `//:package` | Diagnostics, native checks and the distribution in dist/ |
| `//:registry` | Registry suite, requires loopback sockets |
| `//:website` | Installer and ignore tests, Astro check, build and audits |
| `//:hosting` | NixOS evaluation with fixture hardware and forum settings |
| `//:hosting-vm` | Boot a disposable x86_64 Linux guest twice on a KVM builder |
| `//:web` | Registry, website and hosting |
| `//:ci` | Package and web for the current host |
| `//:publication-tests` | Offline tests for the publication tool |

The hosted macOS VM lacks an OpenCL GPU. Its checkout runtime suite
excludes the two tests that require that device. Local runs include them.

Inspect dependencies with `buck2 uquery 'deps(//:ci)'`. The rule in
pipeline.bzl walks dependencies in declaration order and removes repeated
steps. Each RunInfo invokes run.sh once. Commands run in the checkout and
fail on the first error. Use distinct checkouts for concurrent runs. Nix
owns compiler caching, Cargo owns incremental Rust work and npm owns site
dependencies. A bare `buck2 build` does not execute these checks.

A new CI provider needs to check out the exact revision and invoke
`ci/buck package` once per architecture with CINCH_REVISION and
CINCH_DIST_SYSTEM, upload dist/, then run `ci/buck web` once on Linux.
Run these jobs on isolated workers without production credentials. The VPS
runs no CI agent. GitHub currently handles triggers, matrix scheduling, cache
authentication, artifacts, release promotion and train operations. The
nightly tool still looks up Actions run IDs by ladder-cache.yml. Keep that
adapter until the release backend changes. The daily Vercel hook lives in
website.yml and can also be requested with its refresh input on main.
