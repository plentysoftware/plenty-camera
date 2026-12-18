//! What Camera asks of the phone, as one trait: the shell on Android (`android.rs`), and a stand-in on the computer
//! so the screens build and their tests run there.

use std::path::{Path, PathBuf};

use plenty_shell::camera::{Event, Facts, Frame, Manual, Open};

/// A picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    /// A file to open, of this kind.
    Open(String),
    /// A file to make: its kind and the name offered.
    Create(String, String),
    /// A folder, kept across restarts.
    Folder,
    /// A photo, through Android's photo picker (Plenty Core 0.32.0: never the file picker for photos).
    Image,
}

/// The phone.
pub trait Phone: Send + Sync {
    /// The app's `files` folder.
    fn files(&self) -> Option<PathBuf>;
    /// The app's cache folder.
    fn cache(&self) -> Option<PathBuf>;
    /// Now (ms since 1970).
    fn now_ms(&self) -> i64;
    /// The phone's offset from UTC at `at` (ms).
    fn offset_ms(&self, at: i64) -> i64;
    /// The Android version.
    fn sdk(&self) -> i32;
    /// The SIM's, the network's and the phone's countries (for the shutter-sound law).
    fn countries(&self) -> Vec<String>;
    /// Is this app genuine? (About): Some(true) signed with the Plenty app key, Some(false) not, None unknown.
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Whether an app is installed.
    fn installed(&self, package: &str) -> bool;
    /// A line for the phone's log (ids and counts only).
    fn log(&self, line: &str);
    /// A short, firm vibration: a photo taken.
    fn click(&self);
    /// The action of the intent that opened Camera.
    fn opened_action(&self) -> Option<String>;

    /// What the cameras can do.
    fn facts(&self) -> Facts;
    /// Opens the camera under the screen.
    fn cam_open(&self, o: &Open);
    /// Moves the picture (physical pixels).
    fn cam_place(&self, x: i32, y: i32, w: i32, h: i32);
    /// Closes the camera.
    fn cam_close(&self);
    /// Takes a photo into `path`.
    fn take(&self, path: &str, flash: &str, mirror: bool, place: Option<(f64, f64)>);
    /// Starts filming.
    /// Starts filming, the sound from `mic` (the Microphone setting: auto, phone, usb, bluetooth).
    fn record(&self, name: &str, path: &str, sound: bool, mic: &str);
    /// The kinds of microphone connected now (builtin, wired, usb, bluetooth).
    fn mics(&self) -> Vec<String> {
        Vec::new()
    }
    /// Pauses filming.
    fn pause(&self);
    /// Carries on filming.
    fn resume(&self);
    /// Stops filming.
    fn stop(&self);
    /// The torch.
    fn torch(&self, on: bool);
    /// The photo's flash, given to the camera as soon as it's chosen.
    fn flash(&self, mode: &str);
    /// The zoom ratio.
    fn zoom(&self, ratio: f32);
    /// The zoom range.
    fn zoom_range(&self) -> (f32, f32);
    /// Focuses at a spot (0 to 1).
    fn focus(&self, x: f32, y: f32);
    /// Brightness's step.
    fn exposure(&self, index: i32);
    /// Brightness's range and step.
    fn exposure_range(&self) -> (i32, i32, f32);
    /// Pro's manual settings.
    fn manual(&self, m: &Manual);
    /// Faces found now.
    fn faces(&self) -> Option<(u32, Option<f32>)>;
    /// The next camera event.
    fn event(&self) -> Option<Event>;
    /// The newest grey frame.
    fn frame(&self) -> Option<Frame>;
    /// The phone maker's modes ("night", "portrait").
    fn own_modes(&self) -> Vec<String>;
    /// Starts or stops reading which way the phone points.
    fn sense(&self, on: bool);
    /// Which way the phone points (azimuth, pitch, roll).
    fn pointing(&self) -> Option<(f32, f32, f32)>;
    /// Saves a finished file into DCIM/Camera or the chosen folder: its address.
    fn save(&self, path: &str, name: &str, mime: &str, tree: &str) -> Option<String>;
    /// Whether a chosen folder is still ours.
    fn folder_ok(&self, tree: &str) -> bool;
    /// Makes a HEIC from a JPEG (Android 9 and later): false if it couldn't.
    fn heic(&self, from: &str, to: &str, quality: i32) -> bool;
    /// Saves a copy of a file into a shared folder such as `Documents/Scans`: where it went.
    fn save_to(&self, path: &str, name: &str, mime: &str, folder: &str) -> Option<String>;
    /// Copies a saved picture's bytes into `path`.
    fn copy_out(&self, uri: &str, path: &str) -> Option<u64>;
    /// Takes a saved picture out of the camera folder.
    fn delete(&self, uri: &str) -> bool;
    /// Answers the app that asked for a photo or video.
    fn answer(&self, path: &str, saved: &str);

    /// Whether the app has a permission.
    fn has(&self, permission: &str) -> bool;
    /// Asks for permissions.
    fn ask(&self, permissions: &[&str]);
    /// Opens a link (or a content address) in the app that shows it.
    fn open_link(&self, link: &str) -> bool;
    /// Copies text.
    fn copy(&self, text: &str);
    /// The share sheet with text.
    fn share_text(&self, text: &str);
    /// The share sheet with a file made in [`Phone::shared_path`].
    fn share_file(&self, path: &Path, mime: &str);
    /// Where a file to share goes.
    fn shared_path(&self, name: &str) -> Option<PathBuf>;
    /// A picker; `then` gets the address, or None when backed out (on Android's main thread).
    fn pick(&self, what: Pick, then: Box<dyn FnOnce(Option<String>) + Send>);
    /// Reads a picked file.
    fn read(&self, address: &str) -> Option<Vec<u8>>;
    /// Writes a picked file.
    fn write(&self, address: &str, bytes: &[u8]) -> bool;
    /// Speaks (framing help).
    fn speak(&self, words: &str);
    /// Keeps the screen out of screenshots.
    fn secure(&self, on: bool);
    /// Shows over the lock screen.
    fn over_lock(&self, on: bool);
    /// Hands the volume keys to Camera.
    fn volume_keys(&self, on: bool);
    /// The next volume key pressed (true: up).
    fn volume_key(&self) -> Option<bool>;
    /// One location fix, if allowed and on.
    fn location(&self) -> Option<(f64, f64)>;
    /// One of Android's own settings pages.
    fn open_system(&self, page: &str);
    /// The text reader's two models, from the APK's assets.
    fn ocr_models(&self) -> Option<(Vec<u8>, Vec<u8>)>;
    /// Android's fingerprint prompt (App lock): 1 yes, 0 no, -1 none on this phone.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>);
}

/// The stand-in on the computer: no camera, nothing saved.
#[derive(Debug, Default)]
pub struct Desk {
    /// Its files folder, if any.
    pub dir: Option<PathBuf>,
}

impl Phone for Desk {
    fn files(&self) -> Option<PathBuf> {
        self.dir.clone()
    }
    fn cache(&self) -> Option<PathBuf> {
        self.dir.clone()
    }
    fn now_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }
    fn offset_ms(&self, _at: i64) -> i64 {
        0
    }
    fn sdk(&self) -> i32 {
        36
    }
    fn countries(&self) -> Vec<String> {
        vec!["AU".into()]
    }
    fn installed(&self, _package: &str) -> bool {
        false
    }
    fn log(&self, _line: &str) {}
    fn click(&self) {}
    fn opened_action(&self) -> Option<String> {
        None
    }
    fn facts(&self) -> Facts {
        Facts::default()
    }
    fn cam_open(&self, _o: &Open) {}
    fn cam_place(&self, _x: i32, _y: i32, _w: i32, _h: i32) {}
    fn cam_close(&self) {}
    fn take(&self, _path: &str, _flash: &str, _mirror: bool, _place: Option<(f64, f64)>) {}
    fn record(&self, _name: &str, _path: &str, _sound: bool, _mic: &str) {}
    fn pause(&self) {}
    fn resume(&self) {}
    fn stop(&self) {}
    fn torch(&self, _on: bool) {}
    fn flash(&self, _mode: &str) {}
    fn zoom(&self, _ratio: f32) {}
    fn zoom_range(&self) -> (f32, f32) {
        (1.0, 1.0)
    }
    fn focus(&self, _x: f32, _y: f32) {}
    fn exposure(&self, _index: i32) {}
    fn exposure_range(&self) -> (i32, i32, f32) {
        (0, 0, 0.0)
    }
    fn manual(&self, _m: &Manual) {}
    fn faces(&self) -> Option<(u32, Option<f32>)> {
        None
    }
    fn event(&self) -> Option<Event> {
        None
    }
    fn frame(&self) -> Option<Frame> {
        None
    }
    fn own_modes(&self) -> Vec<String> {
        Vec::new()
    }
    fn sense(&self, _on: bool) {}
    fn pointing(&self) -> Option<(f32, f32, f32)> {
        None
    }
    fn save(&self, _path: &str, _name: &str, _mime: &str, _tree: &str) -> Option<String> {
        None
    }
    fn folder_ok(&self, _tree: &str) -> bool {
        false
    }
    fn heic(&self, _from: &str, _to: &str, _quality: i32) -> bool {
        false
    }
    fn save_to(&self, _path: &str, _name: &str, _mime: &str, _folder: &str) -> Option<String> {
        None
    }
    fn copy_out(&self, _uri: &str, _path: &str) -> Option<u64> {
        None
    }
    fn delete(&self, _uri: &str) -> bool {
        false
    }
    fn answer(&self, _path: &str, _saved: &str) {}
    fn has(&self, _permission: &str) -> bool {
        true
    }
    fn ask(&self, _permissions: &[&str]) {}
    fn open_link(&self, _link: &str) -> bool {
        false
    }
    fn copy(&self, _text: &str) {}
    fn share_text(&self, _text: &str) {}
    fn share_file(&self, _path: &Path, _mime: &str) {}
    fn shared_path(&self, _name: &str) -> Option<PathBuf> {
        None
    }
    fn pick(&self, _what: Pick, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    fn read(&self, _address: &str) -> Option<Vec<u8>> {
        None
    }
    fn write(&self, _address: &str, _bytes: &[u8]) -> bool {
        false
    }
    fn speak(&self, _words: &str) {}
    fn secure(&self, _on: bool) {}
    fn over_lock(&self, _on: bool) {}
    fn volume_keys(&self, _on: bool) {}
    fn volume_key(&self) -> Option<bool> {
        None
    }
    fn location(&self) -> Option<(f64, f64)> {
        None
    }
    fn open_system(&self, _page: &str) {}
    fn ocr_models(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        None
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
}
