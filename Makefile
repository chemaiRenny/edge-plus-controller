.PHONY: build-esp flash-esp build-stm32 flash-stm32 build-sim check-sim run-sim

ESP_EXPORT := $(HOME)/export-esp.sh

# ESP32-S3
# The workspace rust-toolchain.toml uses channel = "esp", so no override needed.
# The linker is hardcoded in .cargo/config.toml; export-esp.sh is only needed
# for flashing (espflash needs the Espressif tools in PATH).
build-esp:
	cargo build-esp

flash-esp:
	bash -c 'source $(ESP_EXPORT) && cargo flash-esp'

# STM32F105RB
build-stm32:
	cargo build-stm32f105rb

flash-stm32:
	cargo flash-stm32f105rb

# Linux simulation
build-sim:
	cargo build-sim

check-sim:
	cargo check-sim

run-sim:
	cargo run-sim
