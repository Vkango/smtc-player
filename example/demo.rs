use smtc_player::{SmtcEvent, SmtcPlayer};
use std::sync::Arc;
use std::time::Duration;
use windows::core::Result;

const TRACKS: &[(&str, &str, &str, &str)] = &[
    (
        "歌曲: 零",
        "歌手: 0",
        "专辑: Zero",
        r"E:\Project\Rust\smtc-player\examples\assets\0.png",
    ),
    (
        "歌曲: 一",
        "歌手: 1",
        "专辑: One",
        r"E:\Project\Rust\smtc-player\examples\assets\1.png",
    ),
];

const TRACK_DURATION: Duration = Duration::from_secs(180);
const ROTATE_INTERVAL: Duration = Duration::from_secs(10);

fn main() -> Result<()> {
    let smtc = Arc::new(SmtcPlayer::new()?);

    let smtc_clone = Arc::clone(&smtc);
    smtc.on_event(move |event| {
        println!("[event] {:?}", event);
        match event {
            SmtcEvent::Play => {
                smtc_clone.set_playback_status(true).unwrap();
            }
            SmtcEvent::Pause => {
                smtc_clone.set_playback_status(false).unwrap();
            }
            SmtcEvent::Next => {
                println!("[hint] Next pressed (demo: auto-rotate handles switching)")
            }
            SmtcEvent::Previous => {
                println!("[hint] Previous pressed (demo: auto-rotate handles switching)")
            }
            SmtcEvent::Stop => {
                smtc_clone.set_playback_status(false).unwrap();
            }
        }
    })?;

    let (title, artist, album, cover) = TRACKS[0];
    smtc.set_media_info(title, artist, album, Some(cover))?;
    smtc.set_playback_status(true)?;
    smtc.set_timeline(Duration::ZERO, TRACK_DURATION)?;
    println!("[track 0] {title} — {artist} ({album})");

    let rotate = Arc::clone(&smtc);
    std::thread::spawn(move || {
        let mut idx: usize = 0;
        let mut pos: u64 = 0;
        loop {
            std::thread::sleep(ROTATE_INTERVAL);

            pos += ROTATE_INTERVAL.as_secs() % TRACK_DURATION.as_secs();
            if pos >= TRACK_DURATION.as_secs() {
                pos = 0;
            }

            idx = (idx + 1) % TRACKS.len();
            let (title, artist, album, cover) = TRACKS[idx];
            println!("[track {}] {title} — {artist} ({album}) pos={pos}s", idx);

            if let Err(e) = rotate.set_media_info(title, artist, album, Some(cover)) {
                eprintln!("[error] set_media_info: {e}");
            }
            if let Err(e) = rotate.set_timeline(Duration::from_secs(pos), TRACK_DURATION) {
                eprintln!("[error] set_timeline: {e}");
            }
        }
    });

    std::thread::park();
    Ok(())
}
