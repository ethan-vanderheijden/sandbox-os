BUILD_DIR = build

RISCV_OBJDUMP = riscv64-unknown-elf-objdump
RISCV_OBJCOPY = riscv64-unknown-elf-objcopy

OS_BINARY_NAME=bootloader

debug:
	cargo build --target=riscv64gc-unknown-none-elf
	$(MAKE) finalize-debug

release:
	cargo build --target=riscv64gc-unknown-none-elf --release
	$(MAKE) finalize-release

eq = $(and $(findstring $(1),$(2)),$(findstring $(2),$(1)))

define FINALIZE
	$(foreach file,
		$(notdir
			$(filter-out $(patsubst %/.,%, $(wildcard target/riscv64gc-unknown-none-elf/$*/*/.)),
				$(filter-out $(wildcard target/riscv64gc-unknown-none-elf/$*/*.*),
					$(wildcard target/riscv64gc-unknown-none-elf/$*/*)))),
		cp target/riscv64gc-unknown-none-elf/$*/$(file) $(BUILD_DIR)/$(file);
		$(RISCV_OBJDUMP) -D $(BUILD_DIR)/$(file) > $(BUILD_DIR)/$(file).lst;
		$(if $(call eq,$(file),$(OS_BINARY_NAME)),
			$(RISCV_OBJCOPY) $(BUILD_DIR)/$(file) -O binary $(BUILD_DIR)/$(file).bin))
endef

finalize-%:
	mkdir -p $(BUILD_DIR)
	$(FINALIZE)

clean:
	cargo clean
	rm -rf $(BUILD_DIR)

.PHONY: debug release finalize clean
