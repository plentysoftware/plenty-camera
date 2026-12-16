# Plenty Camera 0.3.1: handover for the Plenty Connect chat

From the Plenty Camera chat. Camera never edits `plenty-apps/`, the server, F-Droid or the websites, so everything below is for the Plenty Connect chat to do.

## 1. Plenty Connect is removed from Camera (Declan's go, 0.3.1)

Done in Camera:
- The `PlentySync.register(...)` call is gone from `CameraApp.kt`.
- The Plenty Connect settings page (`ConnectPage`) and its two strings are gone from `CameraSettingsActivity.kt` and `strings.xml`.
- The privacy note no longer says Camera syncs anything.
- The `INTERNET` permission is removed from Camera's manifest. Camera makes no network calls of its own.
- Settings still move to a new phone by Your data (a settings file) and phone-to-phone. Photos and videos never left the phone.
- Camera 0.3.0 (released a short while earlier) still had sync. Phones on 0.3.0 that already synced will simply stop on updating to 0.3.1.

## 2. What the Plenty Connect chat needs to do

- **Shared main settings page (`SharedPages.main`, in plenty-apps):** please check it does not show its own "Plenty Connect" row for an app that has registered no sync source. I could not check, as plenty-apps is not in Camera's workspace and Camera cannot edit it. If it does show the row, it needs a way to hide it, and Camera 0.3.1 will have a dead entry until then. Because Camera now has no `INTERNET` permission, any shared code that opens the network would fail on Camera, so it must not be reached.
- **App and server:** drop Camera from the list of apps that offer sync. Leave any settings already stored on the server alone, or clear them if Declan wants.
- **Website and F-Droid text:** remove "Camera syncs its settings" wherever it appears.
- **Model downloads:** Camera has no download feature now, which also means no `INTERNET`. If machine-learning models are added in future they must be bundled, or the permission and an opt-in download added back.

## 3. Other items for other chats

- plenty-apps commit e566351 is what Camera builds on. Move to the newest commit in a later release if the shared commons changed.
- Held for the plenty-apps chat: "About spacing" and "Names under the tabs" did nothing in the tablet check (STATUS open question).
- F-Droid for 0.3.1: no network use and no downloaded models. New libraries: AndroidX HeifWriter (Apache 2.0, needs `uses-sdk tools:overrideLibrary="androidx.heifwriter"` because Camera supports Android 8) and CameraX 1.5.1 (up from 1.4.2).
- Not built yet, so the website should not promise it: AVIF, AV1, a separate H.265 setting, the learned night and depth portrait models, dual exposure, framing help and the palm timer.
