# Plenty Camera status

**Version:** 0.1.0 (beta), released from main.

## Released
- 0.1.0 (beta): see the list below. Build, tests and screens checks (phone, tablet, dark) pass.

## In this build (0.1.1, on branch lens-and-modes until checks pass)
- Lens buttons show only lenses the phone really has; hold and slide the row to zoom smoothly (readout shows the zoom)
- Photo mode strip: Portrait and Night appear when the phone's own modes (CameraX Extensions) work; the rest still to come

## In this build (0.1.0)
- Photo, Video, Scan (Auto, Codes, Documents, Text), Pro (brightness)
- Reading the phone: lenses, sizes, RAW and manual support, hides what isn't there
- None and Light processing, never-wait rule, burst with a marked best
- Lock-screen camera, default camera intents, quick settings tile, Video and Scan shortcuts
- Settings: shared pages plus Photos, Picture processing, Models, Videos, Scanning, Buttons and gestures, When Camera opens, Where photos are saved
- First-open privacy promise

## Held (waiting for go)
- Take Plenty Connect out of Camera (settings are per phone; Your data and phone-to-phone cover moving). Waiting for Declan's go.

## Not built yet (0.1.0)
- Palm timer, searchable scan text, manual corner adjust, auto-capture of pages
- Models page is empty until Heavy; Pro is brightness only
- Formats beyond JPEG/MP4 (Ultra HDR, HEIC, AVIF, RAW, H.265)

## Ecosystem (done)
- In plenty-fdroid, the org profile, plentysoftware.org and plenty-apps (e566351). Camera moves to that commit in its next release.
- Server side and other chats: see the handover doc.

## Next
- 0.2.0: Medium processing, Night, Portrait, Pro controls, every photo and video format
- 0.3.0: Heavy and Models, Astro, Long exposure, Panorama, Time-lapse, Slow motion, dual exposure, framing help

## Open questions
- 0.2.0 plan: PhotonCamera is Camera2/GL/Halide based and doesn't lift out cleanly. Need Declan's choice of approach.
- Shared Make-it-yours: About spacing and Names under the tabs did nothing on the tablet check (plenty-apps).
- Thumbnail opens "Just taken" (with an Open in Gallery button), not the Gallery directly. Say if you'd rather it went straight to Gallery.
