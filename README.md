# Link Opener for Macroquad WebAssembly Games and Applications

## Motivation

Because I am building [my personal website](http://solarized-dark.net) using Macroquad, I want to be able to have clickable links within the canvas. The Macroquad API and JavaScript bundle alone are not sufficient, so I put together this plugin to help.

## Demo

To demonstrate the plugin, I've included a sample application. You can deploy it yourself with the following:

```
./build-and-deploy.sh
```

Access the demo by going to `http://localhost:4000` in your browser.

## Notes

Because Rust functions compiled to wasm can only return FFI types, we need to do some extra work to load a string. The `plugin.js` script will work with any Macroquad application with the following functions defined:

```
//Need these imports:
use std::ffi:CString;
use std::os::raw::c_char;

// Makes an external reference to open_link_js() as defined in our plugin.js script.
unsafe extern "C" {
fn open_link_js();
}

// Calls open_link_js() from within Rust
#[unsafe(no_mangle)]
pub unsafe extern "C" fn open_link() {
    open_link_js();
}

// This function gets called from plugin.js to get the link as a pointer
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_link() -> *mut c_char {
    ...
}

// Gets the length of the string to determine read buffer size
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_link_len() -> usize {
    ...
}
```
