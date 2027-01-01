@echo off
cargo fmt --all -- --check || exit /b 1
cargo clippy --all-targets -- -D warnings || exit /b 1
cargo test || exit /b 1

