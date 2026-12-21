APP_NAME = rnoizy

build:
	cargo build --release
	mkdir -p bin
	cp target/release/$(APP_NAME) bin/$(APP_NAME)

test:
	cargo test

run:
	cargo run --release

clean:
	cargo clean
	rm -rf bin
