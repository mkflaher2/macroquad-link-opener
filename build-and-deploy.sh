#!/bin/bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/macroquad-link-opener.wasm  js/macroquad-link-opener.wasm
cd js
cargo install basic-http-server
basic-http-server .

