{ pkgs ? import <nixpkgs> { } }:

let


  slintRuntimeLibs = with pkgs; [
    wayland
    libxkbcommon
    fontconfig
    libGL
    xorg.libX11
    xorg.libXcursor
  ];

  devTools = with pkgs; [
    pkg-config
    openssl
    slint-lsp
    gcc
    go
  ];

in
pkgs.mkShell {
  buildInputs = with pkgs; [
    rustc
    cargo
    gcc
    go
  ] ++ slintRuntimeLibs ++ devTools;

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath slintRuntimeLibs;

  shellHook = ''
    echo "Slint Rust debug ok"
    echo "Rust: $(rustc --version)"
    echo "Slint LSP: $(slint-lsp --version 2>/dev/null | head -n1)"
    echo "xsql: $(xsql --version 2>/dev/null | head -n1)"
  '';
}