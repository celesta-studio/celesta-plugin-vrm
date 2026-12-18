//! The program Celesta starts: it serves the plugin over standard input and
//! output (see `celesta_plugin::protocol`) until Celesta closes its standard
//! input.

use plugin::{ObjProvider, PLUGIN};

fn main() {
    if let Err(error) = celesta_plugin::serve(
        &mut ObjProvider::default(),
        PLUGIN,
        env!("CARGO_PKG_VERSION"),
    ) {
        eprintln!("{}: {error}", env!("CARGO_PKG_NAME"));
        std::process::exit(1);
    }
}
