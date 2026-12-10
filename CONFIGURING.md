# Jamz Configuration Reference

This document describes the configuration fields and layout components exposed by the current `Config` and TUI implementation.

- [Configuration overview](#configuration-overview)
- [Top-level settings](#top-level-settings)
- [Keybindings](#keybindings)
- [Symbols](#symbols)
- [Appearance](#appearance)
- [Layout](#layout)
  - [Margins](#margins)
  - [Layout nodes](#layout-nodes)
  - [Constraints](#constraints)
  - [Alignment](#alignment)
  - [Components](#components)
- [Defaults and implementation notes](#defaults-and-implementation-notes)
- [References](#references)

---

## Configuration overview

Jamz reads a KDL configuration and deserializes it into a `Config` value. The configuration is divided into:

| Section | Purpose |
|---|---|
| Top-level settings | Fallback metadata when track information is missing |
| `keybinds` | Keyboard controls |
| `*_symbols` | Text glyphs for playback, repeat, and shuffle states |
| `appearance` | Colors for supported UI elements |
| `layout` | Margins and the tree describing where UI components are rendered |

Most configuration structs use Serde defaults. Omitting a field generally leaves that field at its built-in default rather than requiring it to be specified.

## Top-level settings

These fields appear at the root of the KDL document.

| Field | Type | Built-in default | Description |
|---|---|---|---|
| `title_default` | String | `"No title"` | Fallback track title used when metadata does not provide one. |
| `artist_default` | String | `"No artist"` | Fallback artist name used when artist metadata is unavailable. |
| `album_default` | String | `"No album"` | Fallback album name. |
| `art_url_default` | String | `""` | Fallback artwork URL. The supplied TUI source does not show where this value is consumed, so its exact fallback behavior is not documented here. |
| `discord_presence` | Bool | `false` | Whether or not to display the discord presence for Jamz |

Example:

```kdl
title_default "Nothing playing"
artist_default "Unknown Artist"
album_default "Unknown Album"
art_url_default ""
discord_presence false
```

## Keybindings

The `keybinds` block maps individual characters to actions. Each value is a single Rust `char`, represented as a quoted one-character KDL string.

| Field | Default | Action |
|---|---|---|
| `next_track` | `j` | Skip to the next track. |
| `prev_track` | `k` | Return to the previous track. |
| `forward` | `l` | Seek forward 15 seconds. |
| `rewind` | `h` | Seek backward 15 seconds. |
| `toggle_shuffle` | `y` | Toggle shuffle on or off. |
| `cycle_loop` | `o` | Cycle repeat mode: off → playlist → track → off. |
| `clear_song_cache` | `Z` | Clear the cache for the current song. |
| `volume_up` | `u` | Increase player volume by 0.1. |
| `volume_down` | `i` | Decrease player volume by 0.1. |
| `toggle_pause` | `p` | Toggle playback between playing and paused. |
| `quit` | `Q` | Exit Jamz. |
| `help` | `?` | Toggle the help panel. |

Pressing `Esc` closes the help panel when it is open. `Esc` is currently fixed in the TUI implementation rather than configurable.

Example:

```kdl
keybinds {
    next_track "j"
    prev_track "k"
    forward "l"
    rewind "h"
    toggle_shuffle "y"
    cycle_loop "o"
    clear_song_cache "Z"
    volume_up "u"
    volume_down "i"
    toggle_pause "p"
    quit "Q"
    help "?"
}
```

## Symbols

The symbol blocks customize the glyphs displayed by status components. These are strings, so they can contain Unicode symbols or Nerd Font glyphs.

### `playpause_symbols`

| Field | Default | Displayed when |
|---|---|---|
| `play` | `▶` | The player is playing. |
| `pause` | `⏸` | The player is paused. |
| `stop` | `⏹` | The player is stopped. |

### `loopstatus_symbols`

| Field | Default | Displayed when |
|---|---|---|
| `none` | `󰑗` | Repeat is disabled. |
| `track` | `󰑘` | The current track repeats. |
| `playlist` | `󰑖` | The playlist repeats. |

### `shufflestatus_symbols`

| Field | Default | Displayed when |
|---|---|---|
| `on` | `󰒟` | Shuffle is enabled. |
| `off` | `󰒞` | Shuffle is disabled. |

Example:

```kdl
playpause_symbols {
    play "▶"
    pause "⏸"
    stop "⏹"
}

loopstatus_symbols {
    none "󰑗"
    track "󰑘"
    playlist "󰑖"
}

shufflestatus_symbols {
    on "󰒟"
    off "󰒞"
}
```

## Appearance

The `appearance` block controls colors. Color values are enum names written as strings, or an RGB tuple variant.

### Color values

The supported named colors are:

`Reset`, `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `Gray`, `DarkGray`, `LightRed`, `LightGreen`, `LightYellow`, `LightBlue`, `LightMagenta`, `LightCyan`, and `White`.

Custom RGB colors use the `Rgb` variant with three 8-bit channels:

```kdl
(Rgb)foreground 223 185 145
```

Each channel ranges from 0 to 255.

### `appearance.bar`

| Field | Default | Description |
|---|---|---|
| `foreground` | `White` | Filled portion of progress and volume gauges. |
| `background` | `Black` | Unfilled portion of progress and volume gauges. |

Both the `Progress` and `Volume` components use these two colors.

### `appearance.lyrics`

| Field | Default | Description |
|---|---|---|
| `active` | `White` | Color of the current lyric line. |
| `inactive` | `DarkGray` | Color of subsequent lyric lines. |

When timed lyrics are available, the current line is highlighted using `active`; the other displayed lines use `inactive`.

### `appearance.queue`

| Field | Default | Description |
|---|---|---|
| `active` | `LightYellow` | Color of the first queue entry. |
| `next` | `White` | Color of the second queue entry. |
| `future` | `DarkGray` | Color of all later entries, and the "No queue found" message. |

The queue component uses the order returned by the player's MPRIS track list. It displays at most half the component area's height in entries.

### `appearance.playpause`

| Field | Default | Description |
|---|---|---|
| `play` | `White` | Color when playback is active. |
| `pause` | `White` | Color when playback is paused. |
| `stop` | `White` | Color when playback is stopped. |

These colors correspond to the states and glyphs in `playpause_symbols`.

### `appearance.loopstatus`

| Field | Default | Description |
|---|---|---|
| `none` | `White` | Color when repeat is disabled. |
| `track` | `White` | Color when the current track repeats. |
| `playlist` | `White` | Color when the playlist repeats. |

### `appearance.shufflestatus`

| Field | Default | Description |
|---|---|---|
| `on` | `White` | Color when shuffle is enabled. |
| `off` | `White` | Color when shuffle is disabled. |

### `appearance.items`

The current `ItemColors` struct exposes these fields:

| Field | Default | Description |
|---|---|---|
| `title` | `White` | Track title text. |
| `album_artist` | `White` | Combined album and artist text. |
| `time` | `White` | Elapsed and total track time. |
| `volume` | `White` | Reserved/configured item color; the supplied TUI renderer currently uses `appearance.bar` for the volume gauge instead. |

The current struct does **not** define `artwork`, `progress`, or `controls` fields. Those names may appear in older or hand-written config examples, but they are not part of the `ItemColors` type shown in the supplied source.

## Layout

The `layout` block defines the available screen margins and a tree of containers and components.

```kdl
layout {
    margin {
        (Relative)horizontal 6
        (Constant)vertical 1
    }

    (Container)root {
        direction "Vertical"
        spacing 1

        children {
            (Length)constraint 1
            (Component)node {
                kind "Title"
                align "Center"
            }
        }
    }
}
```

The root node can be either a `Container` or a `Component`. Containers can contain further containers, allowing nested layouts.

### Margins

The `margin` block has two independent settings:

| Field | Type | Default | Description |
|---|---|---|---|
| `horizontal` | `MarginType` | `Relative(6)` | Horizontal inset from the terminal area. |
| `vertical` | `MarginType` | `Constant(0)` | Vertical inset from the terminal area. |

`MarginType` has two variants:

- `Relative(n)`: computes the margin as the corresponding terminal dimension divided by `n`. For example, `Relative(6)` uses `terminal_width / 6` horizontally, or `terminal_height / 6` vertically.
- `Constant(n)`: uses exactly `n` terminal cells as the margin.

Example:

```kdl
margin {
    (Relative)horizontal 6
    (Constant)vertical 1
}
```

**Important:** `Relative(0)` would attempt to divide by zero in the current TUI implementation. Use a positive value.

### Layout nodes

A layout node is one of two variants.

#### `Container`

A container divides its available rectangle among its children.

| Field | Type | Default | Description |
|---|---|---|---|
| `direction` | `Direction` | `Vertical` | Whether children are arranged vertically or horizontally. |
| `spacing` | `u16` | `0` | Number of terminal cells between adjacent children. |
| `children` | List of `LayoutItem` | Empty list | Ordered child entries, each with a constraint and a node. |

Supported directions:

- `Vertical`: children are arranged from top to bottom.
- `Horizontal`: children are arranged from left to right.

Each `children` entry has two fields:

- `constraint`: how much space the child should receive.
- `node`: the child `Container` or `Component`.

The order of the `children` entries determines their order on screen.

#### `Component`

A component renders one UI element.

| Field | Type | Default | Description |
|---|---|---|---|
| `kind` | `Component` | `Artwork` | Which UI element to render. |
| `align` | `Option<AlignmentSpec>` | `None` | Text alignment for components that support alignment. |

When `align` is omitted, the renderer uses left alignment. Alignment has no visible effect on components that do not render aligned text, such as `Artwork`, `Progress`, `Volume`, and `Spacer`.

### Constraints

A `LayoutItem`'s `constraint` determines how Ratatui allocates space to that child along the container's direction.

| Variant | Argument | Description |
|---|---|---|
| `Length(n)` | `u16` | Requests a fixed length of `n` cells. |
| `Percentage(n)` | `u16` | Requests `n` percent of the available space. |
| `Ratio(a, b)` | Two `u32` values | Requests the fraction `a / b` of the available space. |
| `Min(n)` | `u16` | Sets a minimum size of `n` cells. |
| `Max(n)` | `u16` | Sets a maximum size of `n` cells. |
| `Fill(n)` | `u16` | Takes a share of the remaining space, weighted by `n` relative to other fill constraints. |

Examples:

```kdl
(Length)constraint 16
(Percentage)constraint 25
(Ratio)constraint 1 3
(Min)constraint 4
(Max)constraint 20
(Fill)constraint 1
```

`Ratio(1, 3)` requests one third of the available space. For example, two horizontal children with ratios `1/3` and `2/3` split the space in those proportions.

These constraints are passed directly to Ratatui's layout engine. The final allocation is therefore subject to Ratatui's layout behavior and the space available in the terminal.

### Alignment

`align` accepts one of three values:

| Value | Description |
|---|---|
| `Left` | Align text to the left. |
| `Center` | Center text horizontally. |
| `Right` | Align text to the right. |

Example:

```kdl
(Component)node {
    kind "Title"
    align "Center"
}
```

### Components

The `kind` field selects what a component displays.

| Component | Description | Relevant appearance settings |
|---|---|---|
| `Artwork` | Displays the current track's artwork, when an image is available. The image is fitted into the component's rectangle and centered. | None in the current renderer. |
| `Title` | Displays the current track title. | `appearance.items.title` |
| `AlbumArtist` | Displays the album and artist as `album - artists`. | `appearance.items.album_artist` |
| `Progress` | Displays a gauge showing the current playback position relative to the track duration. | `appearance.bar.foreground`, `appearance.bar.background` |
| `Time` | Displays elapsed and total time in `MM:SS / MM:SS` format. | `appearance.items.time` |
| `Lyrics` | Displays timed lyrics starting at the current lyric line. If no lyrics are available, displays `No lyrics found`. | `appearance.lyrics.active`, `appearance.lyrics.inactive` |
| `Volume` | Displays the player's volume as a gauge labelled `Vol:`. | `appearance.bar.foreground`, `appearance.bar.background` |
| `Spacer` | Renders nothing; useful for reserving space or separating layout regions. | None |
| `PlayPause` | Displays the configured play, pause, or stop symbol based on playback state. | `playpause_symbols`, `appearance.playpause` |
| `LoopStatus` | Displays the configured symbol for repeat-off, repeat-track, or repeat-playlist state. | `loopstatus_symbols`, `appearance.loopstatus` |
| `ShuffleStatus` | Displays the configured symbol for shuffle-on or shuffle-off state. | `shufflestatus_symbols`, `appearance.shufflestatus` |
| `CustomText("...")` | Displays the supplied literal text. | No component-specific color is applied by the current renderer. |
| `Queue` | Displays the player's MPRIS track list, with separate colors for the current, next, and later entries. | `appearance.queue.active`, `appearance.queue.next`, `appearance.queue.future` |

Example custom text:

```kdl
(Component)node {
    (CustomText)kind "◀◀"
    align "Center"
}
```

The current renderer requires a current track before it renders any component. Consequently, even components such as `Queue` and `Volume` are not drawn when there is no current track.

## Defaults and implementation notes

- The top-level `Config` has a default implementation. If no config path is supplied, the file cannot be read, or parsing fails, the loader returns the built-in default configuration.
- Many nested structs also have Serde defaults, so omitted fields use their corresponding built-in values.
- The built-in layout is a vertical container containing artwork, title, album/artist, progress, time, a horizontal row with custom previous/next text and the play/pause indicator, lyrics, a spacer, and volume.
- The current `Component` enum does not contain a `Controls` variant. Use individual components such as `ShuffleStatus`, `PlayPause`, and `LoopStatus`, or `CustomText`, to construct a controls row.
- `appearance.items` currently contains only `title`, `album_artist`, `time`, and `volume`. The renderer uses the bar colors for the volume gauge, so `items.volume` is not currently read by the supplied TUI code.
- The `art_url_default` field exists in the config type, but its use is not visible in the supplied TUI source. Its exact behavior should be confirmed against the song-data implementation before relying on it.

## References

- [KDL language documentation](https://kdl.dev/)
- [kdl-serde crate documentation](https://docs.rs/kdl-serde/latest/kdl_serde/)
- [Ratatui layout module](https://docs.rs/ratatui/latest/ratatui/layout/index.html)
- [Ratatui `Constraint` documentation](https://docs.rs/ratatui/latest/ratatui/layout/enum.Constraint.html)
- [Ratatui `Alignment` documentation](https://docs.rs/ratatui/latest/ratatui/layout/enum.Alignment.html)
- [MPRIS specification](https://specifications.freedesktop.org/mpris/latest/)
