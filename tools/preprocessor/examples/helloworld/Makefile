.ONESHELL:
build:
	mkdir -p wit/deps
	mkdir -p wit/deps/wasi-cli
	wkg get --format wit wasi:cli@0.2.7 --output wit/deps/wasi-cli/world.wit
	mkdir -p wit/deps/wasi-clocks
	wkg get --format wit wasi:clocks@0.2.7 --output wit/deps/wasi-clocks/world.wit
	mkdir -p wit/deps/wasi-filesystem
	wkg get --format wit wasi:filesystem@0.2.7 --output wit/deps/wasi-filesystem/world.wit
	mkdir -p wit/deps/wasi-io
	wkg get --format wit wasi:io@0.2.7 --output wit/deps/wasi-io/world.wit
	mkdir -p wit/deps/wasi-random
	wkg get --format wit wasi:random@0.2.7 --output wit/deps/wasi-random/world.wit
	mkdir -p wit/deps/wasi-sockets
	wkg get --format wit wasi:sockets@0.2.7 --output wit/deps/wasi-sockets/world.wit
	echo 'package wacro:dummy@0.0.1;' > wit/wacro.wit
	cargo run --manifest-path ../../Cargo.toml -- ./main.wacro
