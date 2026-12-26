import com.android.build.api.artifact.SingleArtifact
import groovy.json.JsonSlurper
import java.util.zip.ZipFile
import javax.inject.Inject
import org.gradle.process.ExecOperations
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("app.cash.licensee")
}

// One version for the whole product. The desktop crate's Cargo.toml is the single source of truth, so the Android
// versionName is read from it and the Android versionCode is derived from it, and neither can be edited here to
// disagree. The release workflow (.github/workflows/music-player-release.yml) reads the same file.
// versionCode = (major * 10000 + minor * 100 + patch) * 100 + suffix, where suffix is 99 for a plain version and N
// for MAJOR.MINOR.PATCH-alpha.N. So an alpha is below its version, and the next patch or alpha is above both. The
// workflow rejects any other version, with minor and patch at most 99 and the alpha number at most 98.
// Layout assumption: package/music-player/{android-app,desktop-app}, which the repository extraction plan keeps.
val productVersionManifest: File = rootDir.resolve("../desktop-app/Cargo.toml")
val productVersionMatch: MatchResult = run {
    if (!productVersionManifest.isFile) {
        throw GradleException("Product version source not found: $productVersionManifest")
    }
    val packageSection = productVersionManifest.readText().substringAfter("[package]").substringBefore("\n[")
    Regex("""(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)(?:-alpha\.(\d+))?"\s*$""").find(packageSection)
        ?: throw GradleException(
            "No MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N version in the [package] table of $productVersionManifest",
        )
}
val productVersionParts: List<Int> = productVersionMatch.groupValues.drop(1).take(3).map { it.toInt() }
val productAlphaNumber: Int? = productVersionMatch.groupValues[4].takeIf { it.isNotEmpty() }?.toInt()
if (productVersionParts[1] > 99 || productVersionParts[2] > 99) {
    throw GradleException("Minor and patch must be at most 99 for the derived versionCode: ${productVersionParts.joinToString(".")}")
}
if (productAlphaNumber != null && productAlphaNumber > 98) {
    throw GradleException("The alpha number must be at most 98 for the derived versionCode: $productAlphaNumber")
}
val productVersionCore: String = productVersionParts.joinToString(".")
val productVersionName: String = if (productAlphaNumber == null) productVersionCore else "$productVersionCore-alpha.$productAlphaNumber"
val productVersionCode: Int = (productVersionParts[0] * 10000 + productVersionParts[1] * 100 + productVersionParts[2]) * 100 + (productAlphaNumber ?: 99)

// Release signing comes from the environment (or a Gradle property of the same name), so a local build without the
// secrets keeps producing the debug-signed release APK it always did. The release workflow sets all four values and
// MUSIC_PLAYER_REQUIRE_RELEASE_SIGNING=true, which turns a missing key into a build failure instead of a silent
// debug-signed APK.
fun releaseSigningValue(name: String): String? =
    providers.environmentVariable(name).orNull?.takeIf { it.isNotEmpty() }
        ?: providers.gradleProperty(name).orNull?.takeIf { it.isNotEmpty() }

val releaseKeystoreFile: String? = releaseSigningValue("MUSIC_PLAYER_KEYSTORE_FILE")
val releaseKeystorePassword: String? = releaseSigningValue("MUSIC_PLAYER_KEYSTORE_PASSWORD")
val releaseKeyAlias: String? = releaseSigningValue("MUSIC_PLAYER_KEY_ALIAS")
val releaseKeyPassword: String? = releaseSigningValue("MUSIC_PLAYER_KEY_PASSWORD")
val releaseSigningValues: List<String?> =
    listOf(releaseKeystoreFile, releaseKeystorePassword, releaseKeyAlias, releaseKeyPassword)
val hasReleaseSigning: Boolean = releaseSigningValues.all { it != null }
if (!hasReleaseSigning && releaseSigningValues.any { it != null }) {
    throw GradleException(
        "Release signing is partly configured: set all of MUSIC_PLAYER_KEYSTORE_FILE, MUSIC_PLAYER_KEYSTORE_PASSWORD, " +
            "MUSIC_PLAYER_KEY_ALIAS and MUSIC_PLAYER_KEY_PASSWORD, or none of them.",
    )
}
if (!hasReleaseSigning && providers.environmentVariable("MUSIC_PLAYER_REQUIRE_RELEASE_SIGNING").orNull == "true") {
    throw GradleException("MUSIC_PLAYER_REQUIRE_RELEASE_SIGNING is true but the release signing values are not set.")
}

android {
    namespace = "dev.monochromatic.musicplayer"
    // compileSdk 37.2: the current androidx (core-ktx 1.19.1, Compose 1.13.1 from the BOM, Material3 1.5.0)
    // is compiled against API 37.1 or later, and AGP rejects compiling against anything lower
    // (checkDebugAarMetadata names six 1.13.1 artifacts needing 37.1 when the compileSdk is 37.0). 37.2 is the newest
    // stable platform installed, and AGP 9.5.3's own ToolsRevisionUtils.MAX_RECOMMENDED_COMPILE_SDK_VERSION is 37.2.
    // targetSdk 37 (the owner's Pixel 6 API level, the behavior the app opts into): API 37 adds background
    // audio hardening, and the owner's Pixel 6 (Android 17, API 37) was checked on 2026-12-02 with
    // `cmd audio set-hardening enable`, which applies those rules to every app whatever its target: playback
    // started by a media key while the app was visible kept advancing for 20 s on the home screen, paused, and
    // resumed from the background on a media key after 20 s paused, with a media3 `mediaPlayback` foreground
    // service held and no `AudioHardening` line for the app in `dumpsys audio` (the probe and its limits are in
    // doc/troubleshooting/android-17-audio-hardening-shell-commands-on-a-pixel-6.md).
    compileSdk = 37
    compileSdkMinor = 2

    defaultConfig {
        applicationId = "dev.monochromatic.musicplayer"
        // minSdk 26: the true floor (#9). The native AAudio output backend is a hard API-26 minimum
        // (the ndk crate's `audio` feature requires API 26, and the engine uses only base AAudio
        // builder/stream functions, all introduced at 26). Lint's NewApi confirms nothing in the
        // Kotlin/manifest surface gates the app higher: the MediaStore VOLUME_EXTERNAL/RELATIVE_PATH
        // (API 29) and READ_MEDIA_AUDIO (API 33) call sites are SDK_INT-guarded, and the becoming-noisy
        // receiver's RECEIVER_NOT_EXPORTED flag goes through ContextCompat (which carries the constant
        // at all levels), so 26 holds. The native .so is built at --platform 26 to match (see mise
        // build:native), so the artifact itself loads on the floor.
        minSdk = 26
        targetSdk = 37
        versionCode = productVersionCode
        versionName = productVersionName
        // On-device instrumented tests (the offline true-peak decoder needs a real MediaCodec).
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // One engine, the full-Rust AudioEngine. The media3 and hybrid build flavors
    // existed only to install all three engines side by side for the head-to-head
    // measurement comparison; that comparison is decided (the full-Rust variant
    // won decisively), so the flavor dimension is gone and this is a single app.
    // The project release key, present only when the four MUSIC_PLAYER_* signing values are set (see the top of this
    // file). Its storeType stays the PKCS12 default: the keystore the workflow restores is PKCS12, which uses one
    // password for the store and the key.
    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = file(requireNotNull(releaseKeystoreFile))
                storePassword = releaseKeystorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        getByName("debug") {
            // `-PdebugApplicationIdSuffix=.duck` installs the debug build next to the owner's release-signed app under
            // another package name, so a device test never replaces or wipes the owner's installed app and its data.
            // Without the property the debug build keeps the release package name, as the instrumented flow expects.
            providers.gradleProperty("debugApplicationIdSuffix").orNull?.let { suffix -> applicationIdSuffix = suffix }
        }
        getByName("release") {
            // R8 shrinks the 30 MB of unshrunk dex (Compose, Material 3, media3, WorkManager) to what the app
            // reaches, and resource shrinking drops the matching resources. The only keep rule the app needs is the
            // JNI one in proguard-rules.pro; the libraries ship their own consumer rules.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            // With the release key configured, sign with it. Without it, sign with the debug key so a local build
            // installs on the owner's device without a separate keystore. release is not debuggable, so ART
            // optimizes the numeric DSP loops it runs (the true-peak scan), which a debuggable build does not;
            // this is the build the owner actually runs.
            signingConfig = signingConfigs.getByName(if (hasReleaseSigning) "release" else "debug")
        }
    }

    buildFeatures {
        compose = true
    }

    // One release APK per ABI: arm64-v8a for devices and x86_64 for emulators, each carrying only its own native
    // library (about half the size of one APK that holds both). Splits are enabled for the whole project here because
    // AGP's split option is project-wide; `onVariants` below gives each variant its own outputs: every release variant
    // keeps its two ABI-filtered APKs and disables the universal one, while the debug variant keeps only the universal
    // APK renamed to app-debug.apk, because the instrumented-test flow installs app/build/outputs/apk/debug/app-debug.apk
    // by that exact name (BUILD). No universal APK is built for a release, whatever target assembles it, so every
    // release asset says which ABI it is for.
    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "x86_64")
            isUniversalApk = true
        }
    }

    // Robolectric needs the merged manifest and resources on the unit-test classpath, and ui-test-manifest (below)
    // adds the empty ComponentActivity that createComposeRule launches; without this the rule finds no activity.
    // The test documents provider is built by hand, not into the app; its sources join the unit tests so they can
    // be tested.
    sourceSets {
        getByName("test").java.srcDir("../tools/test-documents-provider/src")
    }

    testOptions {
        unitTests {
            isIncludeAndroidResources = true
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlin {
        compilerOptions {
            jvmTarget.set(JvmTarget.JVM_17)
        }
    }
}

// The 1,000,000-track Search and scale tests (D112) hold a whole synthetic library, its index and the old matcher's
// oracle copy in one JVM, which does not fit Gradle's default 512 MiB test heap.
// The serial collector is also chosen on purpose: with the default G1 collector, HotSpot's loop strip mining made every
// short counted loop (a 24-character name scan) cost about 240 ns instead of 12 ns on the development host, which made
// the timings of the index tests measure the collector, not the index.
tasks.withType<Test>().configureEach {
    // What:
    // `outputs.cacheIf { false }` keeps JUnit XML and class outputs out of Gradle's build cache for every test task.
    // Why:
    // The push check proves the suite ran by reading fresh JUnit reports after deleting old ones. A restored report
    // would look like tests of this run and could pass while no test ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // task.outputs.cacheIf(() => false);
    // ```
    outputs.cacheIf { false }
    maxHeapSize = "3g"
    // The heap tests read the heap in use before and after letting something go. By default a full collection of the
    // serial collector may leave a share of the old generation uncompacted, dead objects and all, and late in a whole
    // run that share was 10 MB: a walk's answer read as 186 bytes a song where it holds 87, and a queue as 61 bytes a
    // track where it holds 4 (2026-12-24, FolderWalkPackedListTest and QueueNumbersTest).
    jvmArgs("-XX:+UseSerialGC", "-XX:MarkSweepDeadRatio=0")
    // Test classes run side by side, each process with a heap of its own. Rented machines, 8 processors, in turns on
    // one machine (2026-12-26): the suite took 419 s and 306 s with 4 processes, and 299 s and 260 s with 8, with
    // 20 GB of 32 free at the lowest. On 4 processors 2 processes were best (185 s against 191 s with 4, 2026-12-25).
    // So 8 processes from 8 processors on, and half the processors below that.
    val processors: Int = Runtime.getRuntime().availableProcessors()
    maxParallelForks = if (processors >= 8) 8 else (processors / 2).coerceAtLeast(1)
}

// Robolectric runs each wiring test on a real Android framework jar for API 36. By default it downloads that jar
// itself at test time, outside Gradle, into ~/.m2, which needs the network on every fresh home and bypasses Gradle's
// dependency cache. This configuration lets Gradle resolve the jar like any other dependency (so an offline run works
// from a warm Gradle cache), a Sync task copies it under its Maven file name, and the tests read it from there
// through `robolectric.dependency.dir` (see `LegacyDependencyResolver` at tag robolectric-4.18.1).
// The merged manifest of the release build: the app's own lines plus every library's. MergedManifestPermissionsTest
// reads it, so a library that brings in a permission fails the unit tests.
val releaseMergedManifest: RegularFileProperty = objects.fileProperty()
androidComponents {
    onVariants(selector().withBuildType("release")) { variant ->
        releaseMergedManifest.set(variant.artifacts.get(SingleArtifact.MERGED_MANIFEST))
    }
}
tasks.withType<Test>().configureEach {
    // As an input the file also brings the manifest merge in before the tests.
    inputs.file(releaseMergedManifest).withPropertyName("releaseMergedManifest")
    jvmArgumentProviders.add(
        CommandLineArgumentProvider {
            listOf("-Dmusicplayer.test.releaseManifest=" + releaseMergedManifest.get().asFile.absolutePath)
        },
    )
}

val robolectricRuntime: Configuration = configurations.create("robolectricRuntime") {
    isCanBeConsumed = false
    isCanBeResolved = true
}

/** Directory holding the Robolectric framework jar under the file name Robolectric looks for. */
val robolectricRuntimeDir: Provider<Directory> = layout.buildDirectory.dir("robolectric-runtime")

/** Copies the resolved Robolectric framework jar into [robolectricRuntimeDir]. */
val syncRobolectricRuntime: TaskProvider<Sync> = tasks.register<Sync>("syncRobolectricRuntime") {
    from(robolectricRuntime)
    into(robolectricRuntimeDir)
}

// Exercise the same JNI callbacks as Android. The host target omits AAudio and the decoder.
// Keep the test binary outside jniLibs so APK packaging can only see the two Android ABIs.
val headingNativeDir = rootProject.layout.projectDirectory.dir("rust")
val headingHostDir = layout.buildDirectory.dir("heading-host")

// What:
// `repositoryRoot` is the checkout root above the Android Gradle island. The input file trees below are rooted there,
// so their relative paths stay the same in another checkout folder and Gradle's build cache can find the same entry.
// Why:
// A cache key that held the checkout's absolute path would miss in every other checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// const repositoryRoot = path.resolve(__dirname, '../../../..');
// ```
val repositoryRoot: File = rootProject.layout.projectDirectory.dir("../../..").asFile

// What:
// `cargoPathPackageDirectories` runs `cargo metadata --locked` for one manifest and returns the folders of every
// package whose `source` is null, which is every crate Cargo reaches by a local path, the root crate included.
// Why:
// A new path dependency in any of those manifests must add its files to both Rust tasks' inputs without a hand
// maintained list, or the build cache could restore an output made before that dependency changed.
//
// In TS you'd write (pseudocode):
// ```ts
// function cargoPathPackageDirectories(manifest: string): string[] {
//   const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--manifest-path', manifest], { cwd: dirname(manifest) }).toString());
//   return metadata.packages.filter((pkg) => pkg.source === null).map((pkg) => dirname(pkg.manifest_path));
// }
// ```
fun cargoPathPackageDirectories(manifest: File): List<File> {
    // What:
    // `providers.exec` runs Cargo and gives its standard output as text. `.get()` asks for it here, while the Gradle
    // build is configured, because the file tree's include patterns need the resulting folder names.
    // Why:
    // The metadata command must run with the same locked Cargo and toolchain that the build itself will use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadataJson = execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--manifest-path', manifest], { cwd: dirname(manifest) }).toString();
    // ```
    val metadataJson: String = providers.exec {
        commandLine(
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
            manifest.absolutePath,
        )
        workingDir = manifest.parentFile
    }.standardOutput.asText.get()
    // What:
    // `JsonSlurper().parseText` turns Cargo's JSON into nested Kotlin maps and lists; `as Map<*, *>` is a checked cast
    // to the top-level object shape.
    // Why:
    // Only the `packages` list is read, and each package's `source` and `manifest_path` fields say whether it is a
    // local path crate and where its manifest stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = JSON.parse(metadataJson) as { packages: Array<{ source: string | null; manifest_path: string }> };
    // ```
    val metadata: Map<*, *> = JsonSlurper().parseText(metadataJson) as Map<*, *>
    // What:
    // `packages` is the metadata's package array, cast from the untyped list the JSON parser produced.
    // Why:
    // Mapping it below gives one folder per local crate in the dependency graph.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packages = metadata.packages;
    // ```
    val packages: List<*> = metadata["packages"] as List<*>
    // What:
    // The chain filters packages to local path crates, maps each manifest path to its parent folder, and removes
    // duplicate folders.
    // Why:
    // The tasks fingerprint every file under those folders, so a new path dependency cannot be forgotten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...new Set(packages.filter((pkg) => pkg.source === null).map((pkg) => dirname(pkg.manifest_path)))];
    // ```
    return packages
        .map { pkg -> pkg as Map<*, *> }
        .filter { pkg -> pkg["source"] == null }
        .map { pkg -> File(pkg["manifest_path"] as String).parentFile }
        .distinct()
}

// What:
// `rustcIdentity` and `cargoIdentity` are the full `-vV` banners of the compiler and Cargo the tasks will actually
// run; `rustToolchainIdentity` joins them into one task input.
// Why:
// Changing `RUSTUP_TOOLCHAIN`, the default toolchain, or the installed compiler must run the cached tasks again. The
// banners carry the release, commit hash, host triple and LLVM version, without any checkout path.
//
// In TS you'd write (pseudocode):
// ```ts
// const rustcIdentity = execFileSync('rustc', ['-vV']).toString().trim();
// const cargoIdentity = execFileSync('cargo', ['-vV']).toString().trim();
// const rustToolchainIdentity = `${rustcIdentity}\n${cargoIdentity}`;
// ```
val rustcIdentity: Provider<String> = providers.exec {
    commandLine("rustc", "-vV")
}.standardOutput.asText.map { text -> text.trim() }
val cargoIdentity: Provider<String> = providers.exec {
    commandLine("cargo", "-vV")
}.standardOutput.asText.map { text -> text.trim() }
val rustToolchainIdentity: Provider<String> = providers.provider {
    "${rustcIdentity.get()}\n${cargoIdentity.get()}"
}

// What:
// `rustHostTarget` reads the `host:` line from `rustc -vV`, for example `x86_64-unknown-linux-gnu`.
// Why:
// Both Cargo commands build for the host target by default, and declaring it as a task input makes a target change
// part of the cache key.
//
// In TS you'd write (pseudocode):
// ```ts
// const hostTarget = rustcIdentity.split('\n').find((line) => line.startsWith('host: '))!.slice('host: '.length);
// ```
val rustHostTarget: Provider<String> = rustcIdentity.map { identity ->
    // What:
    // `lineSequence().firstOrNull` finds the one banner line that starts with `host: `, or null when none does.
    // Why:
    // `?: throw` stops the build with the missing line named instead of fingerprinting an empty target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = identity.split('\n').find((entry) => entry.startsWith('host: '));
    // if (line === undefined) throw new GradleException('rustc -vV named no host target');
    // ```
    val hostLine: String = identity.lineSequence().firstOrNull { line -> line.startsWith("host: ") }
        ?: throw GradleException("rustc -vV named no host target")
    // What:
    // `removePrefix(...).trim()` strips the label and stray whitespace from the host triple.
    // Why:
    // The task input then holds only the triple, for example `x86_64-unknown-linux-gnu`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hostLine.slice('host: '.length).trim();
    // ```
    hostLine.removePrefix("host: ").trim()
}

// What:
// `rustEnvironmentInputNames` lists the environment variables Cargo, rustc and the host C toolchain read when they
// decide what to compile; `rustEnvironmentInputs` maps each name to its current value, with an empty string for an
// unset one.
// Why:
// A changed flag or wrapper must rerun the task, and an absent variable must fingerprint differently from a set one.
// Signing and other secrets are left out because they do not change these outputs and must never reach a cache key.
//
// In TS you'd write (pseudocode):
// ```ts
// const names = ['RUSTUP_TOOLCHAIN', 'RUSTC', 'RUSTFLAGS', ...];
// const values = Object.fromEntries(names.map((name) => [name, process.env[name] ?? '']));
// ```
val rustEnvironmentInputNames: List<String> = listOf(
    "RUSTUP_TOOLCHAIN",
    "RUSTC",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_BUILD_RUSTFLAGS",
    "CARGO_BUILD_RUSTC",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "CARGO_BUILD_TARGET",
    "CARGO_PROFILE_RELEASE_OPT_LEVEL",
    "CARGO_PROFILE_RELEASE_DEBUG",
    "CARGO_PROFILE_RELEASE_LTO",
    "CARGO_PROFILE_RELEASE_CODEGEN_UNITS",
    "CARGO_PROFILE_RELEASE_STRIP",
    "CARGO_PROFILE_RELEASE_PANIC",
    "CARGO_PROFILE_DEV_OPT_LEVEL",
    "CARGO_PROFILE_DEV_DEBUG",
    "CARGO_PROFILE_DEV_LTO",
    "CARGO_PROFILE_DEV_CODEGEN_UNITS",
    "CARGO_PROFILE_DEV_STRIP",
    "CARGO_PROFILE_DEV_PANIC",
    "CC",
    "AR",
    "CFLAGS",
    "CXXFLAGS",
    "LDFLAGS",
)
val rustEnvironmentInputs: Provider<Map<String, String>> = providers.provider {
    // What:
    // `associateWith` builds one map entry per environment name, reading the value through Gradle's provider API.
    // Why:
    // Reading at input snapshot time matches the environment the task actually runs with, and `orNull ?: ""` gives a
    // stable value when the variable is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(names.map((name) => [name, process.env[name] ?? '']));
    // ```
    rustEnvironmentInputNames.associateWith { name -> providers.environmentVariable(name).orNull ?: "" }
}

// What:
// `musicPlayerRustFeatures` reads the comma separated `musicPlayerRustFeatures` Gradle property into a list of Cargo
// feature names, empty when the property is unset.
// Why:
// Features change the compiled host library and the generated bindings, so both tasks declare the list as an input
// and pass it to Cargo.
//
// In TS you'd write (pseudocode):
// ```ts
// const musicPlayerRustFeatures = (gradleProperty('musicPlayerRustFeatures') ?? '').split(',').map((word) => word.trim()).filter(Boolean);
// ```
val musicPlayerRustFeatures: List<String> =
    (providers.gradleProperty("musicPlayerRustFeatures").orNull ?: "")
        .split(",")
        .map { feature -> feature.trim() }
        .filter { feature -> feature.isNotEmpty() }

// What:
// `pathDependencyDirectories` is the folder of each local crate `cargo metadata` found for the Android Rust crate.
// `rustSourceInputs` is one file tree rooted at the checkout root holding every file of those crates except their
// `target` folders, plus the repository Cargo configuration.
// Why:
// Gradle fingerprints paths relative to the tree's root, so all checkouts share one key, and every path dependency's
// sources, manifests and build scripts are declared together.
//
// In TS you'd write (pseudocode):
// ```ts
// const directories = cargoPathPackageDirectories(manifest);
// const tree = fileTree(repositoryRoot, { include: [...directories.map((dir) => `${relative(repositoryRoot, dir)}/**`), '.cargo/config.toml'], exclude: ['**/target/**'] });
// ```
val pathDependencyDirectories: List<File> = cargoPathPackageDirectories(headingNativeDir.file("Cargo.toml").asFile)
val pathDependencyTopLevelFiles: FileCollection = files(pathDependencyDirectories.flatMap { directory ->
    listOf("Cargo.toml", "Cargo.lock", "build.rs", "uniffi.toml")
        .map { name -> File(directory, name) }
        .filter { file -> file.isFile }
})
val rustSourceInputs: FileTree = fileTree(repositoryRoot) {
    pathDependencyDirectories.forEach { directory ->
        // What:
        // `relativeTo(...).invariantSeparatorsPath` turns each crate folder into a slash separated path below the
        // checkout root.
        // Why:
        // An include pattern rooted at the checkout keeps the crate's own folder name in the fingerprint.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relativePath = path.relative(repositoryRoot, directory).replaceAll('\\', '/');
        // ```
        val relativePath: String = directory.relativeTo(repositoryRoot).invariantSeparatorsPath
        include("$relativePath/*")
        include("$relativePath/**")
        include("$relativePath/**/*")
    }
    include(".cargo/config.toml")
    exclude("**/target/**")
}

// What:
// `uniffiBindgenSourceInputs` is the file tree of the generator crate whose binary produces the Kotlin bindings.
// Why:
// A change to the generator's source, manifest or lock must invalidate the generated Kotlin, and its own target
// folder is not an input.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatorTree = fileTree(repositoryRoot, { include: ['package/music-player/android-app/uniffi-bindgen/src/**', 'package/music-player/android-app/uniffi-bindgen/Cargo.toml', 'package/music-player/android-app/uniffi-bindgen/Cargo.lock'] });
// ```
val uniffiBindgenSourceInputs: FileTree = fileTree(repositoryRoot) {
    include("package/music-player/android-app/uniffi-bindgen/src/*")
    include("package/music-player/android-app/uniffi-bindgen/src/**/*")
    include("package/music-player/android-app/uniffi-bindgen/Cargo.toml")
    include("package/music-player/android-app/uniffi-bindgen/Cargo.lock")
}

/**
 * Runs UniFFI's Kotlin JNI generator from the Android Rust crate and writes the generated Kotlin
 * into [outputDir]. Its inputs are the Rust sources and manifests the generator parses; the
 * generated directory is registered as a Kotlin source directory for every variant.
 *
 * The task is cacheable: Gradle keys the output by [sources], [rustToolchain], [hostTarget], [profile], [features]
 * and [cargoEnvironment], and restores it without running Cargo when all of them match.
 */
@CacheableTask
abstract class GenerateUniffiKotlinTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Files and directories the generated Kotlin is derived from, fingerprinted by checkout relative path. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** The actual Rust compiler and Cargo banners, including the toolchain name, release and host. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** The host triple the source parser and Cargo target by default. */
    @get:Input
    abstract val hostTarget: Property<String>

    /** Cargo profile the generator binary is built with. */
    @get:Input
    abstract val profile: Property<String>

    /** Cargo features passed to the binding generator's source crate. */
    @get:Input
    abstract val features: ListProperty<String>

    /** Values of the environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Relative manifest path of the generator crate, from [rustDirectory]. */
    @get:Input
    abstract val bindgenManifestPath: Property<String>

    /** Directory of the Android Rust crate, which the generator's `cargo metadata` call reads. */
    @get:Internal
    abstract val rustDirectory: DirectoryProperty

    /** Directory that receives the generated Kotlin package. */
    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    /** Deletes the previous output and regenerates it from the current Rust sources. */
    @TaskAction
    fun generate() {
        // What:
        // `outputDir.get().asFile` reads the task's writable output folder, then empties and ensures it exists.
        // Why:
        // The generator writes into an empty folder, and deleting stale files keeps the cached directory complete.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = outputDir.get().asFile;
        // output.deleteRecursively();
        // output.mkdirs();
        // ```
        val output = outputDir.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        // What:
        // `arguments` is the Cargo command line after the program name; `bindgenManifestPath` is relative so it keeps
        // the same value in another checkout.
        // Why:
        // `cargo run` builds and runs the locked generator; each feature adds one `--features` option before the source
        // and output arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['run', '--locked', '--release', '--manifest-path', bindgenManifestPath.get(), '--', 'bindings'];
        // for (const feature of features.get()) args.push('--features', feature);
        // args.push('src:musicplayer-native', output.absolutePath);
        // ```
        val arguments = mutableListOf(
            "run",
            "--locked",
            "--release",
            "--manifest-path",
            bindgenManifestPath.get(),
            "--",
            "bindings",
        )
        for (feature in features.get()) {
            arguments.add("--features")
            arguments.add(feature)
        }
        arguments.add("src:musicplayer-native")
        arguments.add(output.absolutePath)
        // What:
        // `execOperations.exec` runs Cargo in the Android Rust crate folder with that argument list.
        // Why:
        // The generator resolves the crate and its path dependencies with `cargo metadata` from this working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // execFileSync('cargo', args, { cwd: rustDirectory.get().asFile, stdio: 'inherit' });
        // ```
        execOperations.exec {
            workingDir = rustDirectory.get().asFile
            commandLine(listOf("cargo") + arguments)
        }
    }
}

// What:
// `BuildHeadingHostTask` compiles the host cdylib the Robolectric wiring tests load into a declared output file,
// keeping Cargo's target folder as local state separate from that output.
// Why:
// Gradle restores only the declared library from its cache. Keeping Cargo's target folder separate means a restore
// cannot overwrite Cargo's own output while its stale fingerprint still claims an older compile, so an old library
// cannot pass for a new one.
//
// In TS you'd write (pseudocode):
// ```ts
// class BuildHeadingHostTask extends DefaultTask {
//   @InputFiles @PathSensitive(Relative) sources!: FileCollection;
//   @Input rustToolchain!: string;
//   @Input hostTarget!: string;
//   @Input profile!: string;
//   @Input features!: string[];
//   @Input cargoEnvironment!: Record<string, string>;
//   @Input libraryFileName!: string;
//   @Internal rustDirectory!: Directory;
//   @LocalState cargoTargetDirectory!: Directory;
//   @OutputFile outputLibrary!: File;
//   @TaskAction build(): void { /* run cargo, then copy the library */ }
// }
// ```
@CacheableTask
abstract class BuildHeadingHostTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Files and directories the host library is compiled from, fingerprinted by checkout relative path. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** The actual Rust compiler and Cargo banners, including the toolchain name, release and host. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** The host triple Cargo builds for by default. */
    @get:Input
    abstract val hostTarget: Property<String>

    /** Cargo profile folder whose library is copied to the output. */
    @get:Input
    abstract val profile: Property<String>

    /** Cargo features enabled on the Android Rust crate for the host build. */
    @get:Input
    abstract val features: ListProperty<String>

    /** Values of the environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Platform file name of the host library, for example `libmusicplayer_native.so`. */
    @get:Input
    abstract val libraryFileName: Property<String>

    /** Directory of the Android Rust crate, where Cargo runs. */
    @get:Internal
    abstract val rustDirectory: DirectoryProperty

    /** Cargo's own target folder, written locally and cleaned when this task is restored from cache. */
    @get:LocalState
    abstract val cargoTargetDirectory: DirectoryProperty

    /** The host cdylib copied out of the Cargo target folder for the tests to load. */
    @get:OutputFile
    abstract val outputLibrary: RegularFileProperty

    /** Compiles the host library and copies it to [outputLibrary]. */
    @TaskAction
    fun build() {
        // What:
        // `targetDirectory` and `library` read the local Cargo target folder and the declared output file; the output
        // is created empty before Cargo runs.
        // Why:
        // A failed compile must not leave an older library standing at the output path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targetDirectory = cargoTargetDirectory.get().asFile;
        // const library = outputLibrary.get().asFile;
        // library.parentFile.mkdirs();
        // library.delete();
        // ```
        val targetDirectory = cargoTargetDirectory.get().asFile
        val library = outputLibrary.get().asFile
        library.parentFile.mkdirs()
        library.delete()
        // What:
        // `arguments` builds the locked library into the local target folder; each feature adds one `--features`
        // option.
        // Why:
        // `--target-dir` keeps Cargo's intermediate files and fingerprints away from the Gradle restored output file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['build', '--locked', '--lib', '--target-dir', targetDirectory.absolutePath];
        // for (const feature of features.get()) args.push('--features', feature);
        // ```
        val arguments = mutableListOf(
            "build",
            "--locked",
            "--lib",
            "--target-dir",
            targetDirectory.absolutePath,
        )
        for (feature in features.get()) {
            arguments.add("--features")
            arguments.add(feature)
        }
        // What:
        // `execOperations.exec` runs Cargo in the Android Rust crate folder.
        // Why:
        // Both the crate and its path dependencies resolve from that folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // execFileSync('cargo', args, { cwd: rustDirectory.get().asFile, stdio: 'inherit' });
        // ```
        execOperations.exec {
            workingDir = rustDirectory.get().asFile
            commandLine(listOf("cargo") + arguments)
        }
        // What:
        // `builtLibrary` is the file Cargo wrote under the profile folder; copying it to `library` makes the cached
        // output separate from Cargo's target folder.
        // Why:
        // The tests read the declared output path, and a cache restore can replace only that copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const builtLibrary = path.join(targetDirectory, profile.get(), libraryFileName.get());
        // if (!existsSync(builtLibrary)) throw new GradleException(...);
        // copyFileSync(builtLibrary, library);
        // ```
        val builtLibrary = targetDirectory.resolve(profile.get()).resolve(libraryFileName.get())
        if (!builtLibrary.isFile) {
            throw GradleException("cargo build produced no host library at $builtLibrary")
        }
        builtLibrary.copyTo(library, overwrite = true)
    }
}

// Generates the shared Search Kotlin bindings from search-core's UniFFI surface. The generated
// files are never rewritten; the generator's own settings come from search-core/uniffi.toml.
val generateUniffiKotlin: TaskProvider<GenerateUniffiKotlinTask> = tasks.register<GenerateUniffiKotlinTask>("generateUniffiKotlin") {
    rustDirectory.set(headingNativeDir)
    sources.from(rustSourceInputs, pathDependencyTopLevelFiles, uniffiBindgenSourceInputs)
    rustToolchain.set(rustToolchainIdentity)
    hostTarget.set(rustHostTarget)
    profile.set("release")
    features.set(musicPlayerRustFeatures)
    cargoEnvironment.set(rustEnvironmentInputs)
    bindgenManifestPath.set("../uniffi-bindgen/Cargo.toml")
    outputDir.set(layout.buildDirectory.dir("generated/uniffi/kotlin"))
}

val buildHeadingHost: TaskProvider<BuildHeadingHostTask> = tasks.register<BuildHeadingHostTask>("buildHeadingHost") {
    rustDirectory.set(headingNativeDir)
    sources.from(rustSourceInputs, pathDependencyTopLevelFiles)
    rustToolchain.set(rustToolchainIdentity)
    hostTarget.set(rustHostTarget)
    profile.set("debug")
    features.set(musicPlayerRustFeatures)
    cargoEnvironment.set(rustEnvironmentInputs)
    libraryFileName.set(System.mapLibraryName("musicplayer_native"))
    cargoTargetDirectory.set(layout.buildDirectory.dir("heading-host-cargo"))
    outputLibrary.set(headingHostDir.map { it.file("debug/" + System.mapLibraryName("musicplayer_native")) })
}

tasks.withType<Test>().configureEach {
    dependsOn(syncRobolectricRuntime, buildHeadingHost)
    systemProperty("musicplayer.test.headingLibrary", headingHostDir.get()
        .file("debug/" + System.mapLibraryName("musicplayer_native")).asFile.absolutePath)
    inputs.files(buildHeadingHost)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
    // Robolectric reaches internal OpenJDK classes (for example jdk.internal.access.SharedSecrets, which the first
    // run failed on) and the JVM refuses that on Java 17 and later without these flags; the list is the one under
    // "Running with Java 17 and higher" on robolectric.org/getting-started.
    jvmArgs(
        "--add-opens=java.base/java.lang=ALL-UNNAMED",
        "--add-opens=java.base/java.util=ALL-UNNAMED",
        "--add-opens=java.base/java.io=ALL-UNNAMED",
        "--add-opens=java.base/java.net=ALL-UNNAMED",
        "--add-opens=java.base/java.security=ALL-UNNAMED",
        "--add-opens=java.base/java.text=ALL-UNNAMED",
        "--add-opens=java.base/jdk.internal.access=ALL-UNNAMED",
        "--add-opens=java.desktop/java.awt.font=ALL-UNNAMED",
        "--add-opens=jdk.compiler/com.sun.tools.javac.api=ALL-UNNAMED",
    )
}

dependencies {

    val composeBom = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    // Material3 comes from the BOM. It was pinned to 1.5.0-beta01 while the Material standard ButtonGroup API
    // existed only in the pre-release 1.5.0 line; the 2026.12.00 stable BOM resolves 1.5.0, whose ButtonGroup the
    // app uses, so the pre-release pin and its reason are gone.
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.core:core-ktx:1.19.1")
    // Installs the APK's baseline profile on first launch, so an installation outside a store is compiled too.
    implementation("androidx.profileinstaller:profileinstaller:1.4.0")
    // Jetpack WindowManager reports the window's FoldingFeature (a vertical fold or hinge, its bounds and occlusion),
    // which D110 names as the crease source. The Compose BOM does not manage it. 1.5.1 is the newest stable release of
    // the 1.5.0 line Compose UI already resolves transitively (see `:app:dependencies --configuration
    // debugRuntimeClasspath`), so this declaration adds no new artifact, and it lets the app call the API without
    // relying on the transitive edge.
    implementation("androidx.window:window:1.5.1")
    debugImplementation("androidx.compose.ui:ui-tooling")

    // Host JVM unit tests for the pure-logic `core` package (ported from the
    // desktop's `_tests.rs` vectors). These run via testDebugUnitTest with no device.
    testImplementation("junit:junit:4.13.2")

    // Host JVM Compose wiring tests (src/test/.../wiring): the real track list pane and player host rendered
    // under Robolectric with the Compose test rule, so the Compose-boundary wiring that no pure function can
    // reach is tested without an emulator. Robolectric is pinned to 4.18.1, the newest release. Its
    // `DefaultSdkProvider.java` (robolectric-4.18.1-sources.jar) maps API 36 to the runtime jar
    // android-all-instrumented 16-robolectric-13921718-2-i7 and API 37 to 17-robolectric-16653203-i7, both for
    // JDK 21 or newer. The tests render at API 36 rather than at the app's targetSdk 37: under the API 37 jar the
    // pixel captures they compare drift, and 10 of the 1,385 tests failed in a full run with `sdk=37` in
    // robolectric.properties (see that file and
    // doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md).
    // The Compose test artifacts take their version from the BOM above; ui-test-manifest is debug-only because it
    // adds a test activity to the manifest that the release APK must not carry.
    testImplementation("org.robolectric:robolectric:4.18.1")
    // The API 36 framework jar of that release, with the exact version string it derives (Android version,
    // Robolectric build, preinstrumented version 7); resolved through Gradle for the offline-capable run above.
    "robolectricRuntime"("org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")

    // On-device instrumented tests (the RustEngine and the native decode/true-peak
    // bridge drive real MediaStore content and the native .so, which only exist on a
    // device, so they run with connectedDebugAndroidTest, not the host JVM). runner is
    // pinned >= 1.7.0 because the older runner crashes on Android 15/16
    // (InputManager.getInstance removed); Espresso is deliberately NOT pulled in, so
    // the Compose BOM's transitive Espresso 3.5.0 cannot crash here.
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")

    // The session layer (MediaSessionService, MediaSession, MediaController) plus
    // media3-common (SimpleBasePlayer): it projects the AudioEngine to the system
    // notification/lockscreen. media3-session api-depends on media3-common, so
    // SimpleBasePlayer comes along transitively. This is the only media3 artifact the
    // app uses; the full-Rust engine never touches ExoPlayer.
    implementation("androidx.media3:media3-session:1.11.1")

    // WorkManager backs the charging+idle background peak sweep (PeakSweepWorker): it
    // pre-measures the library's true peaks so playback rarely hits an uncached track.
    // CoroutineWorker lives in work-runtime; the -ktx artifact has been empty since 2.7.
    implementation("androidx.work:work-runtime:2.12.0")

    // On-device WorkManager test harness: TestListenableWorkerBuilder runs the sweep
    // worker's real doWork against the installed library and cache file (see
    // PeakSweepWorkerTest), the same way the engine is verified on a device.
    androidTestImplementation("androidx.work:work-testing:2.12.0")
    // The charging job's tests on the JVM drive it through WorkManager's test driver.
    testImplementation("androidx.work:work-testing:2.12.0")
}

// region Third-party license notices
// Every APK carries assets/THIRD-PARTY-LICENSES.txt, which the Licenses row of Settings shows: the license notices of
// the app, its Android libraries and its native Rust library. The android-app `notices` task writes the file
// into build/third-party-licenses/ (it runs licenseeAndroidRelease and collectAndroidLibraryNotices below, then
// cargo-about over rust/); the build packages it. Decision and allow-list: doc/decision/music-player-third-party-licenses.md.

// Only the Apache License 2.0 is allowed: every one of the 121 libraries in the release runtime classpath uses it
// (licensee report, 2026-10-15), it is compatible with the app's LGPL-3.0-or-later, and the notices task carries its
// full text. A library under any other license fails licenseeAndroidRelease (and so the notices task and the release)
// until someone checks that the license can be combined with LGPL-3.0-or-later and adds its text to the notices.
licensee {
    allow("Apache-2.0")
}

/** Where the notices task writes the APK's license notices and the NOTICE files collected below. */
val thirdPartyLicensesDir: Provider<Directory> = layout.buildDirectory.dir("third-party-licenses")

/**
 * Copies the NOTICE files of the release libraries into one text file. Section 4(d) of the Apache License 2.0 asks
 * that a NOTICE file shipped with a work travels with its redistribution, and the notices task adds this file to the
 * APK's license notices. The libraries are read through their Java resources (the files beside the classes,
 * META-INF included), because APK packaging drops META-INF/NOTICE* files. The configuration is looked up when the
 * task is configured: AGP creates releaseRuntimeClasspath after this script has run.
 */
val collectAndroidLibraryNotices = tasks.register("collectAndroidLibraryNotices") {
    description = "Collect the META-INF NOTICE files of the release libraries into build/third-party-licenses"
    val releaseLibraryResources: ArtifactCollection = configurations.getByName("releaseRuntimeClasspath").incoming
        .artifactView {
            attributes {
                attribute(Attribute.of("artifactType", String::class.java), "android-java-res")
            }
        }
        .artifacts
    inputs.files(releaseLibraryResources.artifactFiles)
    val output = thirdPartyLicensesDir.map { it.file("android-library-notices.txt") }
    outputs.file(output)
    doLast {
        val noticeName = Regex("""(^|/)META-INF/(.+/)?NOTICE[^/]*$""", RegexOption.IGNORE_CASE)
        val sections = releaseLibraryResources.artifacts.sortedBy { it.id.componentIdentifier.displayName }
            .flatMap { artifact ->
                val file = artifact.file
                val notices: List<Pair<String, String>> = when {
                    file.isDirectory -> file.walkTopDown().filter { it.isFile }
                        .map { it.relativeTo(file).invariantSeparatorsPath to it }
                        .filter { (path, _) -> noticeName.containsMatchIn(path) }
                        .map { (path, notice) -> path to notice.readText() }.toList()
                    file.isFile -> ZipFile(file).use { zip ->
                        zip.entries().asSequence().filter { !it.isDirectory && noticeName.containsMatchIn(it.name) }
                            .map { entry -> entry.name to zip.getInputStream(entry).use { it.readBytes().decodeToString() } }
                            .toList()
                    }
                    else -> emptyList()
                }
                notices.map { (path, text) ->
                    "${artifact.id.componentIdentifier.displayName}: $path\n\n${text.trim()}\n"
                }
            }
        val target = output.get().asFile
        target.parentFile.mkdirs()
        target.writeText(sections.joinToString("\n"))
        logger.lifecycle(
            "Collected ${sections.size} NOTICE files from ${releaseLibraryResources.artifacts.size} release libraries " +
                "into $target",
        )
    }
}

/**
 * Puts the license notices into the APK as assets/THIRD-PARTY-LICENSES.txt, for every variant. With
 * MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true (the release workflow) a missing notice file fails the build;
 * otherwise a local build packages a short note saying how to write the notices.
 */
abstract class ThirdPartyLicensesAssetTask : DefaultTask() {
    /** The notice file the notices task writes; it may be absent in a development build. */
    @get:InputFiles
    abstract val notices: ConfigurableFileCollection

    /** Whether a missing notice file fails the build. */
    @get:Input
    abstract val required: Property<Boolean>

    /** The generated assets directory AGP adds to the release variant. */
    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    /** Copies the notices, or writes the note, into [outputDirectory]. */
    @TaskAction
    fun write() {
        val source = notices.files.firstOrNull { it.isFile }
        if (source == null && required.get()) {
            throw GradleException(
                "MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES is true, but ${notices.files.joinToString()} does not " +
                    "exist. Write it with `pants --no-pantsd export-codegen //package/music-player/android-app:notices` before building.",
            )
        }
        val text = source?.readText() ?: (
            "This build of Music Player for Android carries no third-party license notices.\n" +
                "Release builds include them: run `pants --no-pantsd export-codegen //package/music-player/android-app:notices` before the\n" +
                "release build. Every release also ships them as a separate file next to the APK.\n"
            )
        if (source != null && !text.contains("Android libraries (")) {
            throw GradleException("$source lists no Android library, so it is not a notice file of the notices task.")
        }
        val directory = outputDirectory.get().asFile
        directory.deleteRecursively()
        directory.mkdirs()
        directory.resolve("THIRD-PARTY-LICENSES.txt").writeText(text)
    }
}

val thirdPartyLicensesAsset = tasks.register<ThirdPartyLicensesAssetTask>("thirdPartyLicensesAsset") {
    notices.from(thirdPartyLicensesDir.map { it.file("THIRD-PARTY-LICENSES.txt") })
    required.set(providers.environmentVariable("MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES").map { it == "true" }.orElse(false))
}

// Every variant carries the asset: the Licenses row of Settings opens it, so a debug build and the instrumented tests
// need a file there too. Without the notices task's output it holds the short note, and only a build that sets
// MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true (the release workflow) fails on a missing file.
androidComponents {
    onVariants { variant ->
        variant.sources.kotlin?.addGeneratedSourceDirectory(generateUniffiKotlin, GenerateUniffiKotlinTask::outputDir)
        val release = variant.buildType == "release"
        for (output in variant.outputs) {
            val universal = output.filters.isEmpty()
            output.enabled.set(if (release) !universal else universal)
            if (!release && universal) {
                output.outputFileName.set("app-debug.apk")
            }
        }
        variant.sources.assets?.addGeneratedSourceDirectory(thirdPartyLicensesAsset, ThirdPartyLicensesAssetTask::outputDirectory)
    }
}
// endregion
