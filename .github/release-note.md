**Plenty Camera 0.21.0 (beta)**

**Known problems in this beta, being fixed in the next version:**
- **The live picture on the screen is the wrong shape:** squashed, with black bars (worst in Video). The photos and videos you take are the right shape.
- **No feedback when you take a photo** yet (a short vibration and a change on the button are coming).
- **Flash: Always on has no icon,** so the flash button looks empty in that mode.
If you rely on Camera, you may want to keep 0.3.3 until the next version.

Rewritten in Rust on Plenty Core. Your settings and the recycle bin's photos come across on their own the first time it opens; your photos and videos stay where they are.

**New**
- **Flash: Always on.** The flash button now has a fourth choice that keeps the light on before and while you take the photo, so you can see what you're lighting up. It works in Video too, and goes off when you leave Camera. Only on phones with a flash.
- **Video modes:** Video, Video with no sound, Time-lapse and Slow motion, on their own row like Photo's modes. Camera remembers the last one you used. Slow motion shows only on phones that can film fast.
- **Sound in videos:** Camera asks for the microphone before your first video with sound, and tells you if a video is being filmed without it.
- **Quick settings** open from the three dots (or by swiping up on the picture): grid, level, add where it was taken, shutter sound and the volume buttons, without leaving the picture.
- **Just taken:** tap the little picture next to the shutter to see what you just took, share it, send it to another Plenty app or delete it to the recycle bin with Undo.
- **Scan** shows what a code is in one card, with the right next button, and warns about links that look unsafe. **From a photo** reads a code or the words in any picture on your phone.
- Words in a picture are read on the phone by Plenty's own reader, with no extra download.
- First open is one screen; Settings, the recycle bin, Make it yours, Your data and About look and work like every Plenty app. About shows the app and Core versions.
- Settings you can't use on this phone, or in this version, are hidden, never greyed out.

**Still here, as in 0.3.3**
- Photo, Video, Scan and Pro, with zoom, tap to focus, timer, grid, level and flash; Panorama, Astro, Long exposure and Dual exposure; Picture processing None, Light or Medium; bursts with the sharpest as the cover.
- Slow motion and Time-lapse; HEIC photos, and a RAW file beside each photo on phones that can.
- Scan codes and barcodes, and pages made into a PDF in Documents/Scans.
- App lock, and Transfer between devices for your Camera settings.
- The lock-screen camera, answering other apps' photo and video requests, the Quick Settings tile, location off unless you turn it on, and removed from anything you share.
- No internet permission, no ads, no account.

**Coming back in a later version**
- The palm timer (it needs a hand finder that runs on the phone).
- Codes now use a different reader, so Micro QR codes aren't read.
