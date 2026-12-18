# household-rust-release: cancelled

- commit: 20238494283f388f801dbd102e7a0410df2b6f5d
- ref: rust
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50374907854
- time: 2026-12-18T20:10:44Z

## Errors
```
```
## End of the log
```
> Task :app:sdkReleaseDependencyData
> Task :app:processReleaseResources
> Task :app:writeReleaseAppMetadata
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :app:writeReleaseSigningConfigVersions
> Task :app:expandReleaseArtProfileWildcards
> Task :shell:lintVitalAnalyzeRelease
> Task :app:lintVitalAnalyzeRelease
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:optimizeReleaseResources
> Task :app:compileReleaseArtProfile
> Task :app:packageRelease
> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
> Task :app:checkRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1797624222151.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 6m 5s
80 actionable tasks: 80 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.

> Configure project :app
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Configure project :plenty-apps:commons
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Task :app:preBuild UP-TO-DATE
> Task :plenty-apps:commons:preBuild UP-TO-DATE
> Task :app:preFossReleaseBuild UP-TO-DATE
> Task :plenty-apps:commons:preReleaseBuild UP-TO-DATE
> Task :app:mergeFossReleaseJniLibFolders
> Task :plenty-apps:commons:mergeReleaseJniLibFolders
> Task :plenty-apps:commons:mergeReleaseNativeLibs NO-SOURCE
> Task :plenty-apps:commons:copyReleaseJniLibsProjectOnly
> Task :app:checkFossReleaseDuplicateClasses
> Task :plenty-apps:commons:dataBindingMergeDependencyArtifactsRelease
> Task :app:dataBindingMergeDependencyArtifactsFossRelease
> Task :app:generateFossReleaseResources
> Task :plenty-apps:commons:generateReleaseResources
> Task :app:packageFossReleaseResources
> Task :app:generateFossReleaseBuildConfig
> Task :app:javaPreCompileFossRelease
> Task :app:mapFossReleaseSourceSetPaths
> Task :app:createFossReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksFossRelease
> Task :app:extractProguardFiles
> Task :app:mergeFossReleaseStartupProfile
> Task :app:generateFossReleaseAssets UP-TO-DATE
> Task :app:extractFossReleaseVersionControlInfo
> Task :app:writeFossReleaseAppMetadata
> Task :app:writeFossReleaseSigningConfigVersions
> Task :plenty-apps:commons:packageReleaseResources
> Task :plenty-apps:commons:processReleaseNavigationResources
> Task :app:mergeFossReleaseNativeLibs
> Task :plenty-apps:commons:prepareReleaseArtProfile
> Task :plenty-apps:commons:javaPreCompileRelease
> Task :plenty-apps:commons:extractDeepLinksRelease
> Task :plenty-apps:commons:writeReleaseAarMetadata
> Task :plenty-apps:commons:mapReleaseSourceSetPaths

> Task :plenty-apps:commons:processReleaseManifest
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:70:5-72:31 Warning:
	uses-permission#${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION was tagged at AndroidManifest.xml:70 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:75:5-77:31 Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:75 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:118:9-121:57 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:118 to replace other declarations but no other declaration present

> Task :plenty-apps:commons:generateReleaseAssets UP-TO-DATE
> Task :plenty-apps:commons:parseReleaseLocalResources
> Task :plenty-apps:commons:mergeReleaseAssets
> Task :plenty-apps:commons:compileReleaseLibraryResources
> Task :plenty-apps:commons:dataBindingGenBaseClassesRelease
> Task :plenty-apps:commons:generateReleaseRFile
> Task :app:processFossReleaseNavigationResources

> Task :app:stripFossReleaseDebugSymbols
Unable to strip the following libraries, packaging them as they are: libandroidx.graphics.path.so. Run with --info option to learn more.

> Task :app:extractFossReleaseNativeSymbolTables
> Task :app:parseFossReleaseLocalResources
> Task :app:mergeFossReleaseNativeDebugMetadata NO-SOURCE
> Task :app:mergeFossReleaseArtProfile
> Task :app:generateFossReleaseRFile
> Task :app:checkFossReleaseAarMetadata
> Task :app:compileFossReleaseNavigationResources

> Task :app:processFossReleaseMainManifest
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/android/app/src/main/AndroidManifest.xml Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:mergeFossReleaseResources
> Task :app:processFossReleaseManifest
> Task :app:dataBindingGenBaseClassesFossRelease
> Task :app:mergeFossReleaseAssets
> Task :app:compressFossReleaseAssets
> Task :app:processFossReleaseManifestForPackage
> Task :app:processFossReleaseResources
> Task :plenty-apps:commons:kspReleaseKotlin
```
