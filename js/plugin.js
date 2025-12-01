/*
links = [
    "https://soundcloud.com/solarized-dark",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
]
*/

register_plugin = function (importObject) {
    importObject.env.open_link_js = open_link_js;
}

function open_link_js() {

    const offset = wasm_exports.get_link();
    const stringBuffer = new Uint8Array(wasm_memory.buffer, offset, wasm_exports.get_link_len());
    let link = ''
    for (let i=0; i<stringBuffer.length; i++) {
        link += String.fromCharCode(stringBuffer[i]);
    }
    console.log(link);
    if (link != "") {
        window.open(link);
    }
}


miniquad_add_plugin({register_plugin})
