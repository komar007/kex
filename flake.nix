{
  description = "kex";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "aarch64-linux"
        "x86_64-linux"
      ];

      perSystem =
        { pkgs, lib, ... }:
        let
          kex = pkgs.writeShellApplication {
            name = "kex";
            runtimeInputs = with pkgs; [
              bash
              coreutils
              gnused
              openssh
              socat
              xdg-utils
            ];
            text = builtins.readFile ./kex;
          };
        in
        rec {
          packages.kex = kex;
          apps.kex = {
            type = "app";
            program = lib.getExe kex;
          };
          apps.default = apps.kex;
        };
    };
}
