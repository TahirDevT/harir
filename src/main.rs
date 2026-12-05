mod app;
mod components;
mod tokens;
mod window;

use app::App;

fn main() {
    let mut app = App::default();
    app.run();
}
