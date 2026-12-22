{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  nativeBuildnputs = with pkgs; [
    pkg-config
    gcc
    cargo
    rustc
  ];
  buildnputs = with pkgs; [
    fontconfig
  ];
  shellHook = ''
      export RUST_FONTCONFIG_DLOPEN=1
    '';
}
