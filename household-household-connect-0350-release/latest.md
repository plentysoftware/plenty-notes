# household-household-connect-0350-release: failure

- commit: 4c6c4dd91adeac38bea40ef966779c9acb334e9b
- ref: household-connect-0350
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50732635706
- time: 2026-12-21T05:12:30Z

## Errors
```
```
## End of the log
```
> Task :shell:processReleaseNavigationResources

> Task :app:stripReleaseDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_notes.so. Run with --info option to learn more.

> Task :app:extractReleaseNativeSymbolTables
> Task :app:mergeReleaseNativeDebugMetadata NO-SOURCE
> Task :shell:javaPreCompileRelease
> Task :shell:parseReleaseLocalResources
> Task :app:checkReleaseDuplicateClasses
> Task :app:generateReleaseResources
> Task :app:packageReleaseResources
> Task :shell:generateReleaseRFile
> Task :app:processReleaseNavigationResources
> Task :shell:compileReleaseKotlin NO-SOURCE

> Task :shell:compileReleaseJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell:mergeReleaseGeneratedProguardFiles
> Task :shell:exportReleaseConsumerProguardFiles
> Task :app:javaPreCompileRelease
> Task :shell:prepareReleaseArtProfile
> Task :app:parseReleaseLocalResources
> Task :shell:bundleLibCompileToJarRelease
> Task :app:mergeReleaseArtProfile
> Task :shell:writeReleaseAarMetadata
> Task :app:generateReleaseRFile
> Task :app:mapReleaseSourceSetPaths
> Task :app:compileReleaseKotlin NO-SOURCE
> Task :app:compileReleaseJavaWithJavac
> Task :app:checkReleaseAarMetadata
> Task :app:compileReleaseNavigationResources
> Task :app:createReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksRelease
> Task :shell:extractDeepLinksRelease
> Task :shell:mapReleaseSourceSetPaths
> Task :shell:bundleLibRuntimeToJarRelease
> Task :shell:compileReleaseLibraryResources
> Task :app:extractProguardFiles
> Task :app:compressReleaseJavaRes NO-SOURCE
> Task :shell:compressReleaseJavaRes NO-SOURCE

> Task :shell:processReleaseManifest
/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:mergeReleaseResources
> Task :app:mergeReleaseJavaResource

> Task :app:processReleaseMainManifest
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:20:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:16:5-97 Warning:
	uses-permission#android.permission.POST_NOTIFICATIONS was tagged at AndroidManifest.xml:16 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:17:5-94 Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:17 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:18:5-115 Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:18 to remove other declarations but no other declaration present

> Task :app:processReleaseManifest
> Task :app:mergeReleaseStartupProfile
> Task :app:generateReleaseAssets UP-TO-DATE
> Task :shell:generateReleaseAssets UP-TO-DATE
> Task :shell:mergeReleaseAssets
> Task :app:mergeReleaseAssets
> Task :app:compressReleaseAssets
> Task :app:extractReleaseVersionControlInfo
> Task :shell:createFullJarRelease
> Task :shell:extractProguardFiles
> Task :shell:generateReleaseLintModel
> Task :shell:prepareLintJarForPublish
> Task :shell:checkReleaseAarMetadata
> Task :app:processReleaseManifestForPackage
> Task :app:generateReleaseLintVitalReportModel
> Task :shell:extractDeepLinksForAarRelease
> Task :app:processReleaseResources
> Task :shell:extractReleaseAnnotations
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :shell:mergeReleaseConsumerProguardFiles
> Task :shell:mergeReleaseJavaResource
> Task :shell:syncReleaseLibJars
> Task :shell:bundleReleaseLocalLintAar
> Task :app:expandReleaseArtProfileWildcards
> Task :shell:writeReleaseLintModelMetadata
> Task :shell:generateReleaseLintVitalModel
> Task :app:collectReleaseDependencies
> Task :app:sdkReleaseDependencyData
> Task :app:writeReleaseAppMetadata
> Task :app:writeReleaseSigningConfigVersions
> Task :shell:lintVitalAnalyzeRelease
> Task :app:lintVitalAnalyzeRelease
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:compileReleaseArtProfile
> Task :app:optimizeReleaseResources
> Task :app:packageRelease
> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
> Task :app:checkRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_3-1797829596244.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 5m 50s
80 actionable tasks: 80 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/tmp/tmp.ipd8tsaefu/slint.tgz: OK
Slint patched for the private keyboard.
Slint a7e339888d0b4067f283789df3dc60b3f446e124 with the private keyboard is in /home/runner/work/plenty-notes/plenty-notes/.household/slint.
```
