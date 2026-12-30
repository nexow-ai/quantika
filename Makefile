# The gate CI runs, target for target: a green `make check` is a green pull request, except for
# `msrv` and `audit`, which need a second toolchain and the advisory database.

# The oldest Rust Quantika builds with, as Cargo.toml declares it.
MSRV := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)

.DEFAULT_GOAL := check

# What's checked: all of it, or less where not all of it builds yet.
WORKSPACE ?= --workspace

# A Mac's own temporary folder is a link, and too long for the path of a socket in it.
ifeq ($(shell uname),Darwin)
export TMPDIR := /private/tmp
endif

.PHONY: check
check: fmt-check lint doc test

.PHONY: fmt
fmt:
	cargo fmt --all

.PHONY: fmt-check
fmt-check:
	cargo fmt --all --check

.PHONY: lint
lint:
	cargo clippy $(WORKSPACE) --all-targets --locked -- -D warnings

.PHONY: doc
doc:
	RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked

.PHONY: test
test: test-unit test-e2e

# Beside the code: each crate's #[cfg(test)] modules.
.PHONY: test-unit
test-unit:
	cargo test $(WORKSPACE) --locked --no-fail-fast --lib --bins

# Each crate's tests/: the real binaries against a QUANTIKA_HOME of their own. No network.
.PHONY: test-e2e
test-e2e:
	cargo test $(WORKSPACE) --locked --no-fail-fast --test '*'

.PHONY: msrv
msrv:
	cargo +$(MSRV) check --workspace --all-targets --locked

# cargo install cargo-audit
.PHONY: audit
audit:
	cargo audit

# cargo install cargo-llvm-cov
.PHONY: coverage
coverage:
	cargo llvm-cov --workspace --locked --summary-only

.PHONY: build
build:
	cargo build --release --locked

# Where cargo install puts binaries, and where the desktop looks for menu entries and icons.
CARGO_BIN := $(or $(CARGO_INSTALL_ROOT),$(CARGO_HOME),$(HOME)/.cargo)/bin
DATA_HOME := $(or $(XDG_DATA_HOME),$(HOME)/.local/share)

# quantika-cli and the quantika window, into ~/.cargo/bin, and the window's menu entry and icon.
# The entry names the binary by its full path: a menu launch may not have ~/.cargo/bin on PATH.
.PHONY: install
install:
	cargo install --locked --path crates/cli
	cargo install --locked --path desktop
	install -Dm644 assets/brand/icon.svg $(DATA_HOME)/icons/hicolor/scalable/apps/quantika.svg
	mkdir -p $(DATA_HOME)/applications
	sed 's|@BIN@|$(CARGO_BIN)|' desktop/quantika.desktop > $(DATA_HOME)/applications/quantika.desktop

# Checks commit messages and refuses pushes straight to main. See CONTRIBUTING.md.
.PHONY: hooks
hooks:
	git config core.hooksPath .githooks
