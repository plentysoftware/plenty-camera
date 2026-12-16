//! The takeover of 0.3.3, byte for byte (handover §9): a `Prefs.xml` as 0.3.3 writes it (every Camera key changed
//! from its default, the shared settings, Fossify's counters, App lock's secrets) and a bin with two photos. After
//! the takeover, the settings file the new app exports is exactly what 0.3.3 would have exported from that phone
//! (`export-0.3.3.json`, written from the XML by Android's own rules, not by the Rust writer), except the folder and
//! the models' check, which are now this phone's own (`export-0.21.0.json`). The bin's photos are kept with their
//! files untouched.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::fs;

use camera::data::{export, export_with, import, BinPhoto};
use camera::settings::{key, Prefs};
use camera_logic::keep::{load, save};
use plenty_backup::settings::Setting;

const PREFS: &str = include_str!("vectors/Prefs-0.3.3.xml");
const EXPORT_033: &str = include_str!("vectors/export-0.3.3.json");
const EXPORT_0210: &str = include_str!("vectors/export-0.21.0.json");

const PHOTO_A: &str = "0f8c1c4e-2b1a-4c1e-9d6a-2e1f0b3c4d5e";
const PHOTO_B: &str = "7a1d2c3b-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

fn old_phone() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    fs::create_dir_all(app.join("shared_prefs")).unwrap();
    fs::create_dir_all(app.join("files/bin_photos")).unwrap();
    fs::create_dir_all(app.join("files/tess/tessdata")).unwrap();
    fs::write(app.join("shared_prefs/Prefs.xml"), PREFS).unwrap();
    fs::write(app.join("files/tess/tessdata/eng.traineddata"), b"model").unwrap();
    fs::write(
        app.join(format!("files/bin_photos/{PHOTO_A}")),
        [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9],
    )
    .unwrap();
    fs::write(
        app.join(format!("files/bin_photos/{PHOTO_B}")),
        [0xFF, 0xD8, 9, 9, 0xFF, 0xD9],
    )
    .unwrap();
    let bin = format!(
        r#"[{{"id":"a1","kind":"photo","title":"IMG_20261214_103000.jpg","detail":"3.1 MB","at":1765700000000,"data":"{{\"file\":\"{PHOTO_A}\",\"name\":\"IMG_20261214_103000.jpg\",\"mime\":\"image/jpeg\"}}"}},
            {{"id":"b2","kind":"photo","title":"IMG_20261214_103005_BURST001_COVER.jpg","detail":"2.9 MB","at":1765700005000,"data":"{{\"file\":\"{PHOTO_B}\",\"name\":\"IMG_20261214_103005_BURST001_COVER.jpg\",\"mime\":\"image/jpeg\"}}"}},
            {{"id":"c3","kind":"note","title":"someone else's","at":1}}]"#
    );
    fs::write(app.join("files/plenty_recycle_bin.json"), bin).unwrap();
    dir
}

#[test]
fn every_setting_comes_across_byte_for_byte() {
    let dir = old_phone();
    let files = dir.path().join("files");
    let (k, report) = load(&files);
    let report = report.unwrap();
    assert!(k.first_done && !report.unreadable);
    assert_eq!(report.settings, 65);
    // what 0.3.3 would have exported (it let the folder and the models' check out)
    let as_033 = String::from_utf8(export_with(&k.prefs.map, &[])).unwrap();
    assert_eq!(as_033, EXPORT_033);
    // what the new app exports: the same, without this phone's own two
    let now = String::from_utf8(export(&k.prefs)).unwrap();
    assert_eq!(now, EXPORT_0210);
    // kinds kept exactly
    assert_eq!(
        k.prefs.map.get(key::MODELS_CHECKED),
        Some(&Setting::Long(1_765_756_800_000))
    );
    assert_eq!(
        k.prefs.map.get("unlock_timeout_duration_ms"),
        Some(&Setting::Long(30_000))
    );
    assert_eq!(k.prefs.int(key::PHOTO_QUALITY), 3);
    assert_eq!(k.prefs.text(key::TIMELAPSE), "x30");
    assert_eq!(
        k.prefs.text(key::SAVE_FOLDER),
        "content://com.android.externalstorage.documents/tree/primary%3ADCIM%2FHoliday & more"
    );
    // and every one of Camera's 46 keys from 0.3.3 is there with 0.3.3's value (0.21.1's new vibrate switch isn't)
    for (key, _) in camera::settings::defaults() {
        if key == key::SHUTTER_VIBRATE {
            assert!(!k.prefs.map.contains_key(key));
            continue;
        }
        assert!(k.prefs.map.contains_key(key), "{key} missing");
    }
}

#[test]
fn the_bin_comes_across_with_its_photos_whole() {
    let dir = old_phone();
    let files = dir.path().join("files");
    let (k, _) = load(&files);
    assert_eq!(k.bin.len(), 2);
    let photos = k.bin_photos();
    assert_eq!(photos[0].1.name, "IMG_20261214_103005_BURST001_COVER.jpg");
    assert_eq!(
        photos[1].1,
        BinPhoto {
            file: PHOTO_A.into(),
            name: "IMG_20261214_103000.jpg".into(),
            mime: "image/jpeg".into()
        }
    );
    // the bytes stay where they were, untouched, ready to be brought back
    assert_eq!(
        fs::read(files.join("bin_photos").join(PHOTO_A)).unwrap(),
        [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9]
    );
    // the old files are left; Tesseract's copy is gone
    assert!(dir.path().join("shared_prefs/Prefs.xml").exists());
    assert!(files.join("plenty_recycle_bin.json").exists());
    assert!(!files.join("tess").exists());
}

#[test]
fn kept_then_read_again_exports_the_same() {
    let dir = old_phone();
    let files = dir.path().join("files");
    let (k, _) = load(&files);
    assert!(save(&files, &k));
    let (again, report) = load(&files);
    assert!(report.is_none());
    assert_eq!(export(&again.prefs), export(&k.prefs));
}

#[test]
fn old_files_import_and_new_files_suit_0_3_3() {
    // 0.3.3's file brings in everything a file may set (Camera's own and the shared ones)
    let mut fresh = Prefs::default();
    let n = import(&mut fresh, EXPORT_033.as_bytes()).unwrap();
    assert!(n >= 40, "{n}");
    assert_eq!(fresh.text(key::SHAPE), "16:9");
    assert_eq!(fresh.text(key::SAVE_FOLDER), "");
    // a new file holds only keys and words 0.3.3 knows, apart from the new `dual` (which 0.3.3 ignores)
    let mut p = Prefs::default();
    p.set_text(key::LAST_PHOTO_MODE, "dual");
    let v: serde_json::Value = serde_json::from_slice(&export(&p)).unwrap();
    assert_eq!(v["app"], "camera");
    assert_eq!(v["settings"]["Prefs"][key::LAST_PHOTO_MODE], "dual");
}
