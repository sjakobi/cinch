#!/usr/bin/env bash
# Buck resolves and orders the stages. Keep the checkout as the working tree
# so Nix, Cargo and npm retain their own caches and can inspect Git metadata.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ " $* " == *" website-deploy "* ]]; then
  [[ -z ${CI:-} && ${CINCH_DEPLOY_HOST:-} == root@?* ]] || {
    echo "Manual deployment requires CINCH_DEPLOY_HOST=root@HOST outside CI" >&2
    exit 1
  }
  if [[ -z ${CINCH_CATALOGUE_REGISTRY:-} ]]; then
    export CINCH_CATALOGUE_OFFLINE=1
  fi
fi
for step in "$@"; do
  echo "==> $step" >&2
  case "$step" in
    layout) tooling/check-compiler-layout.sh ;;
    diagnostics)
      cargo test --offline --manifest-path tools/cinch-bootstrap/Cargo.toml -j 2 \
        --lib --test bootstrap_tests --test concurrent_bootstrap_tests \
        --test filter_tests --test nightly_tests --test shard_ir_tests \
        --test stage_targets_tests --test isa_admission_tests ;;
    pins)
      system=$(nix eval --impure --raw --expr builtins.currentSystem)
      if [[ ${CINCH_DIST_SYSTEM:-$system} != "$system" ]]; then
        echo "Expected $CINCH_DIST_SYSTEM, found $system" >&2
        exit 1
      fi
      nix build -L --accept-flake-config .#cinch-pins --out-link result-pins ;;
    ladder) nix build -L --accept-flake-config .#cinch-ladder --out-link result-ladder ;;
    native)
      CINCH_BOOTSTRAP_BUILD=$(readlink -f result-ladder)
      export CINCH_BOOTSTRAP_BUILD CINCH_ROOT="$PWD"
      clang_dir=$(nix build --accept-flake-config --no-link --print-out-paths .#cinch-clang)
      export CINCH_CLANG="$clang_dir/bin/clang"
      "$CINCH_CLANG" --version
      for crate in cinch-bootstrap cinch-gates-bench cinch-tooling cinch-stdlib-bench cinch-malleable cinch-unicode-tools cinch-base32-bench; do
        cargo test --offline --manifest-path "tools/$crate/Cargo.toml" -j 2
      done
      sh tooling/tests/run_stage3_lsp.sh ;;
    package)
      revision=$(git rev-parse HEAD)
      test "${CINCH_REVISION:-$revision}" = "$revision"
      cargo run --release --offline --manifest-path tools/cinch-bootstrap/Cargo.toml \
        --bin cinch-nightly -- package --ladder result-ladder \
        --system "$system" --revision "$revision" --out dist
      cp tooling/nightly-release.md dist/README.md ;;
    registry) (cd registry && npm test) ;;
    website-check) (
      python3 infra/test_site.py
      cd website
      bash scripts/test-vercel-ignore.sh
      sh ../tooling/tests/test_install_sh.sh
      npm ci
      npm run check
    ) ;;
    website-build) (cd website && npm run build) ;;
    website-audit) (
      cd website
      npm run verify:preview
      npm run verify:downloads
      npm run verify:hoogle
    ) ;;
    website-deploy) bash infra/deploy-site.sh ;;
    hosting) nix eval --json .#hostingCheck ;;
    hosting-vm) nix build -L --no-link .#checks.x86_64-linux.community-vm ;;
    publication-tests) cargo test --offline --manifest-path tools/cinch-bootstrap/Cargo.toml --test nightly_tests ;;
    *) echo "Unknown CI step: $step" >&2; exit 2 ;;
  esac
done
