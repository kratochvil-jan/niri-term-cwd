{
  description = "niri-term-cwd";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          config = {
            allowUnfree = false;
          };
        };

      in
      rec
      {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            gcc
          ];
        };

        overlay = final: prev: {
          niri-term-cwd = packages.default;
        };


        packages.default = pkgs.rustPlatform.buildRustPackage
          rec {
            pname = "niri-term-cwd";
            version = "0.1.3";

            src = ./.;

            cargoHash = "sha256-sgUhRvrtftacZW4pGyX6KFAFVf6XNC/IPdzHKEc0KtM=";

            meta = {
              description = "Script to get CWD of the currently focused window, in Niri, optionally filtered by `app_name` provided as argument.";
              homepage = "https://github.com/kratochvil-jan/niri-term-cwd";
              mainProgram = "niri-term-cwd";
            };
          };
      });
}

