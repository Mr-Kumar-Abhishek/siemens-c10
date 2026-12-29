ELF := target/release/c10-os
BIN := target/release/c10-os.bin
MAX_FLASH := 524288

.PHONY: all elf bin size test demo clean

all: size

elf:
	cargo build --release -p c10-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 512 KB Siemens C10 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --workspace

demo:
	cargo run -p c10-sim -- --demo

clean:
	cargo clean
