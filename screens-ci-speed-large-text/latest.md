# screens-ci-speed-large-text: success

- commit: 4c1b8a79e186cede0fcd7d652f69df13bfc4174d
- ref: ci-speed
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50584409179
- time: 2026-12-20T05:51:42Z

## Errors
```
```
## End of the log
```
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
> Task :app:processDebugResources
> Task :shell:extractDebugAnnotations
> Task :app:dexBuilderDebug
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :app:mergeProjectDexDebug
> Task :shell:prepareLintJarForPublish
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797743511585.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 27s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/tmp/tmp.MGrPOH8686: 1 file pushed, 0 skipped. 3.5 MB/s (189 bytes in 0.000s)
screenshots allowed
Added 5 notes
walk: large-text: Settings › Backups
walk: large-text: Settings › Backups
walk: large-text: Settings › Backups › Backup folder, Not chosen
walk: large-text: Settings › Backups › How often, Off
walk: large-text: Settings › Backups › Keep, The newest 7
walk: large-text: Settings › Backups › Password for backups
walk: large-text: Settings › Backups › Cancel
walk: large-text: Settings › Backups › Back up now, Never
walk: large-text: Settings › Permissions
walk: large-text: Settings › Permissions › Camera, Not allowed. Take a photo for a note, and scan a code to join Plenty Connect or for Transfer between devices.
walk: large-text: Settings › Permissions › App permissions
walk: large-text: Settings › Format
walk: large-text: Settings › Format › Units, Region default: Metric
walk: large-text: Settings › Format › Temperature, Region default: Celsius (°C)
walk: large-text: Settings › Format › Currency, Region default: AUD
walk: large-text: Settings › Format › Thousands marks, $1,234.00
walk: large-text: Settings › Format › Energy, Region default: Kilojoules (kJ)
walk: large-text: Settings › Format › Date format, Region default: 20/12/2026
walk: large-text: Settings › Format › Time format, Region default: 12-hour
walk: large-text: Settings › Format › First day of the week, Region default: Monday
walk: large-text: Settings › Plenty Software
looks at the screen: 313; shard 4 of 4 walked 4 of the 16 top-level Settings rows it saw
23 screenshots, 0 problems: out/report.md
```
