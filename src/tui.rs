use std::cell::RefCell;
use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use mpris::{LoopStatus, PlaybackStatus};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    symbols::border,
    text::Line,
    widgets::{Block, Clear, LineGauge, Padding, Paragraph, Row, Table, Widget},
};

use ratatui_image::picker::Picker;
use ratatui_image::{Image, Resize};

use std::time::Duration;

use crate::{
    config::{self, AlignmentSpec},
    songdata::SongData,
};

const FRAME_DURATION: Duration = Duration::from_millis(100);

pub struct App<'a> {
    running: bool,
    help_panel: bool,
    player: mpris::Player,

    protocol: RefCell<Option<ratatui_image::protocol::Protocol>>,
    songdata: SongData,
    picker: Picker,

    discord_presence: &'a mut DiscordIpcClient,
    presence_dirty: bool,

    config: &'a config::Config,
}

impl<'a> App<'a> {
    pub fn new(config: &'a config::Config, client: &'a mut DiscordIpcClient) -> Self {
        let finder = match mpris::PlayerFinder::new() {
            Ok(f) => f,
            Err(e) => {
                println!("PlayerFinder error: {e}");
                std::process::exit(1)
            }
        };

        let player = match finder.find_active() {
            Ok(p) => p,
            Err(e) => {
                println!("Failed to find active player: {e}");
                std::process::exit(1)
            }
        };

        let picker = Picker::from_query_stdio().expect("Failed to detect terminal image support");

        // TODO: add error handling here
        let songdata = SongData::new(&player, config).ok().unwrap();

        Self {
            running: true,
            help_panel: false,
            player,
            protocol: RefCell::new(None),
            songdata,
            picker,
            discord_presence: client,
            presence_dirty: true,
            config,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            self.update_track();

            terminal.draw(|frame| self.draw(frame))?;

            if !self.running {
                break;
            }

            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(FRAME_DURATION)? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        }

        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        let position = self.player.get_position().unwrap_or(Duration::ZERO);

        let keybinds = self.config.keybinds;

        match key_event.code {
            code if code == KeyCode::Char(keybinds.quit) => self.exit(),
            code if code == KeyCode::Char(keybinds.next_track) => {
                self.player.next().unwrap();
                self.presence_dirty = true;
            }
            code if code == KeyCode::Char(keybinds.prev_track) => {
                self.player.previous().unwrap();
                self.presence_dirty = true;
            }
            code if code == KeyCode::Char(keybinds.rewind) => {
                self.player
                    .set_position(
                        self.songdata
                            .current_track
                            .as_ref()
                            .unwrap()
                            .track_id
                            .clone(),
                        &(position.saturating_sub(Duration::from_secs(15))),
                    )
                    .unwrap();
                self.presence_dirty = true;
            }
            code if code == KeyCode::Char(keybinds.forward) => {
                self.player
                    .set_position(
                        self.songdata
                            .current_track
                            .as_ref()
                            .unwrap()
                            .track_id
                            .clone(),
                        &(position.saturating_add(Duration::from_secs(15))),
                    )
                    .unwrap();
                self.presence_dirty = true;
            }
            code if code == KeyCode::Char(keybinds.toggle_shuffle) => self
                .player
                .set_shuffle(!self.player.get_shuffle().unwrap())
                .unwrap(),
            code if code == KeyCode::Char(keybinds.cycle_loop) => self
                .player
                .set_loop_status(match self.player.get_loop_status().unwrap() {
                    LoopStatus::None => LoopStatus::Playlist,
                    LoopStatus::Playlist => LoopStatus::Track,
                    LoopStatus::Track => LoopStatus::None,
                })
                .unwrap(),
            code if code == KeyCode::Char(keybinds.toggle_pause) => {
                self.player.play_pause().unwrap()
            }
            code if code == KeyCode::Char(keybinds.clear_song_cache) => {
                self.songdata.clear_cache();
            }
            code if code == KeyCode::Char(keybinds.volume_up) => self
                .player
                .set_volume(self.player.get_volume().unwrap() + 0.1)
                .unwrap(),
            code if code == KeyCode::Char(keybinds.volume_down) => self
                .player
                .set_volume(self.player.get_volume().unwrap() - 0.1)
                .unwrap(),
            code if code == KeyCode::Char(keybinds.help) => self.help_panel(),
            KeyCode::Esc => {
                if self.help_panel {
                    self.help_panel = false;
                }
            }
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.running = false;
    }

    fn help_panel(&mut self) {
        self.help_panel = !self.help_panel;
    }

    fn update_track(&mut self) {
        if self.songdata.update(&self.player, self.config) {
            *self.protocol.borrow_mut() = None;
            self.presence_dirty = true;
        }

        if self.presence_dirty {
            let (title, artist, album, art_url) = match &self.songdata.current_track {
                Some(t) => (
                    t.title.clone(),
                    t.artists.clone(),
                    t.album.clone(),
                    t.art_url.clone(),
                ),
                None => (
                    self.config.title_default.clone(),
                    self.config.artist_default.clone(),
                    self.config.album_default.clone(),
                    self.config.art_url_default.clone(),
                ),
            };
            let _ = self.discord_presence.set_activity(
                activity::Activity::new()
                    .activity_type(activity::ActivityType::Listening)
                    .details(title)
                    .state(format!("{artist} - {album}"))
                    .assets(
                        activity::Assets::new()
                            .large_image("jamz")
                            .large_text("Using Jamz")
                            .small_image(art_url)
                            .small_text(format!("{artist} - {album}")),
                    ),
            );
            self.presence_dirty = false;
        }
    }

    fn render_layout(&self, node: &config::LayoutNode, area: Rect, buf: &mut Buffer) {
        match node {
            config::LayoutNode::Container {
                direction,
                spacing,
                children,
            } => {
                let constraints: Vec<Constraint> =
                    children.iter().map(|c| c.constraint.to_ratatui()).collect();

                let layout = match direction {
                    config::Direction::Vertical => Layout::vertical(constraints),
                    config::Direction::Horizontal => Layout::horizontal(constraints),
                }
                .spacing(*spacing);

                let areas = layout.split(area);

                for (child, child_area) in children.iter().zip(areas.iter()) {
                    self.render_layout(&child.node, *child_area, buf);
                }
            }

            config::LayoutNode::Component { kind, align } => {
                self.render_component(kind, *align, area, buf);
            }
        }
    }

    fn render_component(
        &self,
        kind: &config::Component,
        align: Option<config::AlignmentSpec>,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let current_song = match &self.songdata.current_track {
            Some(t) => t,
            None => return,
        };
        let position = self.player.get_position().unwrap_or(Duration::ZERO);
        match kind {
            config::Component::Artwork => {
                if let Some(image) = &self.songdata.image {
                    let mut protocol = self.protocol.borrow_mut();

                    if protocol.is_none() {
                        *protocol = self
                            .picker
                            .new_protocol(image.clone(), area.as_size(), Resize::Fit(None))
                            .ok();
                    }

                    if let Some(protocol) = protocol.as_ref() {
                        let image_size = protocol.size();

                        let image_area = Rect {
                            x: area.x + (area.width.saturating_sub(image_size.width)) / 2,
                            y: area.y + (area.height.saturating_sub(image_size.height)) / 2,
                            width: image_size.width.min(area.width),
                            height: image_size.height.min(area.height),
                        };

                        Image::new(&protocol).render(image_area, buf);
                    }
                }
            }

            config::Component::Title => {
                Paragraph::new(current_song.title.clone())
                    .style(Style::new().fg(self.config.appearance.items.title.to_ratatui()))
                    .alignment(
                        align
                            .map(AlignmentSpec::to_ratatui)
                            .unwrap_or(Alignment::Left),
                    )
                    .render(area, buf);
            }

            config::Component::AlbumArtist => {
                Paragraph::new(format!("{} - {}", current_song.album, current_song.artists))
                    .style(Style::new().fg(self.config.appearance.items.album_artist.to_ratatui()))
                    .alignment(
                        align
                            .map(AlignmentSpec::to_ratatui)
                            .unwrap_or(Alignment::Left),
                    )
                    .render(area, buf);
            }

            config::Component::Progress => {
                let progress = position.as_secs_f64() / current_song.duration.as_secs_f64();

                LineGauge::default()
                    .filled_style(
                        Style::new().fg(self.config.appearance.bar.foreground.to_ratatui()),
                    )
                    .unfilled_style(
                        Style::new().fg(self.config.appearance.bar.background.to_ratatui()),
                    )
                    .label("")
                    .ratio(progress.clamp(0.0, 1.0))
                    .render(area, buf);
            }

            config::Component::Time => {
                Paragraph::new(format!(
                    "{} / {}",
                    format_duration(position),
                    format_duration(current_song.duration)
                ))
                .style(Style::new().fg(self.config.appearance.items.time.to_ratatui()))
                .alignment(
                    align
                        .map(AlignmentSpec::to_ratatui)
                        .unwrap_or(Alignment::Left),
                )
                .render(area, buf);
            }

            config::Component::PlayPause => {
                Paragraph::new(match self.player.get_playback_status().unwrap() {
                    PlaybackStatus::Paused => self.config.playpause_symbols.pause.clone(),
                    PlaybackStatus::Playing => self.config.playpause_symbols.play.clone(),
                    PlaybackStatus::Stopped => self.config.playpause_symbols.stop.clone(),
                })
                .style(
                    Style::new().fg(match self.player.get_playback_status().unwrap() {
                        PlaybackStatus::Paused => self.config.appearance.playpause.pause,
                        PlaybackStatus::Playing => self.config.appearance.playpause.play,
                        PlaybackStatus::Stopped => self.config.appearance.playpause.stop,
                    }
                    .to_ratatui()),
                )
                .alignment(
                    align
                        .map(AlignmentSpec::to_ratatui)
                        .unwrap_or(Alignment::Left),
                )
                .render(area, buf);
            }

            config::Component::Lyrics => {
                if let Some(lyrics) = &self.songdata.lyrics {
                    let timed_lines = lyrics.get_timed_lines();

                    let timestamp = format!(
                        "{:02}:{:02}.{:02}",
                        position.as_secs() / 60,
                        position.as_secs() % 60,
                        position.subsec_millis() / 10,
                    );

                    let timestamp = lrc::TimeTag::from_str(&timestamp).unwrap();

                    let start = lyrics.find_timed_line_index(timestamp).unwrap_or(0);

                    let lines: Vec<Line> = timed_lines
                        .iter()
                        .skip(start)
                        .take(area.height as usize)
                        .enumerate()
                        .map(|(i, (_, text))| {
                            let color = if i == 0 {
                                self.config.appearance.lyrics.active.to_ratatui()
                            } else {
                                self.config.appearance.lyrics.inactive.to_ratatui()
                            };

                            Line::styled(text.to_string(), Style::default().fg(color))
                        })
                        .collect();

                    Paragraph::new(lines)
                        .alignment(
                            align
                                .map(AlignmentSpec::to_ratatui)
                                .unwrap_or(Alignment::Left),
                        )
                        .render(area, buf);
                } else {
                    Paragraph::new("No lyrics found")
                        .alignment(
                            align
                                .map(AlignmentSpec::to_ratatui)
                                .unwrap_or(Alignment::Left),
                        )
                        .render(area, buf);
                }
            }

            config::Component::Volume => {
                LineGauge::default()
                    .filled_style(
                        Style::new().fg(self.config.appearance.bar.foreground.to_ratatui()),
                    )
                    .unfilled_style(
                        Style::new().fg(self.config.appearance.bar.background.to_ratatui()),
                    )
                    .label("Vol: ")
                    .ratio(self.player.get_volume().unwrap().clamp(0.0, 1.0))
                    .render(area, buf);
            }

            config::Component::Spacer => {}

            config::Component::LoopStatus => {
                Paragraph::new(match self.player.get_loop_status().unwrap() {
                    LoopStatus::None => self.config.loopstatus_symbols.none.clone(),
                    LoopStatus::Track => self.config.loopstatus_symbols.track.clone(),
                    LoopStatus::Playlist => self.config.loopstatus_symbols.playlist.clone(),
                })
                .style(
                    Style::new().fg(match self.player.get_loop_status().unwrap() {
                        LoopStatus::None => self.config.appearance.loopstatus.none,
                        LoopStatus::Track => self.config.appearance.loopstatus.track,
                        LoopStatus::Playlist => self.config.appearance.loopstatus.playlist,
                    }
                    .to_ratatui()),
                )
                .alignment(
                    align
                        .map(AlignmentSpec::to_ratatui)
                        .unwrap_or(Alignment::Left),
                )
                .render(area, buf);
            }

            config::Component::ShuffleStatus => {
                Paragraph::new(match self.player.get_shuffle().unwrap() {
                    true => self.config.shufflestatus_symbols.on.clone(),
                    false => self.config.shufflestatus_symbols.off.clone(),
                })
                .style(
                    Style::new().fg(match self.player.get_shuffle().unwrap() {
                        true => self.config.appearance.shufflestatus.on,
                        false => self.config.appearance.shufflestatus.off,
                    }
                    .to_ratatui()),
                )
                .alignment(
                    align
                        .map(AlignmentSpec::to_ratatui)
                        .unwrap_or(Alignment::Left),
                )
                .render(area, buf);
            }

            config::Component::CustomText(text) => {
                Paragraph::new(text.as_str())
                    .alignment(
                        align
                            .map(AlignmentSpec::to_ratatui)
                            .unwrap_or(Alignment::Left),
                    )
                    .render(area, buf);
            }

            config::Component::Queue => {
                if let Some(tracks) = self.player.get_track_list().ok() {
                    let lines: Vec<Line> = tracks
                        .metadata_iter(&self.player)
                        .unwrap()
                        .take((area.height / 2) as usize)
                        .enumerate()
                        .map(|(i, meta)| {
                            let color = if i == 0 {
                                self.config.appearance.queue.active.to_ratatui()
                            } else if i == 1 {
                                self.config.appearance.queue.next.to_ratatui()
                            } else {
                                self.config.appearance.queue.future.to_ratatui()
                            };

                            let title = meta.title().unwrap_or(&self.config.title_default);
                            let artists = meta
                                .artists()
                                .unwrap_or(vec![&self.config.artist_default])
                                .join(", ");

                            let text = format!("[{}] {}\n\t{}", i, title, artists);

                            Line::styled(text.to_string(), Style::default().fg(color))
                        })
                        .collect();

                    Paragraph::new(lines)
                        .alignment(
                            align
                                .map(AlignmentSpec::to_ratatui)
                                .unwrap_or(Alignment::Left),
                        )
                        .render(area, buf)
                } else {
                    Paragraph::new("No queue found")
                        .alignment(
                            align
                                .map(AlignmentSpec::to_ratatui)
                                .unwrap_or(Alignment::Left),
                        )
                        .style(
                            Style::default().fg(self.config.appearance.queue.future.to_ratatui()),
                        )
                        .render(area, buf)
                };
            }
        }
    }
}

impl Widget for &App<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let width = area.width;
        let height = area.height;

        let area = area.inner(Margin {
            horizontal: match self.config.layout.margin.horizontal {
                config::MarginType::Relative(m) => width / m,
                config::MarginType::Constant(m) => m,
            },
            vertical: match self.config.layout.margin.vertical {
                config::MarginType::Relative(m) => height / m,
                config::MarginType::Constant(m) => m,
            },
        });

        self.render_layout(&self.config.layout.root, area, buf);

        if self.help_panel {
            let help_area = area.centered(Constraint::Percentage(50), Constraint::Percentage(60));

            let help_block = Block::bordered()
                .title(Line::from("Help").centered())
                .border_set(border::THICK)
                .border_style(Style::new().cyan())
                .padding(Padding::symmetric(2, 1));

            let help_rows = vec![
                Row::new(vec![Line::from("Music Controls").bold().underlined()]),
                Row::new(vec![
                    Line::from("Next song"),
                    Line::from(self.config.keybinds.next_track.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Previous song"),
                    Line::from(self.config.keybinds.prev_track.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Forward 15 seconds"),
                    Line::from(self.config.keybinds.forward.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Backward 15 seconds"),
                    Line::from(self.config.keybinds.rewind.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Toggle play/pause"),
                    Line::from(self.config.keybinds.toggle_pause.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Toggle shuffle"),
                    Line::from(self.config.keybinds.toggle_shuffle.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Cycle loop"),
                    Line::from(self.config.keybinds.cycle_loop.to_string()).right_aligned(),
                ]),
                Row::new(vec![Line::from("")]),
                Row::new(vec![Line::from("Volume Controls").bold().underlined()]),
                Row::new(vec![
                    Line::from("Volume Up"),
                    Line::from(self.config.keybinds.volume_up.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Volume Down"),
                    Line::from(self.config.keybinds.volume_down.to_string()).right_aligned(),
                ]),
                Row::new(vec![Line::from("")]),
                Row::new(vec![Line::from("App Controls").bold().underlined()]),
                Row::new(vec![
                    Line::from("Show help"),
                    Line::from(self.config.keybinds.help.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Clear cache for current song"),
                    Line::from(self.config.keybinds.clear_song_cache.to_string()).right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Quit"),
                    Line::from(self.config.keybinds.quit.to_string()).right_aligned(),
                ]),
            ];

            let help_widths = [Constraint::Fill(1), Constraint::Length(3)];

            Clear.render(help_area, buf);
            Table::new(help_rows, help_widths)
                .block(help_block)
                .render(help_area, buf)
        }
    }
}

fn format_duration(d: Duration) -> String {
    let total_secs = d.as_secs();
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
}
