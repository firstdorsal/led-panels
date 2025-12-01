{
  description = "LED Panel Controller";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        # Toolchain for Pico firmware (embedded ARM)
        picoToolchain = pkgs.rust-bin.stable.latest.default.override {
          targets = [ "thumbv6m-none-eabi" ];
        };

        # Toolchain for PC client
        clientToolchain = pkgs.rust-bin.stable.latest.default;
      in
      {
        devShells = {
          # For firmware development
          firmware = pkgs.mkShell {
            buildInputs = [
              picoToolchain
              pkgs.elf2uf2-rs
              pkgs.flip-link
              pkgs.probe-rs-tools
              pkgs.picotool
            ];

            shellHook = ''
              echo "=== Pico Firmware Dev Shell ==="
              echo ""
              echo "Build:  cargo build --release"
              echo "Flash:  elf2uf2-rs -d target/thumbv6m-none-eabi/release/pico-firmware"
              echo "        (Hold BOOTSEL while plugging in, or use picotool reboot -f -u)"
              echo ""
            '';
          };

          # For client library development
          client = pkgs.mkShell {
            buildInputs = [
              clientToolchain
              pkgs.pkg-config
              pkgs.libudev-zero
            ];

            shellHook = ''
              echo "=== Panel Client Dev Shell ==="
              echo ""
              echo "Build:  cargo build"
              echo "Test:   cargo run --example demo"
              echo ""
            '';
          };

          # Default: combined shell for both
          default = pkgs.mkShell {
            buildInputs = [
              picoToolchain
              pkgs.elf2uf2-rs
              pkgs.flip-link
              pkgs.probe-rs-tools
              pkgs.picotool
              pkgs.pkg-config
              pkgs.libudev-zero
            ];

            shellHook = ''
              echo "=== LED Panel Dev Shell ==="
              echo ""
              echo "Firmware (in pico-firmware/):"
              echo "  cargo build --release"
              echo "  elf2uf2-rs -d target/thumbv6m-none-eabi/release/pico-firmware"
              echo ""
              echo "Client (in panels-client/ or root):"
              echo "  cargo build"
              echo "  cargo run --example demo"
              echo ""
            '';
          };
        };
      }
    );
}
