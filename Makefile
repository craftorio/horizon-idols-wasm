# Checks of this mod. The native build of the client is craftorio-launcher's scripts/horizon-native-client.sh;
# the server engine's build is craftorio/horizon-server's.
# The Rust of Horizon's launcher, the one that builds the native mod.
export RUSTUP_TOOLCHAIN ?= 1.99.1
export PATH := $(HOME)/.cargo/bin:$(PATH)

.PHONY: hooks check declare preview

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
