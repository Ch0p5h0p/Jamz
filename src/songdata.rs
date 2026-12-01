use crate::{cover_helper, lyric_helper, config};

use mpris::TrackID;
use ratatui_image::picker::Picker;
use std::{cell::RefCell, time::Duration};
use lrc::Lyrics;

#[derive(PartialEq, Clone)]
pub struct TrackData {
    pub title: String,
    pub track_id: TrackID,
    pub artists: String,
    pub album: String,
    pub art_url: String,
    pub duration: Duration,
}

impl TrackData {
    pub fn from_metadata(meta: mpris::Metadata, config: &config::Config) -> Self {
        let title = match meta.title() {
            Some(t) => t.to_string(),
            None => config.title_default.clone()
        };

        let track_id = match meta.track_id() {
            Some(id) => id,
            None => TrackID::no_track()
        };

        let artists = match meta.artists() {
            Some(a) => a.join(", "),
            None => config.artist_default.clone()
        };
        
        let album = match meta.album_name() {
            Some(name) => name.to_string(),
            None => config.album_default.clone()
        };

        let art_url = match meta.art_url() {
            Some(url) => url.to_string(),
            None => config.art_url_default.clone()
        };

        let duration = match meta.length() {
            Some(d) => d,
            None => Duration::ZERO
        };

        Self { title, track_id, artists, album, art_url, duration }

    }
}

pub struct SongData {
    pub current_track: Option<TrackData>,
    pub lyrics: Option<Lyrics>,
    pub image: Option<image::DynamicImage>,

    pub picker: Picker,
}

impl SongData {
    pub fn new(player: &mpris::Player, config: &config::Config) -> Result<Self, Box<dyn std::error::Error>> {
        let picker = Picker::from_query_stdio()?;

        // let current_track = match player.get_metadata().ok() {
        //     Some(meta) => Some(TrackData::from_metadata(meta, config)),
        //     None => None,
        // };

        let mut data = Self {
            current_track: None,
            lyrics: None,
            image: None,
            picker
        };

        data.update(player, config);

        Ok(data) 

    }

    pub fn update(&mut self, player: &mpris::Player, config: &config::Config) -> bool {
        // if let None = self.current_track {
        //     return
        // }

        let new_meta = match player.get_metadata().ok() {
            Some(meta) => meta,
            None => return false,
        };

        let track = TrackData::from_metadata(new_meta, config);

        if self.current_track.as_ref() == Some(&track) {
            return false;
        };

        self.current_track = Some(track.clone());

        self.lyrics = lyric_helper::grab_lyrics(&track.title, &track.artists, &track.album)
            .ok()
            .and_then(|l| Lyrics::from_str(&l).ok());

        self.image = cover_helper::grab_artwork(&track.title, &track.artists, &track.album, &track.art_url)
            .ok()
            .and_then(|path| {
                image::ImageReader::open(path)
                    .and_then(|reader| reader.with_guessed_format())
                    .ok()
            })
            .and_then(|reader| reader.decode().ok());

        return true;
    }

    pub fn clear_cache(&mut self) {
        let current_track = self.current_track.as_ref().unwrap();
        let _ = lyric_helper::delete_lyrics(&current_track.title, &current_track.artists, &current_track.album);
        let _ = cover_helper::delete_artwork(&current_track.title, &current_track.artists, &current_track.album);
        self.current_track = None;
        self.lyrics = None;
        self.image = None;
    }

}

