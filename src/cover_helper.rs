use crate::lyric_helper;
use std::fs;
use std::path::PathBuf;

fn save_artwork(url: &str, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(path.parent().unwrap())?;

    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let bytes = response.bytes()?;

    fs::write(path, bytes)?;

    Ok(())
}

pub fn grab_artwork(
    name: &str,
    artist: &str,
    album: &str,
    url: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cache_path = dirs::cache_dir()
        .expect("Could not find cache directory")
        .join("Jamz")
        .join("artwork")
        .join(format!(
            "{:016x}.img",
            lyric_helper::track_hash(artist, name, album)
        ));

    if !cache_path.exists() {
        save_artwork(url, &cache_path)?;
    }

    Ok(cache_path)
}


pub fn delete_artwork(
    name: &str,
    artist: &str,
    album: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let cache_path = dirs::cache_dir()
        .expect("Could not find cache directory")
        .join("Jamz")
        .join("lyrics")
        .join(format!("{:016x}.lrc", lyric_helper::track_hash(artist, name, album)));

    if cache_path.exists() {
        fs::remove_file(cache_path)?;
    }

    Ok(())
}
