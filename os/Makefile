# Building
TARGET := riscv64gc-unknown-none-elf
MODE := release
KERNEL_ELF := target/$(TARGET)/$(MODE)/os
KERNEL_BIN := $(KERNEL_ELF).bin

# BOARD
SBI ?= opensbi
BOOTLOADER := ../bootloader/$(SBI).bin

# KERNEL ENTRY
KERNEL_ENTRY_PA := 0x80200000

# Binutils
OBJDUMP := rust-objdump --arch-name=riscv64
OBJCOPY := rust-objcopy --binary-architecture=riscv64

build: $(KERNEL_BIN)

$(KERNEL_BIN): kernel
	@$(OBJCOPY) $(KERNEL_ELF) --strip-all -O binary $@

kernel: user
	@cargo build --release

user:
	@cd ../user && make build

clean:
	@cargo clean
	@cd ../user && cargo clean

disasm: kernel
	@$(OBJDUMP) -x $(KERNEL_ELF) | less

run: build
	@qemu-system-riscv64 \
	    -machine virt \
	    -nographic \
	    -bios $(BOOTLOADER) \
	    -device loader,file=$(KERNEL_BIN),addr=$(KERNEL_ENTRY_PA)

.PHONY: build kernel user clean disasm run
