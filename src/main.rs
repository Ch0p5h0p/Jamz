mod tui;
mod lyric_helper;
mod cover_helper;
mod songdata;
mod config;

use std::io;

fn main() -> io::Result<()> {
    let conf = config::Config::load_config(None);

    ratatui::run(|terminal| tui::App::new(&conf).run(terminal, &conf))
}
