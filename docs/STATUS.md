# Plenty Camera status

**Released:** **0.21.0 (beta), rewritten in Rust** (16 Dec 2026, `v0.21.0 at 409ac3c`), on `main` and `rust`, VERSION_CODE 6 (APKs 61, 62, 63), on **Plenty Core 0.24.0** (d3430d5, Camera's pieces released). **Released with known problems at Declan's word: see "Known problems in the released 0.21.0" below.** Before it: 0.3.3 (beta), Kotlin.

## Declan's check (16 Dec, debug build, Pixel 9a at a test card)
- Worked: photos take, save and look right; the thumbnail; Scan reads the QR code and the words live; video records and plays back.
- Found, and fixed in the final pass: **the live picture was squashed** with black bars and didn't sit behind the controls; **videos had no sound**.

## Final pass (16 Dec, laptop only, no phone)
- **Live picture:** see-through kept (it worked; only the shape was wrong). The shell now sizes the picture to the camera's real shape and covers the place it's given, centred (centre-crop); PreviewView's own scaling never reached the NativeActivity window, which squashed it. The Full shape now fills the whole screen behind the bars and controls (they turn see-through dark, with a fade behind the controls); 4:3, 16:9 and 1:1 sit in their box.
- **Sound:** filming with sound asks for the microphone first (once a visit); without it, it films without sound and says so; a microphone failure while filming is said too. Video with no sound never asks.
- **Video strip (Declan):** Video · Video with no sound · Time-lapse · Slow motion; the last one remembered (when "Remember mode" is on, as 0.3.3); Slow motion hidden where the phone can't film fast.
- **Flash Always on (Declan):** Auto → On → Off → Always on (the torch), only with a flash on the back camera; remembered like the others; carries into Video's torch; off in the background.
- **Built from Held:** Slow motion (CameraX high-speed, 120/240) and Time-lapse (the camera's frames into 0.3.3's MediaCodec encoder; `LAPSE_READY` on); RAW beside the JPEG (CameraX RAW+JPEG) and real HEIC (HeifWriter; before, a ".heic" held JPEG bytes); App lock and Transfer between devices (settings only, file and share sheet); scanned PDFs into Documents/Scans; Core's `Row` breaks long words (the app's own zero-width-space fix removed).
- `screens.yml` builds the Rust app (Gallery's pattern); `android/app/proguard-rules.pro` added and referenced by the release build.

## Not checked on the phone, and why
- Everything from the final pass (no phone in this pass): the picture's shape and Full behind the controls, sound, the four video modes, Always on, slow motion, time-lapse, RAW, HEIC, App lock, Transfer, PDFs in Documents/Scans.
- From before: the lock-screen camera, Pro with a picture, Panorama/Astro/Long/Dual with a picture, spoken framing help, the chosen-folder takeover with a granted permission, Send feedback, Bring it back from the bin.

## Known problems in the released 0.21.0, and how to fix them (for the next agent)

Released as a beta on 16 Dec 2026 at Declan's word ("release camera how it is... note down all of its problems, note down what your solutions are"). Fix these before anything else:

1. **Live view wrong shape (all shapes, worst in Video): squashed, big black bar at the bottom.**
   - **First, make it visible to the agent.** In the debug build set `plenty_screenshots_asked` in `camera.json` (Hide from screenshots off), put the phone on a stand facing `test-card-laptop.jpg` on the laptop, and take adb screenshots after each change. Declan only checks the end result.
   - **Then measure, don't guess.** Log the camera's chosen preview size (CameraX `Preview` resolution and `ResolutionInfo`), the sensor orientation (90° on the Pixel 9a), the display rotation, the `PreviewView`/`SurfaceView` size, the NativeActivity window size, and the rectangle Slint leaves see-through (and its insets).
   - **Likely causes:**
     - width and height not swapped for a 90° sensor (that alone gives a squash);
     - the preview's buffer size not matching the view, so it's scaled non-uniformly;
     - the bottom bar's height or the navigation inset taken off twice (the big bottom bar);
     - Video using a different, 16:9 resolution from Photo's 4:3, without the scale being redone.
   - **The fix:**
     - pick one preview resolution per shape (4:3 for photos, 16:9 for video, either for Full);
     - set the view's transform from the measured numbers (uniform scale, centre crop for Full, fit for the boxed shapes);
     - take the insets once.
   - **If see-through still fights back:** the outline's fallback is the picture in its own `TextureView` box with the controls drawn around it.
2. **No shutter feedback.** Add a short vibration on capture (`HapticFeedbackConstants.CONFIRM` or a 20 ms `VibrationEffect`), with a Settings › Buttons and gestures switch "Vibrate when taking a photo" (on by default). Also add a brief change on the shutter button (it dims, or its ring shrinks for about 150 ms). No big animation.
3. **Flash icons:**
   - one Core icon per choice, drawn as Core icons:
     - bolt with an A: Auto;
     - bolt with a small camera: On when taking a photo;
     - plain bolt: Always on (torch);
     - bolt with a line through it: Off.
   - Always on currently has no icon and the button vanishes.
4. **Not yet tried on a phone:** video sound (asks for the microphone first), the Video mode row, time-lapse, slow motion, Always on, RAW, HEIC, App lock, Transfer, scans into Documents/Scans. Check each in the next phone check.
5. **Still held:** the palm timer (needs a hand-finder model, about a day).

## Declan's recheck on the Pixel (16 Dec, about 11:35, debug build from Build 49689025557)
**Not ready to release.** Declan, pointing the phone at the test card:
- **Live view still wrong in every shape.** Full: the picture still looks squashed, with an even bigger black bar at the bottom ("massive"). 1:1: a smaller black bar, but it looks wrong. 16:9: looks bad. **Video's live view is worse.** Saved photos look right.
- **No feedback when a photo is taken.** Wanted: a short vibration (with a Settings switch to turn it off) and a visible change on the shutter button (not a big animation).
- **Flash icons (Declan):** Always on currently has no icon, so the button disappears. Wanted, one icon for each choice:
  - a lightning bolt with an A for **Auto**;
  - a lightning bolt with a small camera for **On when taking a photo**;
  - a plain lightning bolt for **Always on** (like a torch);
  - a lightning bolt with a line through it for **Off**.

  Draw them as Core icons (Android's fonts lack such symbols), and never let the button go blank.
- Scan works.
- Not reached in this check: video sound, the Video mode row, time-lapse, slow motion, Always on flash.
- Test photos deleted (only the debug app's own, found by owner package); debug app uninstalled.

**Next session, before any more code:** let the helper *see* the live view. In the debug build, turn off Hide from screenshots in its kept file (`plenty_screenshots_asked`), have the phone on a stand facing the test card on the laptop, and take adb screenshots after each change. Measure the camera's output size, the window size and the drawn rectangle, and log them, rather than guessing. Likely suspects: the preview's target resolution and rotation (sensor orientation 90° on the Pixel: width and height swapped), the surface's buffer size against the view's size, and the Slint window's insets (the bottom bar's height being taken off twice).

## Decisions made for Declan
- 15 Dec: 0.21.0, not 0.4.0 (family answer 73); VERSION_CODE 6 (APKs 61 to 63).
- 15 Dec: the camera bridge is Java in Plenty Core's shell (its own library); the lock-screen camera is an alias of the one screen.
- 15 Dec: text is ocrs, codes are rxing; Micro QR isn't read. Photo details are our own small EXIF code. The settings file leaves out `plenty_camera_volume_keys`, as 0.3.3 did.
- 15/16 Dec: what can't be done yet is hidden, never greyed (now only Heavy and Palm).
- 16 Dec: see-through kept, not the outline's fallback box: the window composited fine on the Pixel; only the picture's scaling was wrong, so the shell sizes it itself.
- 16 Dec: the Video strip is in Declan's order (Video first), not 0.3.3's (Slow motion, Video, Time-lapse); `mute` is a new remembered value a 0.3.3 phone ignores.
- 16 Dec: filming with sound and no microphone asks once and doesn't start that time ("Allow the microphone…, then tap Record again"); after a no it films without sound and says so, rather than film silently.
- 16 Dec: Always on is the fourth flash choice (after Off); on the front camera it shows as Off (no torch there).
- 16 Dec: HEIC is made as 0.3.3 made it (pixels turned upright, no EXIF copied); if it can't be made, the photo is saved as JPEG with a .jpg name.
- 16 Dec: App lock doesn't ask over the lock-screen camera or when another app asks for a photo (they must open at once); the camera closes while the lock shows.
- 16 Dec: Transfer between devices carries Camera's settings in the family's `.plenty` file with no password question (no data or secrets in it); no phone-nearby rows, as Camera has no internet permission.
- 16 Dec: a PDF that Documents/Scans won't take goes to the share sheet, so a scan is never lost.

## Held (suggestion built where possible)
- **Palm timer:** needs a hand finder on the phone. Suggestion: MediaPipe's palm detector (Apache-2.0, about 2 MB) converted to ONNX once in CI with tf2onnx, pinned by SHA-256 and fetched like the text reader's models, run through `plenty-ml` (which would gain a small detector: anchors and box decoding). About a day; left out of 0.21.0 so it doesn't hold the release. Palm stays hidden; a stored `palm` reads as 3 s.
- Spoken framing help, the lock-screen camera and Pro need a check with the camera.
- Microphone choice (USB, Bluetooth), stereo and wind noise are kept as settings but not yet applied to the recorder.

## Open questions
- The thumbnail opens Just taken (as designed); with nothing taken it opens the phone's gallery. Say if it should always open Gallery.

## Declan's 2-minute check (debug build from the next green Build)
1. Photo tab, Full shape: the picture fills the screen behind the buttons, in its true shape (round things stay round); try 4:3 in Quick settings: it sits in its box, not stretched.
2. Video tab: the row shows Video · Video with no sound · Time-lapse · Slow motion. Film 5 s in Video (allow the microphone when asked; tap Record again), play it back: sound. Film in Video with no sound: no question, no sound.
3. Time-lapse ×10 for 10 s, and Slow motion 3 s (if shown): both play back.
4. Photo: tap Flash four times to Always on: the light stays on; take a photo; go to Video: the light is still on; press Home: the light goes off.
