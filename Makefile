ELF := target/release/razr-os
BIN := target/release/razr-os.bin
MAX_FLASH := 5767168

.PHONY: all elf bin size test clean

all: size

elf:
	cargo build --release -p razr-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 5.5 MB RAZR V3 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --lib --workspace

clean:
	cargo clean
