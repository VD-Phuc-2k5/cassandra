{
  description = "Node.js, pnpm and Rust development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          # JavaScript / TypeScript
          nodejs_24
          pnpm

          # Rust toolchain
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer

          # Native build dependencies
          gcc
          pkg-config

          # Development utilities
          lsof
        ];

        shellHook = ''
          echo "Node.js: $(node --version)"
          echo "pnpm: $(pnpm --version)"
          echo "Rust: $(rustc --version)"
          echo "Cargo: $(cargo --version)"
          echo "Clippy: $(cargo clippy --version)"
        '';
      };
    };
}
