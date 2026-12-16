# screens-rust-sideways: cancelled

- commit: 180aa1f88010416c605e73b439ecfe115723971a
- ref: rust
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/49732098421
- time: 2026-12-16T06:37:37Z

## Errors
```
```
## End of the log
```
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:compileDebugKotlin NO-SOURCE
> Task :shell:bundleLibCompileToJarDebug

> Task :shell-camera:compileDebugJavaWithJavac
Note: /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android-camera/src/main/java/org/plentysoftware/shell/camera/PlentyCamera.java uses or overrides a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:bundleLibCompileToJarDebug
> Task :app:generateDebugGlobalSynthetics
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-camera:compressDebugJavaRes NO-SOURCE
> Task :app:desugarDebugFileDependencies
> Task :shell-camera:bundleLibRuntimeToDirDebug
> Task :app:checkDebugDuplicateClasses
> Task :app:mergeDebugJavaResource
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :shell-camera:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:79:9-80:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:79 to replace other declarations but no other declaration present

> Task :shell-camera:extractDeepLinksDebug
> Task :shell-camera:processDebugManifest
> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-camera/plenty-camera/android/app/src/main/AndroidManifest.xml:43:37-70 Warning:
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
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :shell-camera:mapDebugSourceSetPaths
> Task :shell-camera:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :app:mergeLibDexDebug
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell-camera:mergeDebugJniLibFolders
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-camera:mergeDebugNativeLibs NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectOnly
> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeDebugNativeLibs
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell-camera:checkDebugAarMetadata

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libimage_processing_util_jni.so, libocrs.so, libplenty_camera.so, librten.so, libsurface_util_jni.so. Run with --info option to learn more.

> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :shell-camera:stripDebugDebugSymbols NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectAndLocalJars
> Task :shell-camera:extractDebugAnnotations
> Task :shell-camera:extractDeepLinksForAarDebug
> Task :shell-camera:mergeDebugGeneratedProguardFiles
> Task :shell-camera:mergeDebugConsumerProguardFiles
> Task :shell-camera:prepareDebugArtProfile
> Task :shell-camera:prepareLintJarForPublish
> Task :shell-camera:mergeDebugJavaResource
> Task :shell-camera:syncDebugLibJars
> Task :shell-camera:bundleDebugAar
> Task :shell-camera:assembleDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797402423804.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 24s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
```
