ELF := target/release/c10-os
BIN := target/release/c10-os.bin
MAX_FLASH := 524288

.PHONY: test build size clean

test:
	cargo test --lib --workspace

build:
	cargo build --release -p c10-os

size: build
	objcopy -O binary $(ELF) $(BIN)
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	test "$$SZ" -le "$(MAX_FLASH)"

clean:
	cargo clean
