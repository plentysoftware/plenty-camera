**Plenty Camera 0.21.1 (beta)**

Fixes for the problems in 0.21.0:
- **The live picture is the right shape again.** In 0.21.0 it was squashed, with a big black bar at the bottom (worst in Video). Now Full fills the screen, 4:3, 16:9 and 1:1 sit in their box, and Video fills the screen, all without stretching. The photos and videos themselves were always right.
- **You can feel a photo being taken:** a short buzz, and the shutter button dims for a moment. Turn the buzz off in Settings › Buttons and gestures › Vibrate when taking a photo.
- **Photos taken in 16:9 or 1:1 are cut to that shape again,** as in 0.3.3, so the photo matches the box on the screen. Full and 4:3 keep the whole picture, and a RAW file always does.
- **Faster and smoother:** the photo is taken about a third of a second sooner, the little picture by the shutter shows in half a second instead of about one and a half, the live picture stays smooth in dim rooms (25 frames a second instead of 16), and changing tab no longer blanks the screen.
- **The flash button has its own picture for each choice:** a bolt with an A for Auto, a bolt with a small camera for On when taking a photo, a plain bolt for Always on, and a bolt with a line through it for Off. It no longer goes blank on Always on.

**From 0.21.0**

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
