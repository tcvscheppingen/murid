# Development shell for murid: `nix-shell`
#
# Provides rustup (stable toolchain), make, and the MinGW-w64 cross toolchain
# so both `make` (native) and `make windows` work.
{ pkgs ? import <nixpkgs> { } }:

let
  mingw = pkgs.pkgsCross.mingwW64;
in
pkgs.mkShell {
  packages = [
    pkgs.rustup
    pkgs.gnumake
    mingw.stdenv.cc # x86_64-w64-mingw32-gcc, the linker for the Windows target
  ];

  RUSTUP_TOOLCHAIN = "stable";

  # Windows target only: use the MinGW linker and find winpthreads,
  # which Rust's standard library links against.
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc}/bin/x86_64-w64-mingw32-gcc";
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";

  shellHook = ''
    rustup toolchain install stable --profile minimal --component clippy,rustfmt >/dev/null 2>&1
    rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1
  '';
}
