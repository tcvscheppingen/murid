# Murid System Monitor

`murid` is a system monitor written in Rust with ratatui.  
The name Murid comes from the Muridae rodent family of rats and mice and is a reference to ratatui.

<img width="1917" height="1079" alt="image" src="https://github.com/user-attachments/assets/86798818-1395-4418-b229-553025bc3eb4" />

## Binaries

Binaries can be downloaded from the [releases](https://github.com/tcvscheppingen/murid/releases/).

**Linux**
1. Download the linux binary
2. Make it executable with `chmod +x murid`
3. Run with `./murid`
4. Put Murid in your `PATH` to make it accessible from the terminal.

**Windows**
1. Download `murid.exe`.
2. Run it.

_Windows Smart Control gives a warning about the program, this can be safely ignored_

## Building

```sh
make            # release build for the current platform
make install    # install to ~/.local/bin (override with PREFIX=...)
make windows    # cross-compile a Windows .exe
```

## Cross-compiling for Windows

`make windows` builds for the `x86_64-pc-windows-gnu` target and writes
`target/x86_64-pc-windows-gnu/release/murid.exe`. It needs two things:

1. The Rust standard library for the Windows target. If you use rustup,
   `make windows` installs it for you (`rustup target add x86_64-pc-windows-gnu`).
2. The MinGW-w64 linker, `x86_64-w64-mingw32-gcc`, installed as shown below.

### macOS

```sh
brew install mingw-w64
make windows
```

If you also have Rust installed through Homebrew (`brew install rust`), its
`cargo`/`rustc` can come before rustup's on your `PATH`. Homebrew's Rust can't see
targets that rustup installs, so the build fails with
`can't find crate for 'core'`. `make windows` gets around this by calling rustup's
toolchain directly. To run plain `cargo build --target x86_64-pc-windows-gnu`,
either `brew uninstall rust` or put `~/.cargo/bin` first in your `PATH`.

### Linux

Install rustup from <https://rustup.rs> and MinGW-w64 from your distribution:

```sh
# Debian / Ubuntu
sudo apt install mingw-w64
# Fedora
sudo dnf install mingw64-gcc
# Arch
sudo pacman -S mingw-w64-gcc

make windows
```

### NixOS

The repository includes a `shell.nix` with rustup, make, and the MinGW-w64
cross toolchain from nixpkgs. The first time you enter the shell, it installs the
stable Rust toolchain and the Windows target:

```sh
nix-shell
make windows
```
