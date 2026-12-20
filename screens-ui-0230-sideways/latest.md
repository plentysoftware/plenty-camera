# screens-ui-0230-sideways: cancelled

- commit: 01fabb9e471eab3f9a90d19b6f6498c12a5d2b78
- ref: ui-0230
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/50561109872
- time: 2026-12-20T01:07:42Z

## Errors
```
```
## End of the log
```
> Task :app:mergeDebugResources
> Task :app:mergeLibDexDebug

> Task :app:processDebugMainManifest
/home/runner/work/plenty-camera/plenty-camera/android/app/src/main/AndroidManifest.xml:45:37-70 Warning:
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
walk: sideways: Settings › Your data
walk: sideways: Settings › Your data › Choose what to export
walk: sideways: Settings › Your data › Choose what to import
walk: sideways: Settings › Your data › Transfer between devices
walk: sideways: Settings › Your data › What's stored
walk: sideways: Settings › Recycle bin
walk: sideways: Settings › Recycle bin › Use the recycle bin
walk: sideways: Settings › Photos
walk: sideways: Settings › Photos › Format, JPEG
walk: sideways: Settings › Photos › Quality, Better
walk: sideways: Settings › Photos › Why are some options missing?
walk: sideways: Settings › Picture processing
walk: sideways: Settings › Picture processing › Processing level, Medium
walk: sideways: Settings › Picture processing › Never make me wait
walk: sideways: Settings › Picture processing › Keep the original too
walk: sideways: Settings › Videos
walk: sideways: Settings › Videos › Frames per second, 30
walk: sideways: Settings › Videos › Microphone, The phone's own
walk: sideways: Settings › Videos › Time-lapse speed, ×10. What Auto means on the Time-lapse chip
walk: sideways: Settings › Videos › Why are some options missing?
walk: sideways: Settings › Scanning
walk: sideways: Settings › Scanning › Start Scan in, Auto
walk: sideways: Settings › Scanning › Open safe links straight away
walk: sideways: Settings › Buttons and gestures
walk: sideways: Settings › Buttons and gestures › Volume buttons, Shutter
walk: sideways: Settings › Buttons and gestures › Bluetooth shutter buttons
walk: sideways: Settings › Buttons and gestures › Hold the shutter for a burst
walk: sideways: Settings › Buttons and gestures › Vibrate when taking a photo
walk: sideways: Settings › When Camera opens
walk: sideways: Settings › Where photos are saved
walk: sideways: Settings › Where photos are saved › Folder, DCIM/Camera
walk: sideways: Settings › Permissions
walk: sideways: Settings › Permissions › Camera, Not allowed. To show you the picture and take photos and video.
walk: sideways: Settings › Permissions › Microphone, Not allowed. To record sound with your videos.
walk: sideways: Settings › Permissions › Location, Not allowed. Only to put the place in a photo, if you turn that on.
walk: sideways: Settings › Permissions › Nearby devices, Not allowed. So a Bluetooth shutter button or headset can take photos.
walk: sideways: Settings › Permissions › App permissions
```
