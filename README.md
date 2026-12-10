![Jamz splash](assets/splash.png)

[![Crate Badge]][Crate]

A MPRIS Controller and display

## Features
- Vim-style keybinds (? to view keybinds)
- Kitty image protocol support
- Volume, progress, and song controls
- Highly configurable layout

## Usage
While you have a player running, (eg. Spotify, YouTube Music, Cider), run `jamz` in your terminal. 
Jamz has a builtin default config, but configuration changes may be made in `~/.config/Jamz/config.yml`

See [this file](example_configs/default.yml) for the default config. That folder also contains
two more example configurations. There is also a full [configuration guide](CONFIGURING.md).

Ideally, you should have a Nerd Font installed to get the glyphs, but if you don't, the symbols are
configurable, so you can replace the nerd fonts symbols with ones you can render in your config file

## Feature Notes
- The Queue item will not work on an app that doesn't expose TrackList through MPRIS
- Custom text currently isn't colorable, though that may change

[Crate]: https://crates.io/crates/jamz
[Crate Badge]: https://img.shields.io/crates/v/Jamz?logo=rust&style=flat-square&color=E05D44
