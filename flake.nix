{
  description = "Cinch: the bootstrap ladder as cacheable outputs";

  nixConfig = {
    extra-substituters = [ "https://cinch.cachix.org" ];
    extra-trusted-public-keys = [ "cinch.cachix.org-1:XHvabr/CyPVM5udysOe7CNfkqfaExPWQPUiICjI7Bdk=" ];
  };

  # flake.lock holds the same nixpkgs revision as devenv.lock, so both entry
  # points build with one toolchain. Move them together.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      each = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      mkGfxGen = pkgs:
        pkgs.rustPlatform.buildRustPackage {
          pname = "cinch-gfx-gen";
          version = "0.1.0";
          src = ./tools/gfx-gen;
          cargoLock.lockFile = ./tools/gfx-gen/Cargo.lock;
        };
      mkGfxTools = pkgs:
        let
          gfxGen = mkGfxGen pkgs;
          vkXml = "${pkgs.vulkan-headers}/share/vulkan/registry/vk.xml";
          glHeader =
            if pkgs.stdenv.isLinux
            then "${pkgs.libGL.dev}/include/GL/glcorearb.h"
            else "/usr/include/GL/glcorearb.h";
          genVulkan = pkgs.writeShellScriptBin "cinch-gen-vulkan" ''
            exec ${gfxGen}/bin/cinch-gfx-gen vulkan --vk-xml "''${CINCH_VK_XML:-${vkXml}}" --out "''${1:-packages/vulkan}" "''${@:2}"
          '';
          genOpengl = pkgs.writeShellScriptBin "cinch-gen-opengl" ''
            exec ${gfxGen}/bin/cinch-gfx-gen opengl --gl-header "''${CINCH_GL_HEADER:-${glHeader}}" --out "''${1:-packages/opengl}" "''${@:2}"
          '';
          genGfx = pkgs.writeShellScriptBin "cinch-gen-gfx" ''
            exec ${gfxGen}/bin/cinch-gfx-gen all --vk-xml "''${CINCH_VK_XML:-${vkXml}}" --gl-header "''${CINCH_GL_HEADER:-${glHeader}}" --out-root "''${1:-packages}" "''${@:2}"
          '';
        in
        {
          inherit gfxGen vkXml glHeader genVulkan genOpengl genGfx;
        };
      mkVmTools = pkgs:
        let
          vmRuntimeInputs = [
            pkgs.bash
            pkgs.coreutils
            pkgs.curl
            pkgs.gnugrep
            pkgs.gawk
            pkgs.gnused
            pkgs.gzip
            pkgs.bzip2
            pkgs.xz
            pkgs.zstd
            pkgs.jq
            pkgs.openssh
            pkgs.qemu
            pkgs.socat
            pkgs.swtpm
            pkgs.xorriso
          ] ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
            pkgs.qemu-user
          ] ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
            pkgs.lima
          ];
          vmSrc = ./tooling/vm;
          cinchVm = pkgs.writeShellApplication {
            name = "cinch-vm";
            runtimeInputs = vmRuntimeInputs;
            runtimeEnv = {
              CINCH_QEMU_SHARE = "${pkgs.qemu}/share/qemu";
              CINCH_VM_MATRIX = "${vmSrc}/matrix.json";
            };
            text = ''
              exec ${pkgs.bash}/bin/bash ${vmSrc}/cinch-vm.sh "$@"
            '';
          };
          vmTest = pkgs.writeShellApplication {
            name = "vm-test";
            runtimeInputs = [ cinchVm ];
            text = ''
              cinch-vm doctor
              echo ""
              if [ "$#" -eq 0 ]; then
                exec cinch-vm test --all
              else
                exec cinch-vm test "$@"
              fi
            '';
          };
        in
        {
          inherit cinchVm vmTest;
        };
    in
    {
      checks.x86_64-linux.community-vm = import ./infra/ovh/vm.nix {
        pkgs = nixpkgs.legacyPackages.x86_64-linux;
      };
      hostingCheck = {
        base = import ./infra/ovh/check.nix { nixpkgs = nixpkgs.outPath; };
        community = import ./infra/check.nix { nixpkgs = nixpkgs.outPath; };
      };
      packages = each (pkgs:
        let
          ladder = import ./tooling/nix { inherit pkgs; src = ./.; };
          gfx = mkGfxTools pkgs;
          vm = mkVmTools pkgs;
        in
        {
          inherit (pkgs) buck2;
          cinch-clang = ladder.cinch-clang;
          cinch-lld = ladder.cinch-lld;
          cinch-bootstrap-tools = ladder.cinch-bootstrap-tools;
          cinch-gates-bench = ladder.cinch-gates-bench;
          cinch-tooling = ladder.cinch-tooling;
          cinch-stdlib-bench = ladder.cinch-stdlib-bench;
          cinch-malleable = ladder.cinch-malleable;
          cinch-unicode-tools = ladder.cinch-unicode-tools;
          cinch-base32-bench = ladder.cinch-base32-bench;
          cinch-llvm-daemon = ladder.cinch-llvm-daemon;
          cinch-llvm-daemon-native = ladder.cinch-llvm-daemon-native;
          cinch-seed = ladder.seed-compiler;
          cinch-provider = ladder.provider-compiler;
          cinch-pins = ladder.pins;
          cinch-ladder = ladder.ladder;
          cinch-gfx-gen = gfx.gfxGen;
          cinch-vm = vm.cinchVm;
          vm-test = vm.vmTest;
          default = ladder.ladder;
        });

      apps = each (pkgs:
        let
          gfx = mkGfxTools pkgs;
          vm = mkVmTools pkgs;
        in
        {
          cinch-gfx-gen = {
            type = "app";
            program = "${gfx.gfxGen}/bin/cinch-gfx-gen";
          };
          cinch-gen-vulkan = {
            type = "app";
            program = "${gfx.genVulkan}/bin/cinch-gen-vulkan";
          };
          cinch-gen-opengl = {
            type = "app";
            program = "${gfx.genOpengl}/bin/cinch-gen-opengl";
          };
          cinch-gen-gfx = {
            type = "app";
            program = "${gfx.genGfx}/bin/cinch-gen-gfx";
          };
          cinch-vm = {
            type = "app";
            program = "${vm.cinchVm}/bin/cinch-vm";
          };
          vm-test = {
            type = "app";
            program = "${vm.vmTest}/bin/vm-test";
          };
        });

      devShells = each (pkgs:
        let
          gfx = mkGfxTools pkgs;
          ladder = import ./tooling/nix { inherit pkgs; src = ./.; };
        in
        {
          default = pkgs.mkShell {
            packages = [
              pkgs.buck2
              pkgs.rustc
              pkgs.cargo
              pkgs.clang
              pkgs.llvm
              pkgs.llvmPackages.bintools
              pkgs.llvmPackages_20.lld
              ladder.cinch-llvm-daemon
              ladder.cinch-llvm-daemon-native
              pkgs.vulkan-headers
              pkgs.vulkan-loader
              pkgs.qemu
              pkgs.jq
              pkgs.xorriso
              pkgs.swtpm
              pkgs.socat
              pkgs.xz
              pkgs.zstd
              gfx.gfxGen
              gfx.genVulkan
              gfx.genOpengl
              gfx.genGfx
            ] ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
              pkgs.libGL
              pkgs.libGL.dev
              pkgs.SDL2
              pkgs.qemu-user
              pkgs.OVMF
            ] ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
              pkgs.lima
            ];
            CINCH_VK_XML = gfx.vkXml;
            CINCH_GL_HEADER = gfx.glHeader;
            CINCH_CLANG = "${pkgs.clang}/bin/clang";
            CINCH_LLVM_DAEMON_BIN = "${ladder.cinch-llvm-daemon}/bin/cinch-llvm-daemon";
            CINCH_LLVM_DAEMON_NATIVE_BIN = "${ladder.cinch-llvm-daemon-native}/bin/cinch-llvm-daemon-native";
            CINCH_QEMU_SHARE = "${pkgs.qemu}/share/qemu";
            shellHook = ''
              echo "cinch devShell: cinch-gfx-gen, qemu $(qemu-system-x86_64 --version | head -n1 | awk '{print $4}'), tooling/vm/cinch-vm.sh ready"
            '';
          };
        });
    };
}
