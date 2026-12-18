![Jamz splash](assets/splash.png)

[![Crate Badge]][Crate]

A MPRIS Controller and display

## Features
- Kitty image protocol support
- Volume, progress, and song controls
- Lyric display for songs with lyrics
- Highly configurable layout
- Configurable keybinds

## Usage
While you have an MPRIS-enabled player running, (eg. Spotify or Cider), run `jamz` in your terminal. 
Jamz has a builtin default config, but you can make your own configuration in `~/.config/Jamz/config.yml`

See [this file](example_configs/default.yml) for the default config. That folder also contains
two more example configurations. There is also a full [configuration guide](CONFIGURING.md).

Ideally, you should have a Nerd Font installed to get the glyphs, but if you don't, the symbols are
configurable, so you can replace the nerd fonts symbols with ones you can render in your config file

## Feature Notes
- The Queue item will not work on an app that doesn't expose TrackList through MPRIS
- Custom text currently isn't colorable, though that may change

[Crate]: https://crates.io/crates/jamz
[Crate Badge]: https://img.shields.io/crates/v/Jamz?logo=rust&style=flat-square&color=E05D44
