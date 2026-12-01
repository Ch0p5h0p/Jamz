use std::io;
use std::cell::RefCell;

use lrc::Lyrics;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use mpris::PlaybackStatus;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Borders, Clear, Gauge, LineGauge, Padding, Paragraph, Row, Table, Widget},
};

use ratatui_image::picker::Picker;
use ratatui_image::{Image, Resize};

use std::time::Duration;

use crate::{cover_helper, lyric_helper};

const FRAME_DURATION: Duration = Duration::from_millis(100);

pub struct App {
    running: bool,
    help_panel: bool,
    player: mpris::Player,

    current_track: Option<(String, String, String)>,
    lyrics: Option<Lyrics>,
    image: Option<image::DynamicImage>,
    protocol: RefCell<Option<ratatui_image::protocol::Protocol>>,

    picker: Picker,
}

impl App {
    pub fn new() -> Self {
        let finder = match mpris::PlayerFinder::new() {
            Ok(f) => f,
            Err(e) => panic!("PlayerFinder error: {e}"),
        };

        let player = match finder.find_active() {
            Ok(p) => p,
            Err(e) => panic!("Failed to find active player: {e}"),
        };

        let picker = Picker::from_query_stdio().expect("Failed to detect terminal image support");

        Self {
            running: true,
            help_panel: false,
            player,
            current_track: None,
            lyrics: None,
            image: None,
            protocol: RefCell::new(None),
            picker,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.update_track();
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
        let metadata = self
            .player
            .get_metadata()
            .unwrap_or_else(|e| panic!("failed to get metadata: {e}"));

        let position = self.player.get_position().unwrap_or(Duration::ZERO);

        let title = metadata
            .title()
            .unwrap_or("tf are u listening to")
            .to_string();

        let track_id = metadata
            .track_id()
            .expect("Can't change position, no track id");
        
        let artists = metadata.artists().map(|a| a.join(", ")).unwrap_or_default();

        let album = metadata.album_name().unwrap_or("Unknown album").to_string();

        match key_event.code {
            KeyCode::Char('Q') => self.exit(),
            KeyCode::Char('j') | KeyCode::Left => self.player.next().unwrap(),
            KeyCode::Char('k') | KeyCode::Right => self.player.previous().unwrap(),
            KeyCode::Char('h') => self
                .player
                .set_position(
                    track_id,
                    &(position.saturating_sub(Duration::from_secs(15))),
                )
                .unwrap(),
            KeyCode::Char('l') => self
                .player
                .set_position(
                    track_id,
                    &(position.saturating_add(Duration::from_secs(15))),
                )
                .unwrap(),
            KeyCode::Char(' ') | KeyCode::Char('p') => self.player.play_pause().unwrap(),
            KeyCode::Char('O') => {
                let _ = lyric_helper::delete_lyrics(&title, &artists, &album);
                let _ = cover_helper::delete_artwork(&title, &artists, &album);
                self.current_track = None;
            }
            KeyCode::Char('u') => self
                .player
                .set_volume(self.player.get_volume().unwrap() + 0.1)
                .unwrap(),
            KeyCode::Char('i') => self
                .player
                .set_volume(self.player.get_volume().unwrap() - 0.1)
                .unwrap(),
            KeyCode::Char('?') => self.help_panel(),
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
        let metadata = self.player.get_metadata().expect("Failed to get metadata");

        let title = metadata
            .title()
            .unwrap_or("tf are u listening to")
            .to_string();

        let artists = metadata.artists().map(|a| a.join(", ")).unwrap_or_default();

        let album = metadata.album_name().unwrap_or("Unknown album").to_string();

        let track = (title.clone(), artists.clone(), album.clone());

        let art_url = metadata.art_url();

        if self.current_track.as_ref() == Some(&track) {
            return;
        }

        self.current_track = Some(track);
        *self.protocol.borrow_mut() = None;

        self.lyrics = lyric_helper::grab_lyrics(&title, &artists, &album)
            .ok()
            .and_then(|l| Lyrics::from_str(&l).ok());

        self.image = art_url
            .and_then(|url| cover_helper::grab_artwork(&title, &artists, &album, url).ok())
            .and_then(|path| {
                image::ImageReader::open(path)
                    .and_then(|reader| reader.with_guessed_format())
                    .ok()
            })
            .and_then(|reader| reader.decode().ok());
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let width = area.width;
        let height = area.height;

        let area = area.inner(Margin {
            horizontal: width / 6,
            vertical: 2,
        });

        let layout = Layout::vertical([
            Constraint::Length(16), // image
            Constraint::Length(1),  // title
            Constraint::Length(1),  // album + artist
            Constraint::Length(1),  // progress bar
            Constraint::Length(1),  // time
            Constraint::Length(2),  // buttons
            Constraint::Length(16), // lyrics
            Constraint::Length(1),  // spacer
            Constraint::Length(1),  // volume
        ])
        .split(area);

        let buttons = Layout::horizontal([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(layout[5]);

        // TODO: figure out something better to do than panicking
        let metadata = self
            .player
            .get_metadata()
            .unwrap_or_else(|e| panic!("failed to get metadata: {e}"));

        let album = metadata.album_name().unwrap_or("tf album is this");
        let artists = metadata
            .artists()
            .map(|a| a.join(", "))
            .unwrap_or_else(|| "who tf are u listening to".to_string());
        let title = metadata.title().unwrap_or("tf are u listening to");

        if let Some(image) = &self.image {
            let mut protocol = self.protocol.borrow_mut();

            if protocol.is_none() {
                *protocol = self.picker
                    .new_protocol(image.clone(), layout[0].as_size(), Resize::Fit(None)).ok();
            }

            if let Some(protocol) = protocol.as_ref() {
                let image_size = protocol.size();

                let image_area = Rect {
                    x: layout[0].x + (layout[0].width.saturating_sub(image_size.width)) / 2,
                    y: layout[0].y + (layout[0].height.saturating_sub(image_size.height + 1)) / 2 - 1,
                    width: image_size.width.min(layout[0].width),
                    height: image_size.height.min(layout[0].height),
                };

                Image::new(&protocol).render(image_area, buf);
            }
        }

        Paragraph::new(title)
            // .style(Style::new().red().on_black().bold())
            .centered()
            .render(layout[1], buf);

        Paragraph::new(format!("{album} - {artists}"))
            .centered()
            .render(layout[2], buf);

        let position = self.player.get_position().unwrap_or(Duration::ZERO);
        let duration = metadata.length().unwrap_or(Duration::ZERO);
        let progress = position.as_secs_f64() / duration.as_secs_f64();

        LineGauge::default()
            .filled_style(Style::new().white().on_black())
            .unfilled_style(Style::new().black().on_black())
            .label("")
            .ratio(progress.clamp(0.0, 1.0))
            .render(layout[3], buf);

        Paragraph::new(format!(
            "{} / {}",
            format_duration(position),
            format_duration(duration)
        ))
        .centered()
        .render(layout[4], buf);

        Paragraph::new(match self.player.get_playback_status().unwrap() {
            PlaybackStatus::Paused => "▶",
            PlaybackStatus::Playing => "⏸",
            PlaybackStatus::Stopped => "⏹",
        })
        .centered()
        .render(buttons[1], buf);

        Paragraph::new("◀◀").centered().render(buttons[0], buf);
        Paragraph::new("▶▶").centered().render(buttons[2], buf);

        // Lyrics
        if let Some(lyrics) = &self.lyrics {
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
                .take(layout[6].height as usize)
                .enumerate()
                .map(|(i, (_, text))| {
                    let color = if i == 0 {
                        Color::White
                    } else {
                        Color::DarkGray
                    };

                    Line::styled(text.to_string(), Style::default().fg(color))
                })
                .collect();

            Paragraph::new(lines).render(layout[6], buf);
        } else {
            Paragraph::new("No lyrics found").render(layout[6], buf);
        }

        LineGauge::default()
            .filled_style(Style::new().white().on_black())
            .unfilled_style(Style::new().black().on_black())
            .label("Vol: ")
            .ratio(self.player.get_volume().unwrap().clamp(0.0, 1.0))
            .render(layout[8], buf);

        if self.help_panel {
            let help_area = area.centered(Constraint::Percentage(50), Constraint::Percentage(60));

            let help_block = Block::bordered()
                .title(Line::from("Help").centered())
                .border_set(border::THICK)
                .border_style(Style::new().cyan())
                .padding(Padding::symmetric(2, 1));

            let help_rows = vec![
                Row::new(vec![
                    Line::from("Music Controls").bold().underlined(),
                ]),
                Row::new(vec![
                    Line::from("Next song"),
                    Line::from("j/→").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Previous song"),
                    Line::from("k/←").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Forward 15 seconds"),
                    Line::from("l").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Backward 15 seconds"),
                    Line::from("h").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Toggle play/pause"),
                    Line::from("p").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from(""),
                ]),
                Row::new(vec![
                    Line::from("Volume Controls").bold().underlined(),
                ]),
                Row::new(vec![
                    Line::from("Volume Up"),
                    Line::from("u").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Volume Down"),
                    Line::from("i").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from(""),
                ]),
                Row::new(vec![
                    Line::from("App Controls").bold().underlined(),
                ]),
                Row::new(vec![
                    Line::from("Show help"),
                    Line::from("?").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Clear cache for current song"),
                    Line::from("O").right_aligned(),
                ]),
                Row::new(vec![
                    Line::from("Quit"),
                    Line::from("Q").right_aligned()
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
