# Link Opener for Macroquad WebAssembly Games and Applications

## Motivation

Because I am building [my personal website](http://solarized-dark.net) using Macroquad, I want to be able to have clickable links within the canvas. The Macroquad API and JavaScript bundle alone are not sufficient, so I put together this plugin to help.

## Demo

To demonstrate the plugin, I've included a sample application. You can deploy it yourself with the following:

```
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/debug/miniquad-js-interop-demo.wasm js/demo.wasm
cd js
cargo install basic-http-server # optional, any http server will works
basic-http-server . # or any other http server to server static files with wasm MIME
```

