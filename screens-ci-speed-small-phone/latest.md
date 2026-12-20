# screens-ci-speed-small-phone: success

- commit: 4c1b8a79e186cede0fcd7d652f69df13bfc4174d
- ref: ci-speed
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50584409179
- time: 2026-12-20T05:51:48Z

## Errors
```
```
## End of the log
```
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
/tmp/tmp.Vqg0TFPW8S: 1 file pushed, 0 skipped. 3.3 MB/s (189 bytes in 0.000s)
screenshots allowed
Added 5 notes
walk: small-phone: Settings › Your data
walk: small-phone: Settings › Your data › Choose what to export
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Transfer between devices
walk: small-phone: Settings › Your data › Transfer between devices › Save to a folder
walk: small-phone: Settings › Your data › Transfer between devices › Share
walk: small-phone: Settings › Your data › Transfer between devices › Send to a device nearby
walk: small-phone: Settings › Your data › Transfer between devices › From a file
walk: small-phone: Settings › Your data › Bring in notes
walk: small-phone: Settings › Your data › What's stored
walk: small-phone: Settings › Notes folder
walk: small-phone: Settings › Notes folder › Pick a folder
walk: small-phone: Settings › Make it yours
walk: small-phone: Settings › Make it yours
walk: small-phone: Settings › Make it yours › Add the New note widget
walk: small-phone: Settings › Make it yours › Add the A note widget
walk: small-phone: Settings › Make it yours › Add the A note widget
walk: small-phone: Settings › Make it yours › Add the Pinned notes widget
walk: small-phone: Settings › Make it yours › Add the Quick Settings tile
walk: small-phone: Settings › Make it yours › Widget style, Match the app
walk: small-phone: Settings › Make it yours › Theme, Follow phone
walk: small-phone: Settings › Make it yours › App colour
walk: small-phone: Settings › Make it yours › Accent
walk: small-phone: Settings › Make it yours › Same colours in every Plenty app
walk: small-phone: Settings › Make it yours › Style, Plenty
walk: small-phone: Settings › Make it yours › Corners, Round
walk: small-phone: Settings › Make it yours › Spacing, Normal
walk: small-phone: Settings › Make it yours › Names under the tabs, Always
walk: small-phone: Settings › Format
walk: small-phone: Settings › Format › Units, Region default: Metric
walk: small-phone: Settings › Format › Temperature, Region default: Celsius (°C)
walk: small-phone: Settings › Format › Currency, Region default: AUD
walk: small-phone: Settings › Format › Thousands marks, $1,234.00
walk: small-phone: Settings › Format › Energy, Region default: Kilojoules (kJ)
walk: small-phone: Settings › Format › Date format, Region default: 20/12/2026
walk: small-phone: Settings › Format › Time format, Region default: 12-hour
walk: small-phone: Settings › Format › First day of the week, Region default: Monday
walk: small-phone: Settings › About
walk: small-phone: Settings › About
walk: small-phone: Settings › About › App version, 0.22.1
walk: small-phone: Settings › About › Core version, 0.33.0
walk: small-phone: Settings › About › Made by, Plenty Software
walk: small-phone: Settings › About › What's new
walk: small-phone: Settings › About › This copy isn't signed with Plenty Software's key. It may be a test copy, or it may have been changed. Get the app from the Plenty Apps repository in F-Droid to be sure.
walk: small-phone: Settings › About › This copy isn't signed with Plenty Software's key. It may be a test copy, or it may have been changed. Get the app from the Plenty Apps repository in F-Droid to be sure.
walk: small-phone: Settings › About › Privacy
looks at the screen: 489; shard 3 of 3 walked 5 of the 16 top-level Settings rows it saw
38 screenshots, 0 problems: out/report.md
```
