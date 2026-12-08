# Plenty Camera status

**Version:** 0.3.1 (beta) released. 0.3.2 next: no Plenty Connect row in Settings.

## 0.3.2 (in progress)
- Settings no longer offers a Plenty Connect row (`connect = false`), since Camera has no sync.

## Released
- 0.1.0 (beta): see the list below. Build, tests and screens checks (phone, tablet, dark) pass.

## In 0.3.1 (released)
- Plenty Connect removed (sync, its settings page, and the INTERNET permission); settings still move by Your data and phone-to-phone
- Ultra HDR photos, HDR video, RAW (DNG) beside each photo (CameraX 1.5.1)

## In 0.3.0 (released)
- Real lens buttons; hold and slide to zoom
- Modes: Panorama, Portrait, Night (phone's own, when turned on), Astro, Long exposure, Time-lapse (+Walking), Slow motion
- Medium and Heavy burst merge; full Pro (ISO, shutter, focus, white balance); HEIC saving

## In this build (0.1.0)
- Photo, Video, Scan (Auto, Codes, Documents, Text), Pro (brightness)
- Reading the phone: lenses, sizes, RAW and manual support, hides what isn't there
- None and Light processing, never-wait rule, burst with a marked best
- Lock-screen camera, default camera intents, quick settings tile, Video and Scan shortcuts
- Settings: shared pages plus Photos, Picture processing, Models, Videos, Scanning, Buttons and gestures, When Camera opens, Where photos are saved
- First-open privacy promise

## Held (waiting for go)
- Nothing.

## Not built yet
- AVIF, AV1, a separate SDR H.265 setting (CameraX can't pick it; HDR video records H.265)
- AI parts of Heavy, Plenty Night and Depth Portrait models (Models page still empty)
- Dual exposure, framing help, palm timer
- Walking time-lapse has no stabilising; slow-motion preview untested on a phone

## Ecosystem (done)
- In plenty-fdroid, the org profile, plentysoftware.org and plenty-apps (e566351). Camera moves to that commit in its next release.
- Server side and other chats: see the handover doc.

## Next
- Test 0.3.0 on the Pixel 6a, then the not-built list above

## Open questions
- 0.2.0 plan: PhotonCamera is Camera2/GL/Halide based and doesn't lift out cleanly. Need Declan's choice of approach.
- Shared Make-it-yours: About spacing and Names under the tabs did nothing on the tablet check (plenty-apps).
- Thumbnail opens "Just taken" (with an Open in Gallery button), not the Gallery directly. Say if you'd rather it went straight to Gallery.
