ELF := target/release/t68i-os
BIN := target/release/t68i-os.bin
MAX_FLASH := 1048576

.PHONY: test build size clean

test:
	cargo test --lib --workspace

build:
	cargo build --release -p t68i-os

size: build
	objcopy -O binary $(ELF) $(BIN)
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	test "$$SZ" -le "$(MAX_FLASH)"

clean:
	cargo clean
