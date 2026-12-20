mod app;
mod input;
mod renderer;

use macroquad::prelude::Conf;

use haunted_house::config::{VIEWPORT_HEIGHT, VIEWPORT_WIDTH, WINDOW_TITLE};

fn window_configuration() -> Conf {
    Conf {
        window_title: WINDOW_TITLE.to_string(),
        window_width: VIEWPORT_WIDTH as i32,
        window_height: VIEWPORT_HEIGHT as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_configuration)]
async fn main() {
    let mut application = app::Application::new();
    application.run().await;
}
