pub fn get_tracklist(player: &mpris::Player) {
    let list = player.get_track_list().unwrap();
}
