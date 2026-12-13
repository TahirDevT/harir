{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, crane, rust-overlay, ... }: let
    system = "x86_64-linux";
    pkgs = import nixpkgs {
      inherit system;
      overlays = [ (import rust-overlay) ];
    };

    rustToolchain = pkgs.rust-bin.selectLatestNightlyWith (toolchain:
      toolchain.default.override {
        extensions = [
          "rustc-codegen-cranelift-preview"
          "rust-src"
          "rust-analyzer"
        ];
      }
    );

    craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

    commonArgs = {
      src = craneLib.cleanCargoSource (craneLib.path ./.);
      strictDeps = true;

      buildInputs = with pkgs; [
        udev
        alsa-lib
        vulkan-loader
        libGL
        wayland
        wayland-protocols
        libxkbcommon
        libx11
        libxcursor
        libxrandr
        libxi
      ];

      nativeBuildInputs = with pkgs; [
        pkg-config
        makeWrapper
      ];
    };

    cargoArtifacts = craneLib.buildDepsOnly commonArgs;

    harir = craneLib.buildPackage (commonArgs // {
      inherit cargoArtifacts;

      postFixup = ''
        if [ -x "$out/bin/harir" ]; then
          wrapProgram "$out/bin/harir" \
            --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath commonArgs.buildInputs}" \
            --set WINIT_UNIX_BACKEND "wayland"
        fi
      '';
    });
  in {
    packages.${system}.default = harir;

    checks.${system} = {
      inherit harir;
      harir-clippy = craneLib.cargoClippy (commonArgs // {
        inherit cargoArtifacts;
        cargoClippyExtraArgs = "--all-targets -- -D warnings";
      });
    };

    devShells.${system}.default = craneLib.devShell {
      inputsFrom = [ harir ];

      packages = with pkgs; [
        rustfmt
        clippy
        clang
        mold
        gh
      ];

      RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
      LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath commonArgs.buildInputs}:/run/opengl-driver/lib";
      WINIT_UNIX_BACKEND = "wayland";
      CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER = "clang";
      RUSTFLAGS = "-C link-arg=-fuse-ld=mold -Z share-generics=y";
      RUST_BACKTRACE = "1";

      shellHook = ''
        echo "dev environment ready"
        if [[ $- == *i* ]]; then
          exec fish
        fi
      '';
    };
  };
}
