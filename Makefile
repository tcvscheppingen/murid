.PHONY: all build install uninstall clean

BINARY := murid
PREFIX ?= $(HOME)/.local
BINDIR := $(PREFIX)/bin
TARGET := target/release/$(BINARY)

all: build

build:
	@echo "Building $(BINARY) in release mode..."
	@cargo build --release
	@echo "Build complete: $(TARGET)"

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

