# Plenty Camera status

**Released:** 0.3.3 (beta, Kotlin). **On `rust`:** 0.21.0 (Rust on Plenty Core `camera-core`), part A done 15 Dec 2026; part B (the Pixel) next. Outline: inbox `4-Apps/Camera/20261215 Plenty Camera Rust outline 1.0.1.md`.

## Part A (15 Dec)
- Engine `crates/camera` (34 tests) and logic `crates/logic` (16 tests, the takeover byte for byte against 0.3.3's export), app `crates/app`, `android/`, Build and Release for the Rust app; Build green (run 49548453920 at fc12f44).
- Plenty Core `camera-core`: the camera in the shell (`android-camera`, CameraX 1.5.1), see-through window, quick panel, action card, `plenty-codes` (rxing), Widget style only with a widget, sample screen 28.

## Decisions made for Declan
- 15 Dec: 0.21.0, not 0.4.0 (family answer 73); VERSION_CODE 6 (APKs 61 to 63).
- 15 Dec: the camera bridge is Java in Plenty Core's shell (its own library), not Kotlin in the app: the family's shell is Java and other apps scan too.
- 15 Dec: the lock-screen camera is an alias of the one screen (one Rust screen per process), keeping `SecureCameraActivity`'s name.
- 15 Dec: text is ocrs (Core's `plenty-ocr`), codes are rxing (`plenty-codes`): no C++ wrapped. Micro QR isn't read (rxing has none).
- 15 Dec: photo details are our own small EXIF code (copy the block, clear GPS), not `little_exif`.
- 15 Dec: the settings file leaves out `plenty_camera_volume_keys`, as 0.3.3 did (the family's rules read "keys" as a secret).
- 15 Dec: what this first cut can't do yet is hidden, never greyed: Heavy, Palm, RAW, HEIC, Slow motion, Time-lapse.

## Held (suggestion built where possible)
- Slow motion and Time-lapse: need Camera2 high-speed and a MediaCodec encoder in the shell. Suggest: add `record_slow` and `lapse_frame`/`lapse_finish` to `android-camera`. Hidden until then.
- RAW (DNG) and HEIC: need `DngCreator`/`HeifWriter` in the shell. Suggest: CameraX 1.5's `OUTPUT_FORMAT_RAW_JPEG` and HeifWriter in `android-camera`. Hidden; HEIC chosen in 0.3.3 saves JPEG.
- Palm timer: needs a hand model (MediaPipe's palm detector, Apache-2.0, as ONNX, pinned in CI). Hidden.
- App lock and Transfer between devices: shown by Plenty Core's pages but not wired here yet (`lock_glue!`, Calculator's `everything.rs`). Suggest: copy Calculator's wiring in part B.
- Scanned PDFs go out through the share sheet; saving into Documents/Scans needs a MediaStore "Documents" save in the shell.
- Spoken framing help uses the shell's reading-aloud, which wants a notification channel: check on the Pixel.
- `screens.yml` still builds the Kotlin app (as Recipes'): it must build the Rust one before release.

## Part B: check first
1. The live picture under the screen (see-through) on the Pixel 9a. 2. A photo saved into DCIM/Camera, with Light. 3. Video with pause. 4. Scan a QR code live. 5. The takeover from 0.3.3.

## Open questions
- The thumbnail opens Just taken (as designed); say if it should open Gallery.
