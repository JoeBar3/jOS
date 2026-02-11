cargo +nightly build --target aarch64-unknown-none.json -Z build-std=core
aarch64-elf-objcopy target/aarch64-unknown-none/debug/jOS -O binary kernel8.img