use macroquad::prelude::*;

mod ui;

#[macroquad::main("macroquad-link-opener")]
async fn main() {
    loop {
        clear_background(LIGHTGRAY);

        let button1 = ui::Button::new(
            screen_width() / 8.0,
            screen_height() / 4.0,
            "link 1",
            "http://solarized-dark.net",
        );
        button1.draw_and_listen();

        next_frame().await;
    }

}
