use serde::Deserialize;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

struct SongRequest<'a> {
    track_name: &'a str,
    artist_name: &'a str,
    album_name: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsResponse {
    pub id: u64,
    pub track_name: String,
    pub artist_name: String,
    pub album_name: String,
    pub duration: f64,
    pub instrumental: bool,
    pub has_word_sync: bool,
    pub plain_lyrics: Option<String>,
    pub synced_lyrics: Option<String>,
    pub lyricsfile: String,
}

fn lyric_request(song: SongRequest) -> Result<LyricsResponse, Box<dyn std::error::Error>> {
    let response = reqwest::blocking::Client::new()
        .get("https://lrclib.net/api/get")
        .query(&[
            ("track_name", song.track_name),
            ("artist_name", song.artist_name),
            ("album_name", song.album_name),
            // ("duration", &song.duration.to_string())
        ])
        .send()?
        .error_for_status()?;

    match response.status() {
        reqwest::StatusCode::OK => {
            let lyrics: LyricsResponse = response.json()?;

            Ok(lyrics)
        }
        reqwest::StatusCode::NOT_FOUND => Err("Lyrics not found.".into()),
        status => Err(format!("LRCLIB returned: {status}").into()),
    }
}

pub fn track_hash(artist: &str, title: &str, album: &str) -> u64 {
    let mut hasher = DefaultHasher::new();

    artist.hash(&mut hasher);
    title.hash(&mut hasher);
    album.hash(&mut hasher);

    hasher.finish()
}

fn save_synced_lyrics(
    lyrics: LyricsResponse,
    path: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(path.parent().unwrap())?;

    match lyrics.synced_lyrics {
        Some(l) => {
            std::fs::write(path, l)?;
            Ok(())
        }
        None => Err(format!("{} has no synced lyrics.", lyrics.track_name).into()),
    }
}

pub fn grab_lyrics(
    name: &str,
    artist: &str,
    album: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let cache_path = dirs::cache_dir()
        .expect("Could not find cache directory")
        .join("Jamz")
        .join("lyrics")
        .join(format!("{:016x}.lrc", track_hash(artist, name, album)));

    if !cache_path.exists() {
        let request = SongRequest {
            track_name: name,
            artist_name: artist,
            album_name: album,
        };
        let response = lyric_request(request)?;
        save_synced_lyrics(response, &cache_path)?;
    }

    Ok(fs::read_to_string(cache_path)?)
}

pub fn delete_lyrics(
    name: &str,
    artist: &str,
    album: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let cache_path = dirs::cache_dir()
        .expect("Could not find cache directory")
        .join("Jamz")
        .join("lyrics")
        .join(format!("{:016x}.lrc", track_hash(artist, name, album)));

    if cache_path.exists() {
        fs::remove_file(cache_path)?;
    }

    Ok(())
}
