mod tui;
mod lyric_helper;
mod cover_helper;
mod songdata;
mod config;
mod cli;

use std::{io, path::PathBuf};
use clap::Parser;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};

fn expand_tilde(path: PathBuf) -> PathBuf {
    if path == PathBuf::from("~") {
        return std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or(path);
    }

    if let Ok(stripped) = path.strip_prefix("~") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(stripped);
        }
    }

    path
}

fn main() -> io::Result<()> {
    let cli = cli::Cli::parse();
    let config_path = expand_tilde(PathBuf::from("~/.config/Jamz/config.kdl"));

    let conf = match cli.config {
        Some(p) => {
            let p = expand_tilde(PathBuf::from(p));
            if p.exists() {
                config::Config::load_config(Some(p))
            } else if config_path.exists() {
                config::Config::load_config(Some(config_path))
            } else {
                config::Config::load_config(None)
            }
        }
        None => {
            if config_path.exists() {
                config::Config::load_config(Some(config_path))
            } else {
                config::Config::load_config(None)
            }
        }
    };

    let mut client = DiscordIpcClient::new("1580311180264607887");

    if conf.discord_presence || cli.discord_presence {
        let _ = client.connect();
    }

    ratatui::run(|terminal| tui::App::new(&conf, &mut client).run(terminal))?;

    let _ = client.close();

    Ok(())
}
