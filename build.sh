cd src
./build_fs.sh
cd ..
cargo +nightly build --target aarch64-unknown-none.json
aarch64-elf-objcopy target/aarch64-unknown-none/debug/jOS -O binary kernel8.img