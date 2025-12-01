use macroquad::prelude::*;
use std::ffi::CString;
use std::os::raw::c_char;
use std::sync::{LazyLock, Mutex};

struct GlobalLink {
    uri: &'static str
}

static GLOBAL_LINK: Mutex<GlobalLink> = Mutex::new(GlobalLink{uri: ""});

fn update_global_link(uri: &'static str) {
    if let Ok(mut link) = GLOBAL_LINK.lock() {
        link.uri = uri;
    }
}

fn read_global_link() -> &'static str {
    let mut uri = "";
    if let Ok(link) = GLOBAL_LINK.lock() {
        uri = link.uri;
    }
    uri
}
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
    let s = CString::new(read_global_link()).unwrap();
    s.into_raw()
}

 // Gets the length of the string to determine read buffer size
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_link_len() -> usize {
    read_global_link().len()
}

pub struct Button {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    text: &'static str,
    link: &'static str,
}

impl Button {
    pub fn new(x: f32, y: f32, text: &'static str, link: &'static str) -> Button {
        Button {
            x: x,
            y: y,
            w: screen_width() / 4.0,
            h: screen_width() / 16.0,
            text: text,
            link: link
        }
    }
    pub fn draw_and_listen(&self) {
        let mut bg_color = WHITE;
        let mut fg_color = BLACK;

        let (mouse_x, mouse_y) = mouse_position();

        let area = Rect::new(self.x, self.y, self.w, self.h);
        let mouse_circle = Circle::new(mouse_x, mouse_y, 0.1);

        if mouse_circle.overlaps_rect(&area) {
            bg_color = BLUE;
            fg_color = WHITE;

            if is_mouse_button_pressed(MouseButton::Left) {
                update_global_link(self.link);
                unsafe {
                    open_link();
                }
            }
        }

        draw_rectangle(self.x, self.y, self.w, self.h, bg_color);
        draw_text(
            self.text,
            self.x,
            self.y + self.h * 0.8,
            self.h * 0.8,
            fg_color
        );

    }
}
