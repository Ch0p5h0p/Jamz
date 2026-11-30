mod tui;
mod lyric_helper;
mod cover_helper;

use std::io;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| tui::App::new().run(terminal))
}
