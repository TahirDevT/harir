mod app;
mod components;
mod tokens;
mod window;

use app::App;
use components::{Button, Scaffold};
use tokens::ButtonSize;
use vello::peniko;

use crate::tokens::ButtonShape;

fn main() {
    let button = Button::new("hello".to_string(), ButtonSize::Large, ButtonShape::Square);
    let scaffold = Scaffold::new(vec![Box::new(button)]);

    let mut app = App::new()
        .with_root(scaffold)
        .with_size(800.0, 600.0)
        .with_background(peniko::Color::from_rgb8(255, 0, 0));

    app.run().unwrap();
}
