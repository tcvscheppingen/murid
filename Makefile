.PHONY: all build windows install uninstall clean

BINARY := murid
PREFIX ?= $(HOME)/.local
BINDIR := $(PREFIX)/bin
TARGET := target/release/$(BINARY)

WINDOWS_TRIPLE := x86_64-pc-windows-gnu
WINDOWS_TARGET := target/$(WINDOWS_TRIPLE)/release/$(BINARY).exe

all: build

build:
	@echo "Building $(BINARY) in release mode..."
	@cargo build --release
	@echo "Build complete: $(TARGET)"

# Cross-compile for Windows. Needs the mingw-w64 linker (x86_64-w64-mingw32-gcc).
# When rustup is available, its toolchain is used explicitly so that another
# Rust install earlier on PATH (e.g. Homebrew's) can't shadow it.
windows:
	@echo "Building $(BINARY) for Windows ($(WINDOWS_TRIPLE))..."
	@if command -v rustup >/dev/null 2>&1; then \
		rustup target add $(WINDOWS_TRIPLE) >/dev/null 2>&1 && \
		TC="$$(rustup run stable rustc --print sysroot)" && \
		RUSTC="$$TC/bin/rustc" "$$TC/bin/cargo" build --release --target $(WINDOWS_TRIPLE); \
	else \
		cargo build --release --target $(WINDOWS_TRIPLE); \
	fi
	@echo "Build complete: $(WINDOWS_TARGET)"

install: build
	@echo "Installing $(BINARY) to $(BINDIR)..."
	@install -Dm755 "$(TARGET)" "$(BINDIR)/$(BINARY)"
	@echo "Installation complete. Run '$(BINARY)' to launch it."

uninstall:
	@echo "Removing $(BINARY) from $(BINDIR)..."
	@rm -f "$(BINDIR)/$(BINARY)"
	@echo "Uninstall complete."

clean:
	@echo "Cleaning build artifacts..."
	@cargo clean
	@echo "Clean complete."

