# screens-ui-0230: cancelled

- commit: 01fabb9e471eab3f9a90d19b6f6498c12a5d2b78
- ref: ui-0230
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/50561109872
- time: 2026-12-20T01:07:42Z

## Errors
```
```
## End of the log
```
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-camera/plenty-camera/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.INTERNET was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.CHANGE_WIFI_MULTICAST_STATE was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :shell-camera:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell-camera:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-camera:mergeDebugJniLibFolders
> Task :shell-camera:mergeDebugNativeLibs NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectOnly
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:mergeDebugNativeLibs
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libimage_processing_util_jni.so, libocrs.so, libplenty_camera.so, librten.so, libsurface_util_jni.so. Run with --info option to learn more.

> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :shell-camera:stripDebugDebugSymbols NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectAndLocalJars
> Task :shell-camera:checkDebugAarMetadata
> Task :shell-camera:extractDebugAnnotations
> Task :app:processDebugResources
> Task :shell-camera:extractDeepLinksForAarDebug
> Task :app:mergeExtDexDebug
> Task :app:dexBuilderDebug
> Task :shell-camera:mergeDebugGeneratedProguardFiles
> Task :shell-camera:mergeDebugConsumerProguardFiles
> Task :shell-camera:prepareDebugArtProfile
> Task :shell-camera:prepareLintJarForPublish
> Task :shell-camera:mergeDebugJavaResource
> Task :shell-camera:syncDebugLibJars
> Task :shell-camera:bundleDebugAar
> Task :shell-camera:assembleDebug
> Task :app:mergeProjectDexDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797727746961.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 38s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
walk: normal: Settings › Your data
walk: normal: Settings › Your data › Choose what to export
walk: normal: Settings › Your data › Choose what to import
walk: normal: Settings › Your data › Transfer between devices
walk: normal: Settings › Your data › Transfer between devices › Save to a folder
walk: normal: Settings › Your data › Transfer between devices › Share
walk: normal: Settings › Your data › Transfer between devices › From a file
walk: normal: Settings › Your data › What's stored
walk: normal: Settings › Recycle bin
walk: normal: Settings › Recycle bin › Use the recycle bin
walk: normal: Settings › Photos
walk: normal: Settings › Photos › Format, JPEG
walk: normal: Settings › Photos › Quality, Better
walk: normal: Settings › Photos › Why are some options missing?
walk: normal: Settings › Picture processing
walk: normal: Settings › Picture processing › Processing level, Medium
walk: normal: Settings › Picture processing › Never make me wait
walk: normal: Settings › Picture processing › Keep the original too
walk: normal: Settings › Videos
walk: normal: Settings › Videos › Frames per second, 30
walk: normal: Settings › Videos › Microphone, The phone's own
walk: normal: Settings › Videos › Time-lapse speed, ×10. What Auto means on the Time-lapse chip
walk: normal: Settings › Videos › Why are some options missing?
walk: normal: Settings › Scanning
walk: normal: Settings › Scanning › Start Scan in, Auto
walk: normal: Settings › Scanning › Open safe links straight away
walk: normal: Settings › Buttons and gestures
walk: normal: Settings › Buttons and gestures › Volume buttons, Shutter
walk: normal: Settings › Buttons and gestures › Bluetooth shutter buttons
walk: normal: Settings › Buttons and gestures › Hold the shutter for a burst
walk: normal: Settings › Buttons and gestures › Vibrate when taking a photo
walk: normal: Settings › When Camera opens
walk: normal: Settings › When Camera opens › Remember quick settings
walk: normal: Settings › When Camera opens › Remember the last tab
walk: normal: Settings › Where photos are saved
walk: normal: Settings › Where photos are saved › Folder, DCIM/Camera
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Camera, Not allowed. To show you the picture and take photos and video.
walk: normal: Settings › Permissions › Microphone, Not allowed. To record sound with your videos.
walk: normal: Settings › Permissions › Location, Not allowed. Only to put the place in a photo, if you turn that on.
walk: normal: Settings › Permissions › Nearby devices, Not allowed. So a Bluetooth shutter button or headset can take photos.
walk: normal: Settings › Permissions › App permissions
```
