20261215 · Plenty Camera Rust outline · 1.0.1

# Plenty Camera in Rust: the outline

**For:** Declan, and the helpers building Plenty Camera again on Plenty Core. **From:** the Camera helper (part A, on the laptop), 15 December 2026. **Built from:** the design handover 1.0.0 (14 Dec) and its 13 mock-ups, the family review answers, the rebuild playbook 1.0.0, today's app (0.3.3, `main` at `eb4e4ad`), and Plenty Core 0.19.0 (`daec657`).

**Version:** 0.21.0 (family answer 73), `VERSION_CODE` 6 (each processor's APK gets 61, 62, 63, all above 0.3.3's 5). The handover said 0.4.0; answer 73 replaces it.

## 1. What gets built, in two parts

**Part A (the laptop, this helper):**
1. This outline.
2. Branch `rust` in `plenty-camera`.
3. The engine (`crates/camera`) with tests: every setting and its rules, the takeover from 0.3.3 checked byte for byte, the export file both ways, file names, lens picking, what each code means and the link checks, the long-exposure, astro and time-lapse sums (with `x30` meaning ×30), Pro's values and words, processing levels and Never make me wait, the shutter-sound law, Light, stacking, burst sharpness and merge, dual exposure, panorama sums and joining, removing the place from a photo.
4. Plenty Core's pieces on `camera-core` (worktree `~/plenty/plenty-core-camera`), section 3.
5. `crates/logic` (the app's rules, tested without a phone), `crates/app` (every screen in Slint on plenty-ui) and `android/` (the manifest with today's names, and the stubs Android needs).
6. `build.yml` and `release.yml`, with GitHub's Build green.

**Part B (the Pixel, another helper):** the live picture under the screen first (section 2), then every screen against the mock-ups, the shutter time against 0.3.3, the takeover test, the lock-screen test, screenshots, STATUS, REWRITE, the release note, the card and the log. The main session releases Core and the app.

## 2. The camera itself: how the Rust app drives it

Declan's yes (handover §2): the camera lives in the shell, in Java on CameraX, and hands straight to Rust. It goes into **Plenty Core's shell as its own small Android library** (`crates/plenty-shell/android-camera`, Java), so only apps that use the camera carry CameraX, and Wallet, Plants, Warranty, Budget and Files can use the same live view later (handover §12 #3). Camera has no Java of its own except the one-line stubs that keep today's class names.

**The live picture.** The screen is Rust (Slint drawing into Android's `NativeActivity` window). The live picture is a CameraX `PreviewView` (a `SurfaceView`) placed **under** that window at the viewfinder's place. The Rust screen is see-through there (plenty-ui's window gets a `see-through` switch), so the bars, lens buttons, focus ring, chips and the action card draw over the picture. The picture never passes through Rust (handover §8: the shutter is instant). Touches all reach Rust first (tap to focus, pinch, swipes), which tells the shell.

**Photos.** Rust asks; the shell's `ImageCapture` takes it into the app's cache, then:
- **None**, Ultra HDR, or too big for Light: the shell saves the camera's file as it is (no Rust in the way).
- **Light / Medium**: Rust decodes, tidies (colour, contrast, a gentle sharpen), copies the photo details across, and writes the JPEG; the shell moves it into DCIM/Camera (or the chosen folder) through MediaStore, written whole before it shows.
- RAW (`DngCreator`), HEIC (`HeifWriter`) and Ultra HDR are the shell's, as Android alone can make them.

**Video.** 0.3.3 records video (CameraX `Recorder`, 4K/1080p/720p, 30/60, 10-bit HDR, pause), slow motion (Camera2 high-speed, then slowed to 30 a second) and time-lapse (MediaCodec and MediaMuxer). The shell keeps all of that; Rust says when to start, pause, carry on and stop, and gets the saved file back.

**Frames for Rust.** Only where Rust has to look at the picture: Scan (codes, pages, text), the palm timer and framing help's level. CameraX's analysis stream hands Rust a small grey copy (the brightness plane, at most 1280 px long, the newest only, a few a second). The preview itself is never copied.

**What's harder than today, honestly:**
- **The see-through window is new.** No Plenty app has drawn Rust over a live picture yet. It needs the window to be translucent and Slint to clear to transparent; if some phones won't composite it, the fallback is the picture on top in its own box with the controls around it, not over it (worse than the mock-ups). Part B checks this first.
- **Two screens at once aren't possible** (one Slint per process). The lock-screen camera is the same screen in its locked form (an alias of the one activity, shown over the lock screen), not a second activity as today.
- **Picture work in Rust is slower to write and needs speed flags.** Today's Light uses Android's `Bitmap` and `ColorMatrix` (fast, in C). In Rust the decode, maths and encode are ours (the `image` crate), built for speed (opt-level 3 for the picture crates, as for the text reader). It runs after the shutter, so the shutter isn't slower, but the badge may count higher for longer on a 50 MP phone.
- **CameraX without a Lifecycle activity.** `NativeActivity` isn't a lifecycle owner; the shell keeps its own and follows the activity's start and stop.
- **More round trips.** Every tap goes Rust to Java through JNI. Each is microseconds, but the shell keeps a small queue of what happened (photo saved, recording time, frame ready, faces) that Rust reads on a timer, as the other shell pieces do.

## 3. Plenty Core first (on `camera-core`)

Checked against Core 0.19.0 before adding anything:

| Piece | Core today | What Camera adds |
|---|---|---|
| Live camera view, photo, video, torch, zoom, focus, Pro, frames (§12 #3) | Only the separate QR scanner screen (zxing-android-embedded) and the phone's camera app for one photo | `plenty-shell` `camera` (Rust) and `android-camera` (Java, CameraX 1.5.1): `open`, `place` (where the picture goes), `close`, `take`, `record`/`pause`/`resume`/`stop`, `torch`, `zoom`, `focus_at`, `exposure`, `manual` (ISO, shutter, focus, white balance), `facts` (what the phone can do, as JSON), `frame` (the newest grey frame), `events`, `save` (MediaStore, written whole), `faces` |
| See-through window | `PlentyWindow` is always opaque | `PlentyWindow.see-through` |
| Quick panel (§12 #1) | None | `QuickPanel` (title, ✕, chip rows, switch rows, a link; at most two thirds high, scrolls; closes on ✕, Back, a tap above) and `plenty_ui::quick` |
| Action card (§12 #2) | None | `ActionCard` (kind in the accent, big line, small line, warning box, one filled main button or all outlined, ✕) and `plenty_ui::action_card` |
| Reading codes in a picture | Wallet reads them in its own crate with `rxing` 0.9 | `plenty-codes` (new crate, `rxing`, Apache-2.0, pure Rust): `find_luma` (a frame) and `find_argb` (a picture), every format today's zxing-cpp reads. Wallet can move to it later (on the Plenty Core list) |
| Reading text | `plenty-ocr` (ocrs, 0.19.0) | Nothing: Camera uses it, replacing Tesseract (no C++ wrapped) |
| PDF from pages | `plenty-pdf` and `plenty_ui::scan` (find, straighten, clean, finish) | Nothing: Camera's Documents uses them |
| Widget style only with a widget (§12 #4) | Make it yours always shows it when widgets are listed | `App.widget_style` (false for Camera) |
| Bottom bar pill (§12 #5) | Done in 0.11.0 | Nothing |
| Bin takeover of kind `photo` (§12 #6) | `takeover::read_bin` reads every kind | Nothing; Camera keeps `photo` entries and their files in `files/bin_photos/` where they are |
| Speech (§12 #7) | `speech` (Clock, 0.12.0) | Nothing |

**The sample's screen:** "Camera pieces", screen **28** (main has up to 24, Plants 25 and 26, Voice Recorder 27): the quick panel, the action card with and without a warning, and a made-up QR code read back by `plenty-codes`.

## 4. Crates and why

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Codes | `rxing` 0.9 (in `plenty-codes`) | Apache-2.0 | Pure Rust, Wallet's choice already. QR, Micro QR is not in rxing (rare; held, §8), EAN-8/13, UPC-A/E, Code 128/39/93, ITF, Codabar, Data Matrix, PDF417, Aztec |
| Text | `ocrs` + `rten` (Core's `plenty-ocr`) | MIT or Apache-2.0 | Replaces Tesseract; no C++. Models fetched in CI, pinned by SHA-256 |
| PDF | `pdf-writer` (Core's `plenty-pdf`) | MIT or Apache-2.0 | One page per picture, A4-proportioned |
| Pictures | `image` 0.25 (already in every app through Slint and plenty-ui) | MIT or Apache-2.0 | Decode, encode JPEG, resize; Light, stacking, panorama, dual exposure and burst sharpness are our own maths |
| Photo details | our own small EXIF reader in the engine | — | Copies the details across and clears the GPS block; no crate needed (tested against made-up EXIF) |
| Palm model | `rten` (already there for text) | MIT or Apache-2.0 | Held: no hand-finding model is chosen yet (§8) |
| JSON | `serde_json` | MIT or Apache-2.0 | Already in Core |

## 5. The takeover (handover §9)

- `shared_prefs/Prefs.xml`: every `plenty_camera_*` key (the 46 today, including the six with no use yet) and the shared Plenty settings, read once with Core's `takeover::read_prefs`, checked by the same rules a settings file passes, kept in `camera.json`. The old file is only read.
- **Byte for byte:** the settings file the new app exports from a 0.3.3 phone is exactly what 0.3.3 would export (the same keys, kinds, order and Android's `JSONObject` spacing and escapes), except the two keys 0.3.3 wrongly lets out (`plenty_camera_save_folder`, `plenty_camera_models_checked`, now this phone's own: handover §15 bug 5). A test holds both files.
- The bin's `photo` entries (`{"file","name","mime"}`) and their files in `files/bin_photos/`: kept where they are; Bring it back saves the same bytes into the camera folder.
- The chosen folder's permission stays with Android (same app ID); checked on first open, else DCIM/Camera with a one-time note.
- Tesseract's copy in app storage (`files/tessdata`) is deleted on first start (nothing reads it now).

## 6. Order and time (helper hours)

| Step | What | Time |
|---|---|---|
| A1 | Outline | done |
| A2 | Engine and tests | 3 |
| A3 | Core pieces (shell camera, see-through, quick panel, action card, codes, widget style, sample screen 28) | 3 |
| A4 | Logic, app screens, Android | 4 |
| A5 | Workflows, green Build | 1 |
| B | The Pixel: live view, every screen, fixes, shutter numbers, takeover and lock-screen tests, screenshots, documents | 6 to 10 |
| Later | The three new features beyond what part A wires up (palm model), Heavy | separate |

## 6a. Part A as built (1.0.1, 15 December 2026)

Done and green on GitHub (`rust`, run 49543009404 and after). What this first cut can't do yet is hidden, never greyed, and held with a suggestion in the repo's `docs/STATUS.md`: Slow motion and Time-lapse (need Camera2 high-speed and an encoder in the shell), RAW and HEIC (DngCreator, HeifWriter), Palm (a model), App lock and Transfer between devices (wiring, as Calculator's), PDFs into Documents/Scans (they go out through the share sheet for now). The sample's Camera pieces are screen 28.

## 7. Decisions made for Declan (15 December 2026)

- **0.21.0, not 0.4.0** (answer 73).
- **The camera bridge is Java in Plenty Core's shell** (a separate Android library), not Kotlin in the app: the family's shell is Java, and other apps scan too. CameraX 1.5.1 as today.
- **The lock-screen camera is an alias of the one screen** (one Slint per process), shown over the lock screen; it keeps today's name `SecureCameraActivity` so the phone's double-press still finds it.
- **Text reading is ocrs** (Core's), not Tesseract: no C++ wrapped, shared with Recipes and Budget.
- **Codes are rxing in a new Core crate**, read from frames the shell hands over. Live Codes reads about four frames a second.
- **Photo details are our own small EXIF code** rather than `little_exif`: it only needs to copy the block and clear GPS.
- **Palm is hidden until its model is in** ("Hide what this version can't do"); a stored `palm` timer reads as 3 s.
- **Heavy stays hidden**; a stored `heavy` is used as Medium (handover §4 #23).

## 8. Held, with suggestions

| Held | Suggestion (built as suggested) |
|---|---|
| The palm model: no Apache-2.0 hand finder in ONNX is in hand, and none may be downloaded at run time | Convert MediaPipe's palm detector (Apache-2.0) to ONNX in CI, pinned by SHA-256, a few MB, built into the APK. Until then Palm is hidden |
| Micro QR codes: zxing-cpp read them, rxing doesn't | Leave out; they're rare on anything people scan. Say so in the release note only if Declan wants |
| The thumbnail: Just taken or Gallery (handover §15) | Just taken, as designed |
| Spoken framing help's faces need Camera2's face statistics through CameraX interop | Built in the shell's `faces`; checked on the Pixel in part B |
| Wallet's own copy of rxing | Move Wallet onto `plenty-codes` at its next update (Plenty Core list) |

## 9. For the Plenty Connect chat

The handover's §12 list stands (Standard §5.1 Flash/Timer icons and the shutter's colours, §17 the camera shell exception, §19.6 the three new features, §8 Backups hidden, §18 "Built on", `apps.py` features at release). Add: Camera's text reading moves from Tesseract to ocrs, and its codes from zxing-cpp to rxing.
