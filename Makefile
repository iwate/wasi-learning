legacy:
	wasmtime run 00_legacy/main.wat

minimum:
	wasmtime run 01_minimum/main.wat

helloworld:
	wasmtime run 02_helloworld/main.wat

args:
	wasmtime run 03_args/main.wat

cat:
	wasmtime run --dir=. 04_file/cat.wat ./04_file/cat.wat

build:
	cargo build --manifest-path tools/preprocessor/Cargo.toml

example: build
	$(MAKE) -C tools/preprocessor/examples/helloworld build