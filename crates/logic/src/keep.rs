//! What Camera keeps on the phone: one small file in the app's own folder (`files/camera.json`), written whole each
//! time, holding the `Prefs` settings with their kinds (so an Int stays an Int and the export stays 0.3.3's), the
//! recycle bin's entries, and whether first open is done. On the first start after the update from 0.3.3, the old
//! app's files are read once ([`take_over`]) and left where they are, except Tesseract's copy of its model, which
//! nothing reads any more.

use std::collections::BTreeMap;
use std::path::Path;

use camera::data::{BinPhoto, BIN_KIND};
use camera::settings::Prefs;
use plenty_backup::settings::Setting;
use plenty_store::takeover::{self, BinEntry, Pref};
use serde_json::{json, Map, Value};

/// The file.
pub const FILE: &str = "camera.json";
/// Bin entries are kept this long.
pub const BIN_DAYS: i64 = 30;

/// Everything Camera keeps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    /// First open is done.
    pub first_done: bool,
    /// The shared settings file, Camera's settings and the shared ones together.
    pub prefs: Prefs,
    /// The recycle bin (kind `photo`).
    pub bin: Vec<BinEntry>,
    /// The chosen folder was found no longer ours, and that's been said once.
    pub folder_told: bool,
    /// The bin's 30 days have been explained.
    pub bin_told: bool,
}

/// A kept setting, typed.
pub fn typed(v: &Setting) -> Value {
    match v {
        Setting::Bool(b) => json!({"t": "b", "v": b}),
        Setting::Int(i) => json!({"t": "i", "v": i}),
        Setting::Long(l) => json!({"t": "l", "v": l}),
        Setting::Float(f) => json!({"t": "f", "v": f64::from(*f)}),
        Setting::Text(s) => json!({"t": "s", "v": s}),
        Setting::Texts(t) => json!({"t": "set", "v": t}),
    }
}

/// A kept setting back.
pub fn untyped(o: &Value) -> Option<Setting> {
    let v = o.get("v")?;
    Some(match o.get("t")?.as_str()? {
        "b" => Setting::Bool(v.as_bool()?),
        "i" => Setting::Int(i32::try_from(v.as_i64()?).ok()?),
        "l" => Setting::Long(v.as_i64()?),
        "f" => Setting::Float(v.as_f64()? as f32),
        "s" => Setting::Text(v.as_str()?.to_string()),
        "set" => Setting::Texts(
            v.as_array()?
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
        ),
        _ => return None,
    })
}

/// An Android setting as kept.
pub fn from_pref(p: &Pref) -> Setting {
    match p {
        Pref::Bool(b) => Setting::Bool(*b),
        Pref::Int(i) => Setting::Int(*i),
        Pref::Long(l) => Setting::Long(*l),
        Pref::Float(f) => Setting::Float(*f),
        Pref::Text(t) => Setting::Text(t.clone()),
        Pref::Texts(t) => Setting::Texts(t.clone()),
    }
}

fn bin_json(b: &BinEntry) -> Value {
    json!({"id": b.id, "kind": b.kind, "title": b.title, "detail": b.detail, "at": b.at, "data": b.data})
}

impl Kept {
    /// As the kept file's JSON.
    pub fn to_json(&self) -> Value {
        let prefs: Map<String, Value> = self
            .prefs
            .map
            .iter()
            .map(|(k, v)| (k.clone(), typed(v)))
            .collect();
        json!({
            "version": 1,
            "first_done": self.first_done,
            "folder_told": self.folder_told,
            "bin_told": self.bin_told,
            "Prefs": prefs,
            "bin": self.bin.iter().map(bin_json).collect::<Vec<_>>(),
        })
    }

    /// From the kept file's JSON.
    pub fn from_json(o: &Value) -> Kept {
        let mut map = BTreeMap::new();
        if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
            for (k, v) in p {
                if let Some(s) = untyped(v) {
                    map.insert(k.clone(), s);
                }
            }
        }
        let flag = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        Kept {
            first_done: flag("first_done"),
            folder_told: flag("folder_told"),
            bin_told: flag("bin_told"),
            prefs: Prefs { map },
            bin: o
                .get("bin")
                .map(|b| takeover::read_bin(&b.to_string()).unwrap_or_default())
                .unwrap_or_default(),
        }
    }

    /// The bin's photos, newest first, each with its entry.
    pub fn bin_photos(&self) -> Vec<(&BinEntry, BinPhoto)> {
        let mut v: Vec<(&BinEntry, BinPhoto)> = self
            .bin
            .iter()
            .filter(|e| e.kind == BIN_KIND)
            .filter_map(|e| BinPhoto::from_data(&e.data).map(|p| (e, p)))
            .collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.0.at));
        v
    }

    /// Drops bin entries older than 30 days; gives the files to delete.
    pub fn sweep_bin(&mut self, now_ms: i64) -> Vec<String> {
        let limit = BIN_DAYS * 24 * 60 * 60 * 1000;
        let (old, keep): (Vec<BinEntry>, Vec<BinEntry>) =
            self.bin.drain(..).partition(|e| now_ms - e.at > limit);
        self.bin = keep;
        old.iter()
            .filter_map(|e| BinPhoto::from_data(&e.data).map(|p| p.file))
            .collect()
    }
}

/// What the takeover found (counts only, for the log).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Settings taken.
    pub settings: usize,
    /// Bin photos taken.
    pub binned: usize,
    /// The old settings file couldn't be read.
    pub unreadable: bool,
}

/// Reads what's kept, or takes over from 0.3.3, or starts fresh. `files` is the app's `files` folder.
pub fn load(files: &Path) -> (Kept, Option<Report>) {
    if let Ok(text) = std::fs::read_to_string(files.join(FILE)) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if v.is_object() {
                return (Kept::from_json(&v), None);
            }
        }
    }
    match files.parent() {
        Some(app) => {
            let (k, r) = take_over(app);
            (k, Some(r))
        }
        None => (Kept::default(), None),
    }
}

/// The takeover of 0.3.3 (handover §9), from its private folder (`/data/data/org.plentysoftware.camera`): every key
/// in `Prefs` exactly as it was, and the bin's `photo` entries (their files stay in `files/bin_photos/`).
pub fn take_over(app_dir: &Path) -> (Kept, Report) {
    let left = takeover::read_left(app_dir, &[takeover::MAIN_PREFS]);
    let mut report = Report {
        unreadable: !left.unreadable.is_empty(),
        ..Report::default()
    };
    let Some(prefs) = left.prefs.get(takeover::MAIN_PREFS) else {
        return (Kept::default(), report);
    };
    let map: BTreeMap<String, Setting> = prefs
        .iter()
        .map(|(k, v)| (k.clone(), from_pref(v)))
        .collect();
    report.settings = map.len();
    let bin: Vec<BinEntry> = match &left.bin {
        Some(Ok(b)) => b.iter().filter(|e| e.kind == BIN_KIND).cloned().collect(),
        _ => vec![],
    };
    report.binned = bin.len();
    // Tesseract's copy of its model: the new text reader doesn't use it
    let _ = std::fs::remove_dir_all(app_dir.join("files").join("tess"));
    let kept = Kept {
        // someone who used 0.3.3 has seen its first open
        first_done: true,
        prefs: Prefs { map },
        bin,
        folder_told: false,
        bin_told: prefs.contains_key("plenty_bin_told"),
    };
    (kept, report)
}

/// Writes what's kept (a new file, then put in place, so a crash never leaves half a file).
pub fn save(files: &Path, k: &Kept) -> bool {
    let tmp = files.join(format!("{FILE}.tmp"));
    std::fs::write(&tmp, k.to_json().to_string()).is_ok()
        && std::fs::rename(&tmp, files.join(FILE)).is_ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use camera::settings::key;

    #[test]
    fn keeps_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept {
            first_done: true,
            ..Kept::default()
        };
        k.prefs.set_text(key::SHAPE, "4:3");
        k.prefs.map.insert("x_long".into(), Setting::Long(5));
        k.bin.push(BinEntry {
            id: "1".into(),
            kind: BIN_KIND.into(),
            title: "IMG_1.jpg".into(),
            detail: "2 MB".into(),
            at: 10,
            data: BinPhoto {
                file: "0f8c1c4e-2b1a-4c1e-9d6a-2e1f0b3c4d5e".into(),
                name: "IMG_1.jpg".into(),
                mime: "image/jpeg".into(),
            }
            .to_data(),
        });
        assert!(save(dir.path(), &k));
        let (back, report) = load(dir.path());
        assert_eq!(back, k);
        assert!(report.is_none());
        assert_eq!(back.bin_photos().len(), 1);
        let mut b = back.clone();
        assert_eq!(b.sweep_bin(10 + BIN_DAYS * 86_400_000 + 1).len(), 1);
        assert!(b.bin.is_empty());
    }
}
