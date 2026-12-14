{
  description = "kex";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs =
    inputs@{ flake-parts, ... }:
    let
      mkKex =
        pkgs:
        pkgs.writeShellApplication {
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
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "aarch64-linux"
        "x86_64-linux"
      ];

      flake.overlays.default = final: prev: {
        kex = mkKex final;
      };

      perSystem =
        { pkgs, lib, ... }:
        let
          kex = mkKex pkgs;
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
