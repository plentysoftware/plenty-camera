//! Transfer between devices (Plenty Core's Transfer page, wired as Plenty Calculator's): Camera has no data of its
//! own, so what moves is its settings, in the family's `.plenty` file (`settings.json`, the same settings part
//! Camera's settings file carries). Bringing in takes that file or a plain Camera settings file, checked by the
//! same rules as an import.

use std::io::Cursor;

use camera::data;
use camera::settings::{Prefs, PHONE_ONLY};
use plenty_backup::everything::{self, Entry, Info, Part};

/// The file's name.
pub fn file_name(day: &str) -> String {
    format!("plenty-camera-everything-{day}.plenty")
}

/// The settings, as the family's Transfer file.
pub fn export(prefs: &Prefs, now: i64) -> Option<Vec<u8>> {
    let phone_only: Vec<String> = PHONE_ONLY.iter().map(|s| s.to_string()).collect();
    let settings =
        data::to_android_string(&data::settings_part(&prefs.map, &phone_only)).into_bytes();
    let parts = vec![Part::new(
        everything::SETTINGS,
        &[everything::SETTINGS],
        move || Ok(Entry::bytes("settings.json", settings)),
    )];
    let info = Info {
        app: data::APP_ID.into(),
        app_name: "Plenty Camera".into(),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        made: now,
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).ok()?;
    Some(out.into_inner())
}

/// Brings a Transfer file (or a Camera settings file) in: how many settings changed, or None if it isn't Camera's.
pub fn import(prefs: &mut Prefs, bytes: &[u8]) -> Option<usize> {
    let mut rest = Vec::new();
    if let Ok(Some(opened)) = everything::open(Cursor::new(bytes), &mut rest) {
        let part: serde_json::Value =
            serde_json::from_slice(opened.files.get("settings.json")?).ok()?;
        return data::import_settings_part(prefs, part.as_object()?).ok();
    }
    data::import(prefs, bytes).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use camera::settings::key;

    #[test]
    fn settings_go_across_and_come_back() {
        let mut from = Prefs::default();
        from.set_text(key::FLASH, "torch");
        from.set_text(key::LAST_VIDEO_MODE, "mute");
        from.set_on(key::GRID, true);
        let file = export(&from, 1_765_000_000_000).unwrap();
        assert_eq!(
            file_name("2026-12-16"),
            "plenty-camera-everything-2026-12-16.plenty"
        );
        let mut to = Prefs::default();
        let n = import(&mut to, &file).unwrap();
        assert!(n >= 3);
        assert_eq!(to.text(key::FLASH), "torch");
        assert_eq!(to.text(key::LAST_VIDEO_MODE), "mute");
        assert!(to.on(key::GRID));
        // a plain settings file comes in too; anything else is refused
        let plain = data::export(&from);
        assert!(import(&mut Prefs::default(), &plain).is_some());
        assert!(import(&mut Prefs::default(), b"not a file").is_none());
    }
}
