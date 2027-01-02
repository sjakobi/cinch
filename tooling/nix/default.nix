# The bootstrap ladder as cacheable Nix outputs.
#
#   bootstrap-tools    pure-std Rust bootstrap, sharding, stage-targets, and nightly CLIs
#   seed-compiler      the pinned Rust seed (compiler/pins/stage0.lock.json)
#   provider-compiler  the pinned library producer (compiler/pins/library-provider.lock.json)
#   pins               stage0, both source snapshots and the library object:
#                      everything the pins determine, nothing the sources do
#   ladder             pins plus stages 1 to 3, built and checked by
#                      `cinch-bootstrap check` (fixed point, smokes,
#                      interface consumer, changed source)
#
# The split follows what invalidates what. The two cargo release builds are
# keyed by a pinned revision and the Rust toolchain alone, so they survive
# every commit that does not move a pin. `pins` adds the tooling that drives
# them. `ladder` is keyed by the compiler sources, so it is the per-commit
# output a binary cache serves to the next session.
#
# `ladder` builds with CINCH_BOOTSTRAP_BUILD set to its own output path:
# stage 2 and 3 receipts cover `objects.json`, which names the library object
# by absolute path, so the tree is only valid where it was built. Use it in
# place (CINCH_BOOTSTRAP_BUILD=<store path>); it is read-only, so it serves
# test runs, not rebuilds. `pins` can be copied: `cinch-bootstrap
# hydrate --from <store path>` puts it in a writable build tree. The seed in
# it still reads its runtime from the `seed-compiler` store path it was
# compiled in, which is part of the closure.
{ pkgs
  # The repository root, as a path.
, src
  # A fileset to intersect every source selection with, or null. A build
  # from a working checkout passes its tracked files here.
, tracked ? null
  # The repository the pinned revisions are fetched from. A pure evaluation
  # may fetch by revision alone, so no hash is recorded here: the bootstrap
  # checks each snapshot against the pinned source hash.
, repository ? "https://github.com/iand675/cinch.git"
, fetchPinned ? (rev: builtins.fetchGit { url = repository; inherit rev; allRefs = true; })
, llvmPackages ? pkgs.llvmPackages_20
  # Optional, explicit input to a full incremental build. No ambient host cache.
, previous ? null
, jobs ? 4
}:

let
  inherit (pkgs) lib;
  select = files:
    let chosen = lib.fileset.unions files; in
    lib.fileset.toSource {
      root = src;
      fileset = if tracked == null then chosen else lib.fileset.intersection tracked chosen;
    };
  # Local devenv evaluation sees ignored build outputs too. Never put Cargo's
  # target tree into source inputs or make cache keys depend on local binaries.
  crateSources = crate: lib.fileset.difference
    (src + "/tools/${crate}")
    (lib.fileset.maybeMissing (src + "/tools/${crate}/target"));
  readLock = path: builtins.fromJSON (builtins.readFile (src + path));
  seedLock = readLock "/compiler/pins/stage0.lock.json";
  providerLock = readLock "/compiler/pins/library-provider.lock.json";

  # Bootstrap embeds the audited runtime inputs and renders their Source ABI.
  runtimeSourceFiles = [
    (src + "/seed/runtime/src")
    (src + "/seed/runtime/Cargo.toml")
    (src + "/seed/runtime/Cargo.lock")
    (lib.fileset.maybeMissing (src + "/seed/runtime/build.rs"))
    (lib.fileset.maybeMissing (src + "/seed/runtime/abi_source_manifest.rs"))
  ];
  # Integration tests do not participate in cargo build, the pins or the ladder.
  bootstrapSourceFiles = [
    (src + "/tools/cinch-bootstrap/Cargo.toml")
    (src + "/tools/cinch-bootstrap/Cargo.lock")
    (src + "/tools/cinch-bootstrap/src")
  ] ++ runtimeSourceFiles;
  # Runtime admission captures this same native input closure, even when only
  # the selfhosted compiler is being built. Never admit a partial input set.
  nativeSeedSourceFiles = [
    (src + "/seed/src")
    (src + "/packages/stdlib")
    (src + "/seed/Cargo.toml")
    (src + "/seed/Cargo.lock")
    (src + "/seed/.cargo/config.toml")
    (lib.fileset.maybeMissing (src + "/seed/build.rs"))
  ] ++ runtimeSourceFiles ++ map
    (path: src + "/tooling/tree-sitter-cinch/${path}")
    [ "grammar.js" "tree-sitter.json" "src/scanner.c"
      "Cargo.toml" "bindings/rust/build.rs" "bindings/rust/lib.rs" ];
  # The base library is `packages/stdlib`; a revision from before it moved
  # there keeps it inside the seed directory.
  hasSharedBase = tree: builtins.pathExists (tree + "/packages/stdlib/package.toml");

  seedUsesBootstrapLibrary = tree: seedDir:
    ((builtins.fromTOML (builtins.readFile (tree + "/${seedDir}/Cargo.toml"))).dependencies or {})
      ? cinch-bootstrap;

  # Pure-std Rust bootstrap tools: zero external crates, 100% offline build.
  cinch-bootstrap-tools = pkgs.stdenv.mkDerivation {
    pname = "cinch-bootstrap-tools";
    version = "0.1.0";
    src = select bootstrapSourceFiles;
    nativeBuildInputs = [ pkgs.cargo pkgs.rustc ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR/home; mkdir -p $HOME
      cargo build --release --offline \
        --manifest-path tools/cinch-bootstrap/Cargo.toml \
        --target-dir $TMPDIR/target \
        -j $NIX_BUILD_CORES
    '';
    installPhase = ''
      mkdir -p $out/bin
      for bin in "$TMPDIR"/target/release/*; do
        if [ -f "$bin" ] && [ -x "$bin" ]; then
          cp "$bin" "$out/bin/"
        fi
      done
    '';
  };

  cinch-gates-bench = pkgs.stdenv.mkDerivation {
    pname = "cinch-gates-bench";
    version = "0.1.0";
    src = select [ (crateSources "cinch-gates-bench") ];
    nativeBuildInputs = [ pkgs.cargo pkgs.rustc ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR/home; mkdir -p "$HOME"
      cargo build --release --offline --locked \
        --manifest-path tools/cinch-gates-bench/Cargo.toml \
        --target-dir "$TMPDIR/target" -j "$NIX_BUILD_CORES"
    '';
    installPhase = ''
      mkdir -p "$out/bin"
      for bin in cinch-formal-gates cinch-tcb-allowlist cinch-kernel-abi \
        cinch-http-conformance cinch-engine-bench cinch-compare-baseline; do
        cp "$TMPDIR/target/release/$bin" "$out/bin/$bin"
      done
    '';
  };

  # Auxiliary std-only tools share bootstrap's JSON, hashing and receipt APIs.
  stdTool = crate: extraSources: pkgs.stdenv.mkDerivation {
    pname = crate;
    version = "0.1.0";
    src = select ([ (crateSources crate) ] ++ bootstrapSourceFiles ++ extraSources);
    nativeBuildInputs = [ pkgs.cargo pkgs.rustc ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR/home; mkdir -p "$HOME"
      cargo build --release --offline --locked \
        --manifest-path tools/${crate}/Cargo.toml \
        --target-dir "$TMPDIR/target" -j "$NIX_BUILD_CORES"
    '';
    installPhase = ''
      mkdir -p "$out/bin"
      cp "$TMPDIR/target/release/${crate}" "$out/bin/"
    '';
  };
  cinch-tooling = stdTool "cinch-tooling" [ (crateSources "cinch-unicode-tools") ];
  cinch-stdlib-bench = stdTool "cinch-stdlib-bench" [ (src + "/tooling/stdlib-bench.cinch") ];
  cinch-malleable = stdTool "cinch-malleable" [ (src + "/experiments/malleable-syntax") ];
  cinch-unicode-tools = stdTool "cinch-unicode-tools" [];
  cinch-base32-bench = stdTool "cinch-base32-bench" [];

  # Pure-std Rust `cinch-llvm-daemon` frontend/socket orchestrator (zero external crates).
  cinch-llvm-daemon = pkgs.stdenv.mkDerivation {
    pname = "cinch-llvm-daemon";
    version = "0.1.0";
    src = select [ (crateSources "cinch-llvm-daemon") ];
    nativeBuildInputs = [ pkgs.cargo pkgs.rustc ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR/home; mkdir -p "$HOME"
      cargo build --release --offline \
        --manifest-path tools/cinch-llvm-daemon/Cargo.toml \
        --target-dir "$TMPDIR/target" -j "$NIX_BUILD_CORES"
    '';
    installPhase = ''
      mkdir -p $out/bin
      cp "$TMPDIR/target/release/cinch-llvm-daemon" "$out/bin/"
    '';
  };

  # Native C++ `libLLVM` (`IRSLAB1` -> `llvm::IRBuilder` -> `PassBuilder` -> `TargetMachine`)
  # resident daemon & one-shot `.o` emitter built strictly against Nix `llvmPackages.libllvm` + `lld`.
  cinch-llvm-daemon-native = pkgs.stdenv.mkDerivation {
    pname = "cinch-llvm-daemon-native";
    version = "0.1.0";
    src = select [ (src + "/tools/cinch-llvm-daemon/cpp") ];
    nativeBuildInputs = [ llvmPackages.clang llvmPackages.libllvm.dev ];
    buildInputs = [
      llvmPackages.libllvm.lib
      llvmPackages.lld
      pkgs.zlib
      pkgs.zstd
      pkgs.libxml2
    ] ++ lib.optionals pkgs.stdenv.isLinux [
      pkgs.ncurses
    ];
    dontConfigure = true;
    buildPhase = ''
      LLVM_CFG="${llvmPackages.libllvm.dev}/bin/llvm-config"
      LLVM_LIBS="$("$LLVM_CFG" --link-shared --libs 2>/dev/null || "$LLVM_CFG" --libs core passes native target)"
      ${llvmPackages.clang}/bin/clang++ -std=c++17 -O2 \
        tools/cinch-llvm-daemon/cpp/llvm_daemon.cpp \
        $("$LLVM_CFG" --cxxflags --ldflags) \
        $LLVM_LIBS \
        $("$LLVM_CFG" --system-libs) \
        -Wl,-rpath,${llvmPackages.libllvm.lib}/lib \
        -o cinch-llvm-daemon-native
    '';
    installPhase = ''
      mkdir -p $out/bin
      cp cinch-llvm-daemon-native $out/bin/cinch-llvm-daemon-native
    '';
  };

  # One release build of a pinned revision's compiler. Nothing from the
  # current tree enters it.
  #
  # The driver finds its runtime sources where it was compiled
  # (`env!("CARGO_MANIFEST_DIR")/runtime`) and links the release archive it
  # finds there, rebuilding it when a source is newer. A binary compiled in
  # the sandbox's build directory would look for a path that is gone by the
  # time anything runs it. So the sources are copied into the output and the
  # compiler and its runtime archive are built there: the path the binary
  # remembers is its own store path, which a consumer's closure carries, and
  # the archive is already as new as its sources.
  pinnedCompiler = name: lock:
    let
      tree = fetchPinned lock.revision;
      seedDir = if builtins.pathExists (tree + "/seed/Cargo.toml") then "seed" else "compiler";
      usesBootstrap = seedUsesBootstrapLibrary tree seedDir;
      sharedBase = hasSharedBase tree;
    in
    pkgs.rustPlatform.buildRustPackage {
      pname = "cinch-${name}";
      version = builtins.substring 0 12 lock.revision;
      src = tree;
      sourceRoot = "source/${seedDir}";
      cargoLock.lockFile = tree + "/${seedDir}/Cargo.lock";
      nativeBuildInputs = [ pkgs.tree-sitter pkgs.nodejs ];
      postUnpack = ''
        chmod -R u+w source
      '';
      buildPhase = ''
        runHook preBuild
        mkdir -p $out/src/tooling
        cp -r ../${seedDir} $out/src/${seedDir}
        cp -r ../tooling/tree-sitter-cinch $out/src/tooling/tree-sitter-cinch
        ${lib.optionalString usesBootstrap ''
          mkdir -p $out/src/tools
          cp -r ../tools/cinch-bootstrap $out/src/tools/cinch-bootstrap
        ''}
        ${lib.optionalString sharedBase ''
          mkdir -p $out/src/packages
          cp -r ../packages/stdlib $out/src/packages/stdlib
        ''}
        # The vendoring configuration was written for the unpacked tree, and
        # Cargo looks for it upward from the directory it runs in.
        vendored=$(grep -rls vendored-sources "$NIX_BUILD_TOP"/.cargo "$NIX_BUILD_TOP"/source/.cargo .cargo ''${CARGO_HOME:-} 2>/dev/null | head -1)
        cd $out/src/${seedDir}
        cargo build --config "$vendored" --release --frozen --bin cinch --target-dir $TMPDIR/target -j $NIX_BUILD_CORES
        cargo build --config "$vendored" --release --frozen --manifest-path runtime/Cargo.toml --target-dir runtime/target
        runHook postBuild
      '';
      installPhase = ''
        runHook preInstall
        mkdir -p $out/bin
        cp $TMPDIR/target/release/cinch $out/bin/cinch
        find runtime/target -mindepth 1 -maxdepth 1 ! -name release -exec rm -rf {} +
        find runtime/target/release -mindepth 1 -maxdepth 1 ! -name libcinchruntime.a -exec rm -rf {} +
        runHook postInstall
      '';
      doCheck = false;
      dontStrip = true;
      dontPatchShebangs = true;
    };

  seed-compiler = pinnedCompiler "seed" seedLock;
  provider-compiler = pinnedCompiler "provider" providerLock;

  # `git archive REV compiler tooling/tree-sitter-cinch/...` without git.
  archive = lock:
    let
      tree = fetchPinned lock.revision;
      seedDir = if builtins.pathExists (tree + "/seed/Cargo.toml") then "seed" else "compiler";
    in pkgs.runCommand "cinch-source-${builtins.substring 0 12 lock.revision}.tar" { } ''
    cd ${tree}
    # The store may hard-link identical files; the driver admits only plain
    # files and directories, so archive each one whole.
    tar --hard-dereference --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -cf $out \
      ${seedDir} ${lib.optionalString (seedUsesBootstrapLibrary tree seedDir) "tools/cinch-bootstrap"} \
      ${lib.optionalString (hasSharedBase tree) "packages/stdlib"} \
      $(for f in grammar.js tree-sitter.json src/scanner.c Cargo.toml bindings/rust/build.rs bindings/rust/lib.rs; do
        [ -e tooling/tree-sitter-cinch/$f ] && echo tooling/tree-sitter-cinch/$f; done)
  '';

  archives = pkgs.linkFarm "cinch-source-archives" (
    [ { name = "${seedLock.revision}.tar"; path = archive seedLock; } ]
    ++ lib.optional (providerLock.revision != seedLock.revision)
      { name = "${providerLock.revision}.tar"; path = archive providerLock; }
  );
  prebuilt = pkgs.linkFarm "cinch-prebuilt-compilers" (
    [ { name = "${seedLock.source_sha256}/cinch"; path = "${seed-compiler}/bin/cinch"; } ]
    ++ lib.optional (providerLock.source_sha256 != seedLock.source_sha256)
      { name = "${providerLock.source_sha256}/cinch"; path = "${provider-compiler}/bin/cinch"; }
  );

  tools = [
    cinch-bootstrap-tools pkgs.cargo pkgs.rustc pkgs.gnutar
    llvmPackages.clang llvmPackages.llvm llvmPackages.bintools
  ];

  environment = ''
    export HOME=$TMPDIR/home; mkdir -p $HOME
    export CINCH_CLANG=${llvmPackages.clang}/bin/clang
    export CINCH_SOURCE_ARCHIVES=${archives}
    export CINCH_PREBUILT_COMPILERS=${prebuilt}
    export CINCH_BUILD_SLOTS=1 CINCH_BUILD_SLOTS_DIR=$TMPDIR/slots
    export CINCH_CARGO_JOBS=${toString jobs}
    export CARGO_NET_OFFLINE=true
  '';

  # Only what the pins and their driver read.
  pinSourceFiles = bootstrapSourceFiles ++ [
    (src + "/compiler/pins/stage0.lock.json") (src + "/compiler/pins/library-provider.lock.json")
    (src + "/compiler/pins/library-object-roots.json")
    (src + "/compiler/cinch/runtime-abi.cinch")
  ];
  pinSources = select pinSourceFiles;

  pins = pkgs.stdenv.mkDerivation {
    pname = "cinch-bootstrap-pins";
    version = "${builtins.substring 0 8 seedLock.revision}-${builtins.substring 0 8 providerLock.revision}";
    src = pinSources;
    nativeBuildInputs = tools;
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      ${environment}
      export CINCH_BOOTSTRAP_BUILD=$out
      cinch-bootstrap pins --no-pgo -j ${toString jobs}
    '';
    installPhase = ''
      rm -rf $out/cargo $out/library-cargo $out/library-runtime $out/.lock
    '';
  };

  # The compiler bundle and canonical native/runtime identity closure must
  # travel together; omitting native inputs disables selected-runtime admission.
  ladderSources = select (pinSourceFiles ++ nativeSeedSourceFiles ++ [
    (lib.fileset.maybeMissing (src + "/compiler/pins/module-object-roots.json"))
    (src + "/packages/terminal-ui")
    (lib.fileset.fileFilter
      (file: lib.hasSuffix ".cinch" file.name)
      (src + "/compiler/cinch"))
    (src + "/compiler/programs/Run.Pipeline.cinch")
    (src + "/examples/compiler/fib.cinch")
  ]);

  ladder = pkgs.stdenv.mkDerivation {
    pname = "cinch-bootstrap-ladder";
    version = "0";
    src = ladderSources;
    nativeBuildInputs = tools;
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      ${environment}
      export CINCH_BOOTSTRAP_BUILD=$out
      # Keep the content-addressed native objects and the matching profile.
      # Never carry forward stage receipts, binaries or frontend results.
      export CINCH_SHARED_CACHE="$TMPDIR/cache"
      mkdir -p "$out" "$CINCH_SHARED_CACHE"
      ${lib.optionalString (previous != null) ''
        cp -R ${previous}/reuse/. "$CINCH_SHARED_CACHE/"
        # Advisory roots avoid a second frontend walk to rediscover the
        # same specializations. The driver prunes obsolete requests.
        if test -f ${previous}/stage2/discovered-roots.json; then
          cp ${previous}/stage2/discovered-roots.json "$CINCH_SHARED_CACHE/module-roots.json"
        fi
        chmod -R u+w "$CINCH_SHARED_CACHE"
        # Hits are touched by ObjectCache. Omit unused inherited objects.
        touch "$TMPDIR/before"
        touch -t 200001010000 "$CINCH_SHARED_CACHE"/shard-cache/*.o
      ''}
      cinch-bootstrap hydrate --from ${pins}
      cinch-bootstrap check -j ${toString jobs}
      ${lib.optionalString (previous != null) ''
        find "$CINCH_SHARED_CACHE/shard-cache" -name '*.o' ! -newer "$TMPDIR/before" -delete
      ''}
      mkdir -p "$out/reuse/pgo"
      cp "$CINCH_SHARED_CACHE"/pgo/*-cinch.{json,profdata} "$out/reuse/pgo/"
      mv "$CINCH_SHARED_CACHE/shard-cache" "$out/reuse/"
    '';
    installPhase = ''
      rm -rf $out/cargo $out/library-cargo $out/library-runtime $out/.lock \
        $out/smoke $out/changed-source $out/shards
      ln -s stage3/cinch $out/cinch
    '';
  };
in
{
  cinch-clang = llvmPackages.clang;
  cinch-lld = llvmPackages.lld;
  inherit cinch-bootstrap-tools cinch-gates-bench cinch-tooling cinch-stdlib-bench cinch-malleable
    cinch-unicode-tools cinch-base32-bench cinch-llvm-daemon cinch-llvm-daemon-native
    stdTool seed-compiler provider-compiler pins ladder;
}
