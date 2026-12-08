use ratatui::{layout, style};
use serde::Deserialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LayoutConfig {
    pub margin: MarginConfig,
    pub root: LayoutNode,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            margin: MarginConfig::default(),
            root: LayoutNode::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct MarginConfig {
    pub horizontal: MarginType,
    pub vertical: MarginType,
}

impl Default for MarginConfig {
    fn default() -> Self {
        Self {
            horizontal: MarginType::Relative(6),
            vertical: MarginType::Constant(0),
        }
    }
}

#[derive(Debug, Copy, Clone, Deserialize)]
pub enum MarginType {
    Relative(u16),
    Constant(u16),
}

impl Default for MarginType {
    fn default() -> Self {
        Self::Constant(0)
    }
}

#[derive(Debug, Deserialize)]
pub enum LayoutNode {
    Container {
        #[serde(default)]
        direction: Direction,
        #[serde(default)]
        spacing: u16,
        #[serde(default)]
        children: Vec<LayoutItem>,
    },
    Component {
        #[serde(default)]
        kind: Component,
        #[serde(default)]
        align: Option<AlignmentSpec>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LayoutItem {
    pub constraint: ConstraintSpec,
    pub node: LayoutNode,
}

impl Default for LayoutItem {
    fn default() -> Self {
        Self {
            constraint: ConstraintSpec::default(),
            node: LayoutNode::default(),
        }
    }
}

#[derive(Debug, Copy, Clone, Deserialize)]
pub enum Direction {
    Vertical,
    Horizontal,
}

impl Default for Direction {
    fn default() -> Self {
        Self::Vertical
    }
}

#[derive(Debug, Copy, Clone, Deserialize)]
pub enum ConstraintSpec {
    Length(u16),
    Percentage(u16),
    Ratio(u32, u32),
    Min(u16),
    Max(u16),
    Fill(u16),
}

impl Default for ConstraintSpec {
    fn default() -> Self {
        Self::Length(1)
    }
}

impl ConstraintSpec {
    pub fn to_ratatui(self) -> layout::Constraint {
        macro_rules! map_variants {
            ( $( $variant:ident ),* $(,)?) => {
                match self {
                    $( Self::$variant(n) => layout::Constraint::$variant(n), )*
                    Self::Ratio(a, b) => layout::Constraint::Ratio(a, b),
                }
            }
        }

        map_variants!(Length, Percentage, Min, Max, Fill)
    }
}

#[derive(Debug, Copy, Clone, Deserialize)]
pub enum AlignmentSpec {
    Left,
    Center,
    Right,
}

impl Default for AlignmentSpec {
    fn default() -> Self {
        Self::Center
    }
}

impl AlignmentSpec {
    pub fn to_ratatui(self) -> layout::Alignment {
        match self {
            AlignmentSpec::Left => layout::Alignment::Left,
            AlignmentSpec::Center => layout::Alignment::Center,
            AlignmentSpec::Right => layout::Alignment::Right,
        }
    }
}

#[derive(Debug, Deserialize)]
pub enum Component {
    Artwork,
    Title,
    AlbumArtist,
    Progress,
    Time,
    Lyrics,
    Volume,
    Spacer,
    PlayPause,
    LoopStatus,
    ShuffleStatus,
    CustomText(String),
    Queue,
}

impl Default for Component {
    fn default() -> Self {
        Self::Artwork
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum UiColor {
    Reset,

    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    Gray,
    DarkGray,
    LightRed,
    LightGreen,
    LightYellow,
    LightBlue,
    LightMagenta,
    LightCyan,
    White,

    Rgb(u8, u8, u8),
}

impl Default for UiColor {
    fn default() -> Self {
        Self::White
    }
}

impl UiColor {
    pub fn to_ratatui(self) -> style::Color {
        macro_rules! map_variants {
            ($($variant:ident),* $(,)?) => {
                match self {
                    $(Self::$variant => style::Color::$variant,)*
                    Self::Rgb(r, g, b) => style::Color::Rgb(r, g, b),
                }
            };
        }

        map_variants!(
            Reset,
            Black,
            Red,
            Green,
            Yellow,
            Blue,
            Magenta,
            Cyan,
            Gray,
            DarkGray,
            LightRed,
            LightGreen,
            LightYellow,
            LightBlue,
            LightMagenta,
            LightCyan,
            White,
        )
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    pub bar: BarColors,
    pub lyrics: LyricsColors,
    pub queue: QueueColors,
    pub playpause: PlayPauseColors,
    pub loopstatus: LoopStatusColors,
    pub shufflestatus: ShuffleStatusColors,
    pub items: ItemColors,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            bar: BarColors::default(),
            lyrics: LyricsColors::default(),
            queue: QueueColors::default(),
            playpause: PlayPauseColors::default(),
            loopstatus: LoopStatusColors::default(),
            shufflestatus: ShuffleStatusColors::default(),
            items: ItemColors::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct BarColors {
    pub foreground: UiColor,
    pub background: UiColor,
}

impl Default for BarColors {
    fn default() -> Self {
        Self {
            foreground: UiColor::White,
            background: UiColor::Black,
        }
    }
}


#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct QueueColors {
    pub active: UiColor,
    pub next: UiColor,
    pub future: UiColor,
}

impl Default for QueueColors {
    fn default() -> Self {
        Self {
            active: UiColor::LightYellow,
            next: UiColor::White,
            future: UiColor::DarkGray,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LyricsColors {
    pub active: UiColor,
    pub inactive: UiColor,
}

impl Default for LyricsColors {
    fn default() -> Self {
        Self {
            active: UiColor::White,
            inactive: UiColor::DarkGray,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct PlayPauseColors {
    pub play: UiColor,
    pub pause: UiColor,
    pub stop: UiColor,
}

impl Default for PlayPauseColors {
    fn default() -> Self {
        Self {
            play: UiColor::White,
            pause: UiColor::White,
            stop: UiColor::White,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LoopStatusColors {
    pub none: UiColor,
    pub track: UiColor,
    pub playlist: UiColor,
}

impl Default for LoopStatusColors {
    fn default() -> Self {
        Self {
            none: UiColor::White,
            track: UiColor::White,
            playlist: UiColor::White,
        }
    }
}


#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ShuffleStatusColors {
    pub on: UiColor,
    pub off: UiColor
}

impl Default for ShuffleStatusColors {
    fn default() -> Self {
        Self {
            on: UiColor::White,
            off: UiColor::White,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ItemColors {
    pub artwork: UiColor,
    pub title: UiColor,
    pub album_artist: UiColor,
    pub progress: UiColor,
    pub time: UiColor,
    pub controls: UiColor,
    pub volume: UiColor,
}

impl Default for ItemColors {
    fn default() -> Self {
        Self {
            artwork: UiColor::White,
            title: UiColor::White,
            album_artist: UiColor::White,
            progress: UiColor::White,
            time: UiColor::White,
            controls: UiColor::White,
            volume: UiColor::White,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct PlayPauseSymbols {
    pub play: String,
    pub pause: String,
    pub stop: String,
}

impl Default for PlayPauseSymbols {
    fn default() -> Self {
        Self {
            play: "▶".into(),
            pause: "⏸".into(),
            stop: "⏹".into(),
        }
    }
}


#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LoopStatusSymbols {
    pub none: String,
    pub track: String,
    pub playlist: String,
}

impl Default for LoopStatusSymbols {
    fn default() -> Self {
        Self {
            none: "󰑗".into(),
            track: "󰑘".into(),
            playlist: "󰑖".into(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ShuffleStatusSymbols {
    pub on: String,
    pub off: String,
}

impl Default for ShuffleStatusSymbols {
    fn default() -> Self {
        Self {
            on: "󰒟".into(),
            off: "󰒞".into(),
        }
    }
}

#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(default)]
pub struct Keybinds {
    pub next_track: char,
    pub prev_track: char,
    pub forward: char,
    pub rewind: char,
    pub toggle_shuffle: char,
    pub cycle_loop: char,
    pub clear_song_cache: char,
    pub volume_up: char,
    pub volume_down: char,
    pub toggle_pause: char,
    pub quit: char,
    pub help: char,
}

impl Default for Keybinds {
    fn default() -> Self {
        Self {
            next_track: 'j',
            prev_track: 'k',
            forward: 'l',
            rewind: 'h',
            toggle_shuffle: 'y',
            cycle_loop: 'o',
            clear_song_cache: 'Z',
            volume_up: 'u',
            volume_down: 'i',
            toggle_pause: 'p',
            quit: 'Q',
            help: '?',
        }
    }
}




#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub title_default: String,
    pub artist_default: String,
    pub album_default: String,
    pub art_url_default: String,
    pub playpause_symbols: PlayPauseSymbols,
    pub loopstatus_symbols: LoopStatusSymbols,
    pub shufflestatus_symbols: ShuffleStatusSymbols,

    pub keybinds: Keybinds,

    pub appearance: AppearanceConfig,
    pub layout: LayoutConfig,
}

impl Config {
    pub fn load_config(config_path: Option<PathBuf>) -> Self {
        let config_path = match config_path {
            Some(p) => p,
            None => return Self::default(),
        };

        let contents = match fs::read_to_string(config_path) {
            Ok(contents) => contents,
            Err(_) => return Self::default(),
        };

        match kdl_serde::from_str(&contents) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("Failed to parse config:\n{e:#?}");
                Self::default()
            }
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title_default: "No title".into(),
            artist_default: "No artist".into(),
            album_default: "No album".into(),
            art_url_default: String::new(),
            playpause_symbols: PlayPauseSymbols::default(),
            loopstatus_symbols: LoopStatusSymbols::default(),
            shufflestatus_symbols: ShuffleStatusSymbols::default(),
            keybinds: Keybinds::default(),

            appearance: AppearanceConfig::default(),
            layout: LayoutConfig::default(),
        }
    }
}

impl Default for LayoutNode {
    fn default() -> Self {
        Self::Container {
            direction: Direction::Vertical,
            spacing: 0,
            children: vec![
                LayoutItem {
                    constraint: ConstraintSpec::Length(16),
                    node: LayoutNode::Component {
                        kind: Component::Artwork,
                        align: None,
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::Title,
                        align: Some(AlignmentSpec::Center),
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::AlbumArtist,
                        align: Some(AlignmentSpec::Center),
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::Progress,
                        align: None,
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::Time,
                        align: Some(AlignmentSpec::Center),
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(2),
                    node: LayoutNode::Container {
                        direction: Direction::Horizontal,
                        spacing: 0,
                        children: vec![
                            LayoutItem {
                                constraint: ConstraintSpec::Percentage(33),
                                node: LayoutNode::Component {
                                    kind: Component::CustomText("◀◀".to_string()),
                                    align: Some(AlignmentSpec::Center),
                                },
                            },
                            LayoutItem {
                                constraint: ConstraintSpec::Percentage(33),
                                node: LayoutNode::Component {
                                    kind: Component::PlayPause,
                                    align: Some(AlignmentSpec::Center),
                                },
                            },
                            LayoutItem {
                                constraint: ConstraintSpec::Percentage(34),
                                node: LayoutNode::Component {
                                    kind: Component::CustomText("▶▶".to_string()),
                                    align: Some(AlignmentSpec::Center),
                                },
                            },
                        ],
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(16),
                    node: LayoutNode::Component {
                        kind: Component::Lyrics,
                        align: None,
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::Spacer,
                        align: None,
                    },
                },
                LayoutItem {
                    constraint: ConstraintSpec::Length(1),
                    node: LayoutNode::Component {
                        kind: Component::Volume,
                        align: None,
                    },
                },
            ],
        }
    }
}
