# Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
.PHONY: build verify test-formal
build:
	RUSTFLAGS="--remap-path-prefix=$$(rustc --print sysroot)=rust --remap-path-prefix=$(CURDIR)=." cargo build --locked --release --target wasm32-unknown-unknown
	cp target/wasm32-unknown-unknown/release/bboxy450_twin_tides.wasm tides.wasm
test-formal:
	python3 verification/check.py
verify: build
	cargo test --locked --lib
	node check.mjs
	node smoke.mjs
	$(MAKE) test-formal
