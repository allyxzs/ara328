# ARA 328 — Makefile

.PHONY: all build test demo run serve clean fmt

all: build

build:
	cargo build --release

test:
	cargo test

demo:
	cargo run --release -- demo

run:
	cargo run --release

serve:
	cargo run --release -- serve --port 3280

fmt:
	cargo fmt

clean:
	cargo clean
