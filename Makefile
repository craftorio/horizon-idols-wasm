# Checks of this mod, and its WebAssembly build (`make wasm`).
# The Rust of Horizon's launcher and of the mod tool.
export RUSTUP_TOOLCHAIN ?= 1.99.1
export PATH := $(HOME)/.cargo/bin:$(PATH)

.PHONY: hooks check declare preview wasm

hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	scripts/license-copies.sh
	python3 -I tools/idols.py --check .
	python3 -I -m unittest discover -s tools/tests -t tools/tests
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

# Writes the block declarations, the models and the textures from art-source/ (tools/idols.py).
declare:
	python3 -I tools/idols.py .

# A preview PNG of the textures and the model faces, into the given folder (OUT).
preview:
	python3 -I tools/preview.py $(OUT)

# The WebAssembly package: OUT/craftorio_idols.hmod, built against ../horizon with CUI's core from ../horizon-ui
# (scripts/wasm-build.sh, a copy of craftorio-launcher's scripts/horizon-wasm-mod.sh, copies both into
# ../horizon/target/craftorio-mods/; this checkout stays as it is). scripts/ci-sources.sh fetches both at their pins
# (upstream Horizon at HORIZON_UPSTREAM_COMMIT, HORIZON_UI_COMMIT); a tag v<version> publishes the package
# (.github/workflows/release.yml). Our own server builds the mod from our fork (HORIZON_COMMIT) instead.
wasm:
	@test -n "$(OUT)" || { echo "usage: make wasm OUT=<folder>"; exit 2; }
	scripts/wasm-build.sh ../horizon . $(OUT)
