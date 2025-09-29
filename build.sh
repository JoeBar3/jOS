cargo +nightly build --target aarch64-none-eabihf.json -Z build-std=core
aarch64-elf-objcopy target/aarch64-none-eabihf/debug/jOS -O binary kernel8.img