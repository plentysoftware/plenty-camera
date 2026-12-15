//! Camera's settings file both ways, and the takeover of 0.3.3 (handover §9).
//!
//! - **Export:** `plenty-camera-YYYY-MM-DD-HHmm.json`, `{"app":"camera","version":1,"settings":{…}}`, written exactly
//!   as 0.3.3 wrote it: Android's `JSONObject.toString(2)` (two-space steps, `": "`, `\/` for a slash), the settings
//!   part as the Kotlin `PlentySettingsFile.toJson` (`plenty_settings`, the app ID, then `Prefs` with its keys sorted,
//!   leaving out secrets and this phone's own). So a 0.3.3 phone's settings, taken over and exported again, give the
//!   same bytes 0.3.3 would have written (`tests/takeover.rs`).
//! - **Import:** 1 MB at most, Camera's own files only, every value checked by the same rules as 0.3.3 (Plenty
//!   Core's `plenty_backup::settings::accept`). 0.3.3 reads the new files too (new values such as `dual` it ignores).

use std::collections::BTreeMap;

use plenty_backup::settings::{accept, is_secret, is_this_phone_only_for, Setting, Value};
use serde_json::Value as Json;

use crate::settings::{rules, Prefs, PHONE_ONLY};

/// The most an import file may be.
pub const MAX_IMPORT: usize = 1024 * 1024;
/// The app ID written into the settings part.
pub const APP_ID: &str = "org.plentysoftware.camera";

/// A JSON value kept in the order it's put in, as Android's `JSONObject` keeps it.
#[derive(Debug, Clone, PartialEq)]
pub enum AJson {
    /// An object, keys in the order put.
    Object(Vec<(String, AJson)>),
    /// A list.
    Array(Vec<AJson>),
    /// Text.
    Text(String),
    /// A whole number (`Integer` or `Long`).
    Whole(i64),
    /// A `Float` (written as Java writes its `double` value).
    Float(f32),
    /// true or false.
    Bool(bool),
}

/// Text as Android's `JSONStringer` quotes it (`"`, `\`, `/` escaped; \t \b \n \r \f; other controls as \u00xx).
fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' | '/' => {
                out.push('\\');
                out.push(c);
            }
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) <= 0x1F => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A float as Android's `JSONObject.numberToString` writes it: the `double` value, whole numbers without a point.
fn float_text(f: f32) -> String {
    let d = f64::from(f);
    if d.fract() == 0.0 && d.abs() < 9.0e15 {
        format!("{}", d as i64)
    } else {
        format!("{d}")
    }
}

fn newline(out: &mut String, depth: usize, indent: usize) {
    out.push('\n');
    for _ in 0..depth * indent {
        out.push(' ');
    }
}

fn write(out: &mut String, v: &AJson, depth: usize, indent: usize) {
    match v {
        AJson::Object(list) => {
            out.push('{');
            for (i, (k, x)) in list.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, depth + 1, indent);
                quote(out, k);
                out.push_str(": ");
                write(out, x, depth + 1, indent);
            }
            if !list.is_empty() {
                newline(out, depth, indent);
            }
            out.push('}');
        }
        AJson::Array(list) => {
            out.push('[');
            for (i, x) in list.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, depth + 1, indent);
                write(out, x, depth + 1, indent);
            }
            if !list.is_empty() {
                newline(out, depth, indent);
            }
            out.push(']');
        }
        AJson::Text(s) => quote(out, s),
        AJson::Whole(n) => out.push_str(&n.to_string()),
        AJson::Float(f) => out.push_str(&float_text(*f)),
        AJson::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
    }
}

/// Android's `JSONObject.toString(2)`.
pub fn to_android_string(v: &AJson) -> String {
    let mut out = String::new();
    write(&mut out, v, 0, 2);
    out
}

fn setting_json(v: &Setting) -> AJson {
    match v {
        Setting::Bool(b) => AJson::Bool(*b),
        Setting::Int(i) => AJson::Whole(i64::from(*i)),
        Setting::Long(l) => AJson::Whole(*l),
        Setting::Float(f) => AJson::Float(*f),
        Setting::Text(t) => AJson::Text(t.clone()),
        Setting::Texts(t) => {
            let mut s = t.clone();
            s.sort();
            AJson::Array(s.into_iter().map(AJson::Text).collect())
        }
    }
}

/// Which keys a settings file leaves out: secrets and this phone's own. `phone_only` is the app's own list
/// (0.3.3 had none, so its folder went out; the rewrite has [`PHONE_ONLY`]).
pub fn leaves_out(k: &str, phone_only: &[String]) -> bool {
    is_secret(k) || is_this_phone_only_for(k, phone_only)
}

/// The settings part (the Kotlin `PlentySettingsFile.toJson`) for one `Prefs`.
pub fn settings_part(prefs: &BTreeMap<String, Setting>, phone_only: &[String]) -> AJson {
    let mut sorted: Vec<(&String, &Setting)> = prefs.iter().collect();
    // Kotlin's toSortedMap: by UTF-16 units, the same as bytes for the keys settings have
    sorted.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
    let inner = sorted
        .into_iter()
        .filter(|(k, _)| !leaves_out(k, phone_only))
        .map(|(k, v)| (k.clone(), setting_json(v)))
        .collect();
    AJson::Object(vec![
        ("plenty_settings".into(), AJson::Whole(1)),
        ("app".into(), AJson::Text(APP_ID.into())),
        ("Prefs".into(), AJson::Object(inner)),
    ])
}

/// The export file's bytes.
pub fn export(prefs: &Prefs) -> Vec<u8> {
    let phone_only: Vec<String> = PHONE_ONLY.iter().map(|s| s.to_string()).collect();
    export_with(&prefs.map, &phone_only)
}

/// The export file's bytes with a given phone-only list (0.3.3's was empty).
pub fn export_with(prefs: &BTreeMap<String, Setting>, phone_only: &[String]) -> Vec<u8> {
    let root = AJson::Object(vec![
        ("app".into(), AJson::Text("camera".into())),
        ("version".into(), AJson::Whole(1)),
        ("settings".into(), settings_part(prefs, phone_only)),
    ]);
    to_android_string(&root).into_bytes()
}

/// The export file's name: `plenty-camera-2026-12-15-1030.json`.
pub fn export_name(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> String {
    format!("plenty-camera-{year:04}-{month:02}-{day:02}-{hour:02}{minute:02}.json")
}

/// Why an import was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportProblem {
    /// "That isn't a Plenty Camera settings file."
    NotCamera,
}

/// A value from a plain settings file, as the Kotlin `plainValue` reads it.
fn plain_value(v: &Json) -> Option<Value> {
    match v {
        Json::Bool(b) => Some(Value::Bool(*b)),
        Json::Number(n) => n
            .as_i64()
            .map(Value::Whole)
            .or_else(|| n.as_f64().map(Value::Decimal)),
        Json::String(s) => Some(Value::Text(s.clone())),
        Json::Array(a) => {
            let mut out: Vec<String> = Vec::new();
            for x in a {
                let s = x.as_str()?.to_string();
                if !out.contains(&s) {
                    out.push(s);
                }
            }
            Some(Value::Texts(out))
        }
        _ => None,
    }
}

/// Brings in a settings file: how many settings were changed ("Brought in 34 settings."), or why not.
pub fn import(prefs: &mut Prefs, bytes: &[u8]) -> Result<usize, ImportProblem> {
    if bytes.len() > MAX_IMPORT {
        return Err(ImportProblem::NotCamera);
    }
    let v: Json = serde_json::from_slice(bytes).map_err(|_| ImportProblem::NotCamera)?;
    if v.get("app").and_then(Json::as_str) != Some("camera") {
        return Err(ImportProblem::NotCamera);
    }
    let s = v
        .get("settings")
        .and_then(Json::as_object)
        .ok_or(ImportProblem::NotCamera)?;
    import_settings_part(prefs, s)
}

/// The settings part of a file (also Transfer between devices' settings): changed count, or not a settings file.
pub fn import_settings_part(
    prefs: &mut Prefs,
    s: &serde_json::Map<String, Json>,
) -> Result<usize, ImportProblem> {
    let version = s.get("plenty_settings").and_then(Json::as_i64).unwrap_or(0);
    if version != 1 {
        return Err(ImportProblem::NotCamera);
    }
    let Some(values) = s.get("Prefs").and_then(Json::as_object) else {
        return Ok(0);
    };
    let incoming: Vec<(String, Value)> = values
        .iter()
        .filter_map(|(k, v)| plain_value(v).map(|x| (k.clone(), x)))
        .collect();
    // the family's rules, then Camera's ranges for its whole numbers (handover §9)
    let taken: Vec<(String, Setting)> = accept(&prefs.map, &incoming, &rules())
        .into_iter()
        .filter(|(k, v)| match v {
            Setting::Int(i) => crate::settings::int_allowed(k, *i).unwrap_or(true),
            _ => true,
        })
        .collect();
    let n = taken.len();
    for (k, v) in taken {
        prefs.map.insert(k, v);
    }
    Ok(n)
}

/// One deleted photo in the bin (0.3.3's `Trash`: kind `photo`, data `{"file","name","mime"}`, the bytes in
/// `files/bin_photos/<file>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinPhoto {
    /// The file's id in `bin_photos` (a UUID).
    pub file: String,
    /// The name it had ("IMG_20261214_103000.jpg").
    pub name: String,
    /// Its type ("image/jpeg").
    pub mime: String,
}

/// The bin's kind for Camera's photos.
pub const BIN_KIND: &str = "photo";
/// The folder in the app's `files` holding the bin's photos.
pub const BIN_DIR: &str = "bin_photos";
/// The biggest photo the bin keeps (0.3.3's 512 MB).
pub const BIN_MAX_BYTES: u64 = 512 * 1024 * 1024;

impl BinPhoto {
    /// Reads a bin entry's data, as 0.3.3's `restore` does: the file id must be a UUID; the name is made safe
    /// (`IMG_restored.jpg` if blank); a missing type is worked out from the name.
    pub fn from_data(data: &str) -> Option<BinPhoto> {
        let o: Json = serde_json::from_str(data).ok()?;
        let file = o.get("file")?.as_str()?.to_string();
        if file.len() != 36 || !file.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return None;
        }
        let raw = o.get("name").and_then(Json::as_str).unwrap_or("").trim();
        let name: String = if raw.is_empty() {
            "IMG_restored.jpg".into()
        } else {
            raw.chars()
                .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
                .collect()
        };
        let mime = match o.get("mime").and_then(Json::as_str) {
            Some(m) if !m.trim().is_empty() => m.to_string(),
            _ => crate::names::mime_for(name.rsplit('.').next().unwrap_or("jpg")).to_string(),
        };
        Some(BinPhoto { file, name, mime })
    }

    /// The entry's data, as 0.3.3 wrote it.
    pub fn to_data(&self) -> String {
        format!(
            "{{\"file\":{},\"name\":{},\"mime\":{}}}",
            Json::String(self.file.clone()),
            Json::String(self.name.clone()),
            Json::String(self.mime.clone())
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::settings::key;

    #[test]
    fn writes_as_android_does() {
        let v = AJson::Object(vec![
            ("a".into(), AJson::Text("x/y \"q\"\n".into())),
            ("e".into(), AJson::Object(vec![])),
            (
                "l".into(),
                AJson::Array(vec![AJson::Whole(1), AJson::Bool(true)]),
            ),
            ("f".into(), AJson::Float(2.0)),
        ]);
        assert_eq!(
            to_android_string(&v),
            "{\n  \"a\": \"x\\/y \\\"q\\\"\\n\",\n  \"e\": {},\n  \"l\": [\n    1,\n    true\n  ],\n  \"f\": 2\n}"
        );
    }

    #[test]
    fn export_then_import_round_trip() {
        let mut p = Prefs::default();
        p.set_text(key::SHAPE, "1:1");
        p.set_text(key::SAVE_FOLDER, "content://x/tree/y");
        p.set_on(key::GRID, true);
        let bytes = export(&p);
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.starts_with("{\n  \"app\": \"camera\",\n  \"version\": 1,"));
        // this phone's own folder never goes out
        assert!(!text.contains("save_folder"));
        let mut q = Prefs::default();
        assert_eq!(import(&mut q, &bytes), Ok(2));
        assert_eq!(q.text(key::SHAPE), "1:1");
        assert!(q.on(key::GRID));
    }

    #[test]
    fn import_checks_everything() {
        let mut p = Prefs::default();
        assert_eq!(import(&mut p, b"not json"), Err(ImportProblem::NotCamera));
        assert_eq!(
            import(&mut p, br#"{"app":"notes","settings":{}}"#),
            Err(ImportProblem::NotCamera)
        );
        assert_eq!(
            import(&mut p, &vec![b' '; MAX_IMPORT + 1]),
            Err(ImportProblem::NotCamera)
        );
        let f = br#"{"app":"camera","version":1,"settings":{"plenty_settings":1,"Prefs":{
            "plenty_camera_shape":"3:2","plenty_camera_timer":"palm","plenty_camera_photo_quality":9,
            "plenty_camera_video_fps":60,"plenty_camera_save_folder":"content://evil","plenty_camera_volume_keys":"zoom",
            "plenty_camera_last_photo_mode":"dual","plenty_camera_grid":"yes","someone_elses":true,"font_size":7}}}"#;
        // timer, fps, last mode and the shared font size come in (clamped); the rest is refused
        assert_eq!(import(&mut p, f), Ok(4));
        assert_eq!(p.text(key::TIMER), "palm");
        assert_eq!(p.int(key::VIDEO_FPS), 60);
        assert_eq!(p.text(key::SAVE_FOLDER), "");
        // "volume_keys" reads as a secret to the family's rules, as in 0.3.3: never in a file
        assert_eq!(p.text(key::VOLUME_KEYS), "shutter");
        assert_eq!(p.map.get("font_size"), Some(&Setting::Int(3)));
        assert_eq!(p.int(key::PHOTO_QUALITY), 2);
    }

    #[test]
    fn bin_entries() {
        let b = BinPhoto::from_data(
            r#"{"file":"0f8c1c4e-2b1a-4c1e-9d6a-2e1f0b3c4d5e","name":"IMG_1/2.jpg","mime":""}"#,
        )
        .unwrap();
        assert_eq!(b.name, "IMG_1_2.jpg");
        assert_eq!(b.mime, "image/jpeg");
        assert_eq!(BinPhoto::from_data(&b.to_data()), Some(b));
        assert_eq!(
            BinPhoto::from_data(r#"{"file":"../../etc","name":"x"}"#),
            None
        );
        assert_eq!(
            export_name(2026, 12, 5, 9, 3),
            "plenty-camera-2026-12-05-0903.json"
        );
    }
}
