.PHONY: all run build clean test dev

all: build

build:
	cargo build

run:
	clear && cargo run --release --bin main
bench:
	clear && cargo run --release --bin bench -- --num-games 100 --timeout 180

test:
	cargo test

clean:
	cargo clean

