# screens-ci-speed-sideways: failure

- commit: 4d39413fcbc2772816464e291c97eea8d13b5a4e
- ref: ci-speed
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50578991765
- time: 2026-12-20T04:37:23Z

## Errors
```
```
## End of the log
```
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :app:javaPreCompileDebug
> Task :shell:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell:mergeDebugAssets
> Task :shell:parseDebugLocalResources
> Task :app:mergeDebugAssets
> Task :app:parseDebugLocalResources
> Task :app:compressDebugAssets
> Task :app:generateDebugRFile
> Task :shell:generateDebugRFile
> Task :app:generateDebugGlobalSynthetics
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell:bundleLibCompileToJarDebug
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:checkDebugDuplicateClasses
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :app:desugarDebugFileDependencies
> Task :app:mergeDebugJavaResource
> Task :shell:writeDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:checkDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:20:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.POST_NOTIFICATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_notes.so. Run with --info option to learn more.

> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:processDebugResources
> Task :shell:mergeDebugConsumerProguardFiles
> Task :app:dexBuilderDebug
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :app:mergeExtDexDebug
> Task :app:mergeLibDexDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797739723402.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 24s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/tmp/tmp.NQRv7nigq1: 1 file pushed, 0 skipped. 3.1 MB/s (189 bytes in 0.000s)
screenshots allowed
Added 5 notes
PROBLEM: sideways: shard 2 of 2: Settings didn't come back to its top (Plenty Connect not on screen) before its share was walked (picture 008.png)
walk: sideways: Settings › Help
walk: sideways: Settings › Plenty Software
looks at the screen: 84; shard 2 of 2 walked 2 of the 3 top-level Settings rows it saw
9 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: shard 2 of 2: Settings didn't come back to its top (Plenty Connect not on screen) before its share was walked (picture 008.png)
```
