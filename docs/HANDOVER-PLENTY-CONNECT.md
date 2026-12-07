# Plenty Camera 0.3.0: handover for the Plenty Connect chat

From the Plenty Camera chat. Camera never edits `plenty-apps/`, the server, F-Droid or the websites, so everything below is for the Plenty Connect chat to do.

## 1. What Camera syncs today

- Camera registers one source only: `PlentySync.register(this, PlentySync.settingsSource())` in `CameraApp.kt` (line 37).
- It syncs Camera's settings only, from the shared "Prefs" file (`CameraPrefs.kt`, 46 keys).
- Photos, videos, scans and models never leave the phone.
- 0.3.0 adds no new settings keys and changes no key names or types. The only prefs change is that `Processing.AVAILABLE` is now NONE, LIGHT, MEDIUM and HEAVY (it was NONE and LIGHT).
- Plenty Connect needs no server or app change for 0.3.0 to work.

## 2. One thing to check on the sync side

Settings that depend on what a phone can do:
- `processing` can now be MEDIUM or HEAVY, which older Camera builds did not offer. A phone on 0.1.0 that receives MEDIUM or HEAVY falls back to LIGHT (`Processing.effective`), so nothing breaks.
- `photoFormat` can be "heic", and older builds treat anything unknown as JPEG.
- The sync is per Plenty account and not per phone model, so a new phone with different lenses gets the same settings. Camera hides whatever the new phone can't do and never greys it out.
- Please confirm the shared sync copes with a value that is not in a phone's allowed list. Camera already ignores it, but the server must not reject or "repair" it.

## 3. Held: taking Plenty Connect out of Camera

- Declan's reasoning: it is only a camera app, settings suit one phone, and the next phone's camera is different.
- This is **held for Declan's "go"**. Nothing has been removed.
- If he says go, the Camera chat will:
  - remove the `PlentySync.register` call and the "Plenty Connect" settings page entry from Camera;
  - keep "Your data" and phone-to-phone settings export and import as the way to move settings;
  - tell this chat the exact commit.
- What the Plenty Connect chat would then do:
  - drop Camera from the list of apps that offer sync, in the app and on the server;
  - leave any settings already stored on the server alone, or clear them if Declan wants;
  - update the website and F-Droid text that says Camera syncs settings.

## 4. Future reasons Camera might want Plenty Connect (not needed now)

Mentioned only in case Declan wants them later, and none of this is built:
- Syncing a named "look" of Camera's choices to a second phone of the same model.
- Plenty Money receipt photos taken in Camera and sent to Money (a one-off hand-off, not sync).
- Camera as the capture app for Plants and Joey. This would be an intent hand-off on the phone, with no server involved.

## 5. Other items from this work for other chats

- Ecosystem: Camera is on plenty-apps commit e566351 and should move to the newest commit in its next release if the shared commons changed.
- Held for the plenty-apps chat: "About spacing" and "Names under the tabs" did nothing in the tablet check (STATUS open question).
- F-Droid listing for 0.3.0: no network use, no downloaded models and no new permissions. New library: AndroidX HeifWriter (Apache 2.0). It needs a `uses-sdk tools:overrideLibrary="androidx.heifwriter"` line in the manifest, because Camera supports Android 8 and HeifWriter asks for Android 9.
- Not built yet, which the website should not promise: Ultra HDR, RAW, AVIF, H.265, AV1, HDR video, the AI Night and Depth Portrait models, dual exposure, framing help and the palm timer.
