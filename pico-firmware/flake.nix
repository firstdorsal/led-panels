{
  description = "Pico LED Panel Firmware";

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

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          targets = [ "thumbv6m-none-eabi" ];
        };
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = [
            rustToolchain
            pkgs.elf2uf2-rs
            pkgs.flip-link
            pkgs.probe-rs-tools
            pkgs.picotool
          ];

          shellHook = ''
            echo "Pico firmware dev environment"
            echo ""
            echo "Build:  cargo build --release"
            echo "Flash:  Hold BOOTSEL, plug in Pico, then:"
            echo "        elf2uf2-rs -d target/thumbv6m-none-eabi/release/pico-firmware"
            echo ""
          '';
        };
      }
    );
}
