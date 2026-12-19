# screens-ui-0230-sideways: cancelled

- commit: 77f522246d9cdb642fd1c56280bc9a5d2c5b6047
- ref: ui-0230
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/50554658133
- time: 2026-12-19T23:40:51Z

## Errors
```
```
## End of the log
```
> Task :shell:bundleLibCompileToJarDebug

> Task :shell-camera:compileDebugJavaWithJavac
Note: /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android-camera/src/main/java/org/plentysoftware/shell/camera/PlentyCamera.java uses or overrides a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:generateDebugAssets UP-TO-DATE
> Task :shell-camera:bundleLibCompileToJarDebug
> Task :shell-camera:mergeDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-camera:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell-camera:bundleLibRuntimeToDirDebug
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
/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :shell-camera:extractDeepLinksDebug
> Task :app:mergeLibDexDebug
> Task :shell-camera:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:mergeDebugResources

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
> Task :shell-camera:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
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
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeDebugNativeLibs
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libimage_processing_util_jni.so, libocrs.so, libplenty_camera.so, librten.so, libsurface_util_jni.so. Run with --info option to learn more.

> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell-camera:checkDebugAarMetadata
> Task :shell:syncDebugLibJars
> Task :app:processDebugResources
> Task :shell:bundleDebugAar
> Task :app:dexBuilderDebug
> Task :shell:assembleDebug
> Task :shell-camera:stripDebugDebugSymbols NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeExtDexDebug
> Task :shell-camera:extractDebugAnnotations
> Task :shell-camera:extractDeepLinksForAarDebug
> Task :shell-camera:mergeDebugGeneratedProguardFiles
> Task :shell-camera:mergeDebugConsumerProguardFiles
> Task :shell-camera:prepareDebugArtProfile
> Task :app:mergeProjectDexDebug
> Task :shell-camera:prepareLintJarForPublish
> Task :shell-camera:mergeDebugJavaResource
> Task :shell-camera:syncDebugLibJars
> Task :shell-camera:bundleDebugAar
> Task :shell-camera:assembleDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797723597262.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 41s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
```
