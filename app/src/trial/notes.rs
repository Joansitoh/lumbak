//! `--fake-notes`: made-up notifications and songs that come and go.
use crate::*;

/// In place of what Windows holds and plays, a made-up run of it (each step is said on stderr): one
/// notification, another, one that goes as the next comes, a full list, one gone from the middle, a full
/// list again and one more, a song that comes, changes and goes, and all cleared.
pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let steps: [(&[u32], u8, u64); 12] = [
            (&[], 0, 2600),
            (&[1], 0, 1100),
            (&[2, 1], 0, 1100),
            (&[2], 0, 70),
            (&[3, 2], 0, 1100),
            (&[4, 3, 2], 0, 1100),
            (&[4, 2], 0, 1100),
            (&[5, 4, 2], 0, 1100),
            (&[6, 5, 4, 2], 0, 1100),
            (&[6, 5, 4, 2], 1, 1100),
            (&[6, 5, 4, 2], 2, 1100),
            (&[], 0, 0),
        ];
        for (ids, song, wait) in steps {
            let note = |id: &u32| notes::Note { id: *id, app: String::new(), app_name: "Trial".into(), title: format!("Made-up notification {id}"), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
            *NOTES.lock().unwrap() = Some(ids.iter().map(note).collect());
            let track = media::Track { title: format!("Made-up song {song}"), artist: "Nobody".into(), app: String::new(), playing: song > 1, position: None, length: None, can_next: true, can_previous: true, can_seek: true, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() };
            *MEDIA.lock().unwrap() = ((song > 0).then_some(track), None);
            eprintln!("step {ids:?} {song}");
            post(WM_NOTES_READ);
            post(WM_MEDIA_READ);
            std::thread::sleep(Duration::from_millis(wait));
        }
    });
}

/// What a click asks of a trial's made-up notifications, done to them.
pub fn pretend_away(spot: Spot) {
    if let Some(held) = &mut *NOTES.lock().unwrap() {
        let away = bar::flyout::put_away(spot, held);
        held.retain(|n| !away.contains(&n.id));
    }
    post(WM_NOTES_READ);
}
