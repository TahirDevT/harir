mod app;
mod components;
mod tokens;
mod window;

use app::App;
use components::Button;
use tokens::ButtonSize;
use vello::peniko;

fn main() {
    let button = Button::new("hello".to_string(), ButtonSize::Medium);

    let mut app = App::new()
        .with_root(button)
        .with_size(800.0, 600.0)
        .with_background(peniko::Color::from_rgb8(255, 0, 0));

    app.run();
}
