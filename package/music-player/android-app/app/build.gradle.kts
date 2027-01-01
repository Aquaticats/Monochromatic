import com.android.build.api.artifact.SingleArtifact
import groovy.json.JsonSlurper
import java.io.ByteArrayOutputStream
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

    lint {
        // Generated Kotlin is output of compose-from-slint, not app source; detekt reads only app/src for the same reason.
        checkGeneratedSources = false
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
        // What:     `getByName("main").res.srcDir(...)` adds the shared Roboto Flex resource folder to the app.
        // Why:      Compose loads it as `R.font.roboto_flex`, so every text draws the bundled font (D218).
        getByName("main").res.srcDir("../../../font/roboto-flex/android-res")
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

// On a rented 4-processor, 16 GB machine on 2026-12-26, with 4 processes and the old 3 GiB heap, sampling heap use
// every 20 ms put the highest peak by test class at 763,992,576 bytes (729 MiB) in KnownLevelsAnswerRunsHeapTest;
// all processes together peaked at 7,056 MB of RSS (6,690 MB used by the system). 1 GiB leaves about 260 MiB above
// that class peak, and the 1 GiB arm peaked at 6,459 MB of RSS with all processes together.
// The serial collector stays because the timed tests (PackedTracksBuildSpeedTest, FolderNameRowsGrowthTest,
// PackedTracksCostTest) still time short counted loops, which G1's loop strip mining slowed about twentyfold on the
// development host. The heap tests count live bytes from the class histogram, which holds no dead room, so the
// collector may leave some.
tasks.withType<Test>().configureEach {
    // Test reports are the evidence that this run ran its tests, so no test task takes them from the cache.
    outputs.cacheIf { false }
    maxHeapSize = "1g"
    jvmArgs("-XX:+UseSerialGC")
    // Test classes run side by side, each process with a heap of its own. Rented 4-processor, 16 GB machine, in turns
    // on one machine (2026-12-26): the test task took 435.5 s and 430.2 s with 3 g and 2 processes, and 343.8 s and
    // 344.4 s with 1 g and 4 processes, a ratio of 0.789 to 0.801. So 4 processors give 4 processes, fewer than 4 give
    // half, and 8 processors on still give 8; more than 8 was not measured.
    val processors: Int = Runtime.getRuntime().availableProcessors()
    maxParallelForks = if (processors >= 8) 8 else if (processors >= 4) processors else (processors / 2).coerceAtLeast(1)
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

// What:     `verifyReleaseBaselineProfile` checks that the baseline profile R8 rewrote for the release APK names a
//           method of the rows each list draws.
// Why:      A profile that lost the row code compiles only the cold start, and the rows run interpreted again; the check
//           reads the built profile and the R8 mapping, so a renamed method still passes through its source file.
//
// In TS you'd write (pseudocode):
// ```ts
// const verifyReleaseBaselineProfile = tasks.register('verifyReleaseBaselineProfile', () => {
//   exec('node bin/verify-built-baseline-profile.ts', [builtProfile, mapping]);
// });
// ```
val verifyReleaseBaselineProfile: TaskProvider<Task> = tasks.register("verifyReleaseBaselineProfile") {
    description = "Fails when the release baseline profile names no row code of the song list, folder list or Search."
    dependsOn("minifyReleaseWithR8", "mergeReleaseComposeMapping")
    /** Profile text after R8 renamed the rules to the methods of the shipped dex. */
    val builtProfile = layout.buildDirectory.file("intermediates/r8_art_profile/release/minifyReleaseWithR8/baseline-prof.txt")
    /** R8's name map, from the original classes and methods to the shipped names. */
    val mappingFile = layout.buildDirectory.file("outputs/mapping/release/mapping.txt")
    inputs.file(builtProfile)
    inputs.file(mappingFile)
    doLast {
        val output = providers.exec {
            commandLine(
                "node",
                rootProject.file("bin/verify-built-baseline-profile.ts").absolutePath,
                builtProfile.get().asFile.absolutePath,
                mappingFile.get().asFile.absolutePath,
            )
        }
        val result = output.result.get()
        val text = output.standardOutput.asText.get().trim()
        if (text.isNotEmpty()) logger.lifecycle(text)
        result.assertNormalExitValue()
    }
}
tasks.matching { it.name == "compileReleaseArtProfile" }.configureEach {
    dependsOn(verifyReleaseBaselineProfile)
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
// `repositoryRoot` is the checkout root above the Android Gradle island. A file tree rooted here keeps every input
// path relative to the checkout, so another checkout folder shares Gradle's build cache entry.
//
// In TS you'd write (pseudocode):
// ```ts
// const repositoryRoot = path.resolve(__dirname, '../../../..');
// ```
val repositoryRoot: File = rootProject.layout.projectDirectory.dir("../../..").asFile

// What:
// `cargoMetadata` runs the locked metadata command and returns its JSON; the caller runs it only while a Rust task's
// inputs are resolved, not while Gradle configures unrelated tasks.
// Why:
// Local crates come from Cargo's own resolution instead of a maintained list.
//
// In TS you'd write (pseudocode):
// ```ts
// const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--manifest-path', manifest], { cwd: dirname(manifest) }).toString());
// ```
fun cargoMetadata(manifest: File): String = providers.exec {
    commandLine("cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", manifest.absolutePath)
    workingDir = manifest.parentFile
}.standardOutput.asText.get()

// What:
// `crateInputs` returns one file tree rooted at the checkout holding every file below the named crate folders except
// `target`, plus `.cargo/config.toml`.
// Why:
// Every path crate is fingerprinted by checkout relative path, so a new path dependency cannot be forgotten and a
// changed crate file reruns both Rust tasks.
//
// In TS you'd write (pseudocode):
// ```ts
// const tree = fileTree(repositoryRoot, { include: [...directories.map((d) => `${relative(d)}/**`), '.cargo/config.toml'], exclude: ['**/target/**'] });
// ```
fun crateInputs(directories: List<File>): FileTree = fileTree(repositoryRoot) {
    directories.forEach { directory ->
        // What: `invariantSeparatorsPath` gives the folder as slash-separated text below the checkout root.
        // In TS: `path.relative(repositoryRoot, directory).replaceAll('\\', '/')`.
        include("${directory.relativeTo(repositoryRoot).invariantSeparatorsPath}/**")
    }
    include(".cargo/config.toml")
    exclude("**/target/**")
}

// What:
// `pathCrateDirectories` reads the local crate folders from `cargo metadata` lazily; `pathCrateInputs` and
// `kotlinInputs` are the trees both tasks and the Kotlin task take.
// Why:
// The generator crate is a separate workspace, so only the Kotlin task includes it.
//
// In TS you'd write (pseudocode):
// ```ts
// const pathCrateDirectories = provider(() => JSON.parse(cargoMetadata(manifest)).packages.filter((p) => p.source === null).map((p) => dirname(p.manifest_path)));
// ```
val rustManifest: File = headingNativeDir.file("Cargo.toml").asFile
val pathCrateDirectories: Provider<List<File>> = providers.provider {
    val packages = (JsonSlurper().parseText(cargoMetadata(rustManifest)) as Map<*, *>)["packages"] as List<*>
    packages
        .map { pkg -> pkg as Map<*, *> }
        .filter { pkg -> pkg["source"] == null }
        .map { pkg -> File(pkg["manifest_path"] as String).parentFile }
        .distinct()
}
val pathCrateInputs: Provider<FileTree> = pathCrateDirectories.map { directories -> crateInputs(directories) }
val kotlinInputs: Provider<FileTree> = pathCrateDirectories.map { directories ->
    crateInputs(directories + rootProject.layout.projectDirectory.dir("uniffi-bindgen").asFile)
}

// What:
// `kotlinBindgenInputs` is the generator's own source: its code, its manifest, its lock and the checkout's Cargo settings.
// Why:
// Nothing of the app belongs here. The generator reads the app's crates when it runs, not when it is built, so a changed
// crate leaves the built generator valid.
//
// In TS you'd write (pseudocode):
// ```ts
// const kotlinBindgenInputs = ['src/**', 'Cargo.toml', 'Cargo.lock'].map((p) => `uniffi-bindgen/${p}`).concat('.cargo/config.toml');
// ```
val kotlinBindgenDir: Directory = rootProject.layout.projectDirectory.dir("uniffi-bindgen")
val kotlinBindgenInputs: FileTree = fileTree(repositoryRoot) {
    // What: `invariantSeparatorsPath` gives the folder as slash-separated text below the checkout root.
    // In TS: `path.relative(repositoryRoot, kotlinBindgenDir).replaceAll('\\', '/')`.
    val folder = kotlinBindgenDir.asFile.relativeTo(repositoryRoot).invariantSeparatorsPath
    include("$folder/src/**", "$folder/Cargo.toml", "$folder/Cargo.lock", ".cargo/config.toml")
}

// What:
// `rustCompiler` holds the compiler banner plus the active toolchain name; `rustEnvironment` holds the environment
// variables that change Cargo's output.
// Why:
// Both tasks are keyed by these values, so another compiler, toolchain name, flag or wrapper reruns them.
// The Rust Opus decoder requires no C compiler flags.
//
// In TS you'd write (pseudocode):
// ```ts
// const rustCompiler = `${execFileSync('rustc', ['-vV']).toString().trim()}\n${process.env.RUSTUP_TOOLCHAIN ?? ''}`;
// const rustEnvironment = { ...envPrefixed('CARGO_BUILD_'), ...envPrefixed('CARGO_PROFILE_'), RUSTFLAGS: ..., CARGO_ENCODED_RUSTFLAGS: ..., RUSTC: ..., RUSTC_WRAPPER: ... };
// ```
val rustCompiler: Provider<String> = providers.exec {
    commandLine("rustc", "-vV")
}.standardOutput.asText.map { text -> text.trim() + "\n" + (providers.environmentVariable("RUSTUP_TOOLCHAIN").orNull ?: "") }
val rustEnvironment: Provider<Map<String, String>> = providers.provider {
    val values = mutableMapOf<String, String>()
    values.putAll(providers.environmentVariablesPrefixedBy("CARGO_BUILD_").get())
    values.putAll(providers.environmentVariablesPrefixedBy("CARGO_PROFILE_").get())
    for (name in listOf("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER")) {
        values[name] = providers.environmentVariable(name).orNull ?: ""
    }
    values
}

/**
 * Builds UniFFI's Kotlin JNI generator, a program of its own whose version its Cargo.lock names. It is apart from
 * [GenerateUniffiKotlinTask] so that Gradle's build cache can hand it out: a changed crate of the app needs new Kotlin
 * files, but not a new generator, and building it took each of the three Android jobs 1.5 to 2.3 minutes.
 */
@CacheableTask
abstract class BuildKotlinBindgenTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** The generator's own source, manifest and lock. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** Actual compiler banner and active toolchain name. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** Environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Directory of the generator's crate, where Cargo runs. */
    @get:Internal
    abstract val crateDirectory: DirectoryProperty

    /** Cargo's own target folder, kept local and outside the declared output. */
    @get:LocalState
    abstract val cargoTargetDirectory: DirectoryProperty

    /** The finished program, copied out of Cargo's target folder. */
    @get:OutputFile
    abstract val program: RegularFileProperty

    /** Compiles the generator and copies it to [program]. */
    @TaskAction
    fun build() {
        val targetDirectory = cargoTargetDirectory.get().asFile
        val finished = program.get().asFile
        finished.parentFile.mkdirs()
        finished.delete()
        // What: `execOperations.exec` builds the locked generator into Cargo's local target folder.
        // Why: Without `--release`, because the program runs for half a second. With 4 processors on 2026-12-31 this build
        //      took 37 s and the `--release` one 83 s, and both programs wrote the same Kotlin files. Nobody debugs it, so
        //      it carries no debug information, which keeps the cache entry small.
        // In TS: `execFileSync('cargo', ['build', '--locked', '--config', 'profile.dev.debug=false', '--config', 'profile.dev.strip="symbols"', '--target-dir', targetDirectory.absolutePath], { cwd: crateDirectory })`.
        execOperations.exec {
            workingDir = crateDirectory.get().asFile
            commandLine(
                "cargo",
                "build",
                "--locked",
                "--config",
                "profile.dev.debug=false",
                "--config",
                "profile.dev.strip=\"symbols\"",
                "--target-dir",
                targetDirectory.absolutePath,
            )
        }
        // What: `builtProgram` is Cargo's own copy; `copyTo` writes the declared output, and `setExecutable` marks it as a
        //       program, which `copyTo` does not carry over.
        // In TS: `copyFileSync(path.join(targetDirectory, 'debug', finished.name), finished); chmodSync(finished, 0o755)`.
        val builtProgram = targetDirectory.resolve("debug").resolve(finished.name)
        if (!builtProgram.isFile) throw GradleException("cargo build produced no generator at $builtProgram")
        builtProgram.copyTo(finished, overwrite = true)
        if (!finished.setExecutable(true)) throw GradleException("could not mark $finished as a program")
    }
}

/**
 * Runs UniFFI's Kotlin JNI generator from the Android Rust crate and writes the generated Kotlin
 * into [outputDir]. Its inputs are the Rust sources and manifests the generator parses; the
 * generated directory is registered as a Kotlin source directory for every variant.
 */
@CacheableTask
abstract class GenerateUniffiKotlinTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Files and directories the generated Kotlin is derived from. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /**
     * The generator [BuildKotlinBindgenTask] built. Its source is among [sources], so its bytes, which can differ between two
     * computers, stay out of the cache key.
     */
    @get:Internal
    abstract val generator: RegularFileProperty

    /** Actual compiler banner and active toolchain name. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** Environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Directory of the Android Rust crate, which the generator's `cargo metadata` call reads. */
    @get:Internal
    abstract val rustDirectory: DirectoryProperty

    /** Directory that receives the generated Kotlin package. */
    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    /** Deletes the previous output and regenerates it from the current Rust sources. */
    @TaskAction
    fun generate() {
        val output = outputDir.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        // What: `execOperations.exec` runs the built generator with the source and output arguments.
        // Why: The generator parses the locked crate graph and writes Kotlin into the declared output folder.
        // In TS: `execFileSync(generator, ['bindings', 'src:musicplayer-native', output.absolutePath], { cwd: rustDirectory })`.
        execOperations.exec {
            workingDir = rustDirectory.get().asFile
            commandLine(generator.get().asFile.absolutePath, "bindings", "src:musicplayer-native", output.absolutePath)
        }
    }
}

/**
 * Builds the host cdylib the Robolectric wiring tests load. Gradle restores only [outputLibrary]; Cargo's
 * [cargoTargetDirectory] is local state, so a cache restore cannot overwrite Cargo's own output while an older
 * fingerprint still stands.
 */
@CacheableTask
abstract class BuildHeadingHostTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Files and directories the host library is compiled from. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** Actual compiler banner and active toolchain name. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** Environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Directory of the Android Rust crate, where Cargo runs. */
    @get:Internal
    abstract val rustDirectory: DirectoryProperty

    /** Cargo's own target folder, kept local and outside the declared output. */
    @get:LocalState
    abstract val cargoTargetDirectory: DirectoryProperty

    /** The host cdylib copied out of Cargo's target folder for the tests to load. */
    @get:OutputFile
    abstract val outputLibrary: RegularFileProperty

    /** Compiles the host library and copies it to [outputLibrary]. */
    @TaskAction
    fun build() {
        val targetDirectory = cargoTargetDirectory.get().asFile
        val library = outputLibrary.get().asFile
        library.parentFile.mkdirs()
        library.delete()
        // What: `execOperations.exec` builds the locked host library into Cargo's local target folder.
        // Why: The copy below keeps Gradle's cached file separate from Cargo's target folder and fingerprint.
        // In TS: `execFileSync('cargo', ['build', '--locked', '--lib', '--target-dir', targetDirectory.absolutePath], { cwd: rustDirectory })`.
        execOperations.exec {
            workingDir = rustDirectory.get().asFile
            commandLine("cargo", "build", "--locked", "--lib", "--target-dir", targetDirectory.absolutePath)
        }
        // What: `builtLibrary` is Cargo's debug library; `copyTo` writes the declared output.
        // In TS: `copyFileSync(path.join(targetDirectory, 'debug', System.mapLibraryName('musicplayer_native')), library)`.
        val builtLibrary = targetDirectory.resolve("debug").resolve(System.mapLibraryName("musicplayer_native"))
        if (!builtLibrary.isFile) throw GradleException("cargo build produced no host library at $builtLibrary")
        builtLibrary.copyTo(library, overwrite = true)
    }
}

val buildKotlinBindgen: TaskProvider<BuildKotlinBindgenTask> = tasks.register<BuildKotlinBindgenTask>("buildKotlinBindgen") {
    crateDirectory.set(kotlinBindgenDir)
    sources.from(kotlinBindgenInputs)
    rustToolchain.set(rustCompiler)
    cargoEnvironment.set(rustEnvironment)
    cargoTargetDirectory.set(layout.buildDirectory.dir("kotlin-bindgen-cargo"))
    // What: `mapLibraryName` is not for programs, so the ending of a Windows program is added here.
    // In TS: `process.platform === 'win32' ? '.exe' : ''`.
    val ending = if (System.getProperty("os.name").startsWith("Windows")) ".exe" else ""
    program.set(layout.buildDirectory.file("kotlin-bindgen/musicplayer-kotlin-bindgen$ending"))
}

// Generates the shared Search, file-facts, theme-roles, folder-rail and license-notice-blocks Kotlin bindings from their UniFFI surfaces. The
// generated files are never rewritten; each package's settings come from its uniffi.toml.
val generateUniffiKotlin: TaskProvider<GenerateUniffiKotlinTask> = tasks.register<GenerateUniffiKotlinTask>("generateUniffiKotlin") {
    dependsOn(buildKotlinBindgen)
    generator.set(buildKotlinBindgen.flatMap { it.program })
    rustDirectory.set(headingNativeDir)
    sources.from(kotlinInputs)
    rustToolchain.set(rustCompiler)
    cargoEnvironment.set(rustEnvironment)
    outputDir.set(layout.buildDirectory.dir("generated/uniffi/kotlin"))
}

// What:
// `composeFromSlintDir` is the standalone Cargo workspace holding the Compose generator.
// Why:
// The generator embeds its Kotlin support files when it compiles, so its crate and those support files are its source.
//
// In TS you'd write (pseudocode):
// ```ts
// const composeFromSlintDir = path.resolve(rootDir, '../../compose-from-slint/cli');
// ```
val composeFromSlintDir: Directory = rootProject.layout.projectDirectory.dir("../../compose-from-slint/cli")
val composeFromSlintSupportDir: Directory = rootProject.layout.projectDirectory.dir("../../compose-from-slint/compose-support/support/src")

// What:
// `composeFromSlintInputs` holds every file the generator program is built from: its crate, its embedded support code and the checkout's Cargo settings.
// Why:
// Gradle rebuilds and re-keys the generator when its code or support changes, and no file of the app belongs in that key.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatorInputs = fileTree(repoRoot, { include: ['package/compose-from-slint/cli/**', 'package/compose-from-slint/compose-support/support/src/**', '.cargo/config.toml'] });
// ```
val composeFromSlintInputs: FileTree = fileTree(repositoryRoot) {
    val cliFolder = composeFromSlintDir.asFile.relativeTo(repositoryRoot).invariantSeparatorsPath
    val supportFolder = composeFromSlintSupportDir.asFile.relativeTo(repositoryRoot).invariantSeparatorsPath
    include(
        "$cliFolder/src/**",
        "$cliFolder/support/**",
        "$cliFolder/Cargo.toml",
        "$cliFolder/Cargo.lock",
        "$supportFolder/**",
        ".cargo/config.toml",
    )
}

// What:
// `composeFromSlintScreens` names the components of `app_window.slint` the Android build generates into Kotlin.
// Why:
// One list names what the build writes, and a screen joins it only after `--list-what-is-missing` shows the generator writes it whole.
//
// In TS you'd write (pseudocode):
// ```ts
// const composeFromSlintScreens = ['QuarterMark'];
// ```
val composeFromSlintScreens: List<String> = listOf(
    "QuarterMark",
    "PermissionsPage",
    "LicensesPage",
    "TextSizePage",
    "SettingsPage",
    "MemoryPage",
    "TemplateEditor",
    "FileDetailsDialog",
    "TrackMenu",
    "FirstRunPane",
    "FeedbackOverlay",
    "TransportDeck",
    "SearchPage",
    "SongRow",
    "HeadingRow",
    "CoverTopRow",
    "HeaderActions",
    "UnfoldedFoldersHeader",
    "UnfoldedTrackHeader",
    "FolderPickerPane",
    "FolderNameLine",
    "FolderNameHeading",
    "AppWindow",
    "DeckAsAButton",
)

// What:
// `composeFromSlintAppDrawn` names the components whose bodies the app draws itself with its own Compose parts.
// Why:
// Android hosts the folder names and the song list in lazy lists of its own, while their rows come from the shared Slint
// files (D214); the generated window and the folder picker ask the app for these two.
//
// In TS you'd write (pseudocode):
// ```ts
// const composeFromSlintAppDrawn = ['FolderNames', 'TrackListPane'];
// ```
val composeFromSlintAppDrawn: List<String> = listOf("FolderNames", "TrackListPane")

// What:
// `composeFromSlintWindow` is the desktop window the generator reads, and `composeFromSlintScreenInputs` lists every `.slint` file and embedded picture it can read.
// Why:
// Editing the window, any imported component or the embedded icon reruns generation; no other file does.
//
// In TS you'd write (pseudocode):
// ```ts
// const composeFromSlintWindow = 'package/music-player/desktop-app/ui/app_window.slint';
// const composeFromSlintScreenInputs = fileTree(repoRoot, { include: ['package/music-player/desktop-app/ui/**/*.slint', 'package/music-player/desktop-app/asset/icon.svg'] });
// ```
val composeFromSlintWindow: File = rootProject.layout.projectDirectory.file("../desktop-app/ui/app_window.slint").asFile
val composeFromSlintScreenInputs: FileTree = fileTree(repositoryRoot) {
    include(
        "package/music-player/desktop-app/ui/**/*.slint",
        "package/music-player/desktop-app/asset/icon.svg",
    )
}

/**
 * Builds the compose-from-slint generator from its standalone crate, like [BuildKotlinBindgenTask] builds UniFFI's.
 */
@CacheableTask
abstract class BuildComposeFromSlintTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** The generator's own crate and embedded support code. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** Actual compiler banner and active toolchain name. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** Environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Directory of the generator's crate, where Cargo runs. */
    @get:Internal
    abstract val crateDirectory: DirectoryProperty

    /** Cargo's own target folder, kept local and outside the declared output. */
    @get:LocalState
    abstract val cargoTargetDirectory: DirectoryProperty

    /** The finished program, copied out of Cargo's target folder. */
    @get:OutputFile
    abstract val program: RegularFileProperty

    /** Compiles the generator and copies it to [program]. */
    @TaskAction
    fun build() {
        val targetDirectory = cargoTargetDirectory.get().asFile
        val finished = program.get().asFile
        finished.parentFile.mkdirs()
        finished.delete()
        // What: `execOperations.exec` builds the locked generator into Cargo's local target folder.
        // Why: Without `--release`, like the UniFFI bindgen, because it runs briefly; no debug information keeps the cache entry small.
        // In TS: `execFileSync('cargo', ['build', '--locked', '--config', 'profile.dev.debug=false', '--config', 'profile.dev.strip="symbols"', '--target-dir', targetDirectory.absolutePath], { cwd: crateDirectory })`.
        execOperations.exec {
            workingDir = crateDirectory.get().asFile
            commandLine(
                "cargo",
                "build",
                "--locked",
                "--config",
                "profile.dev.debug=false",
                "--config",
                "profile.dev.strip=\"symbols\"",
                "--target-dir",
                targetDirectory.absolutePath,
            )
        }
        // What: `builtProgram` is Cargo's own copy; `copyTo` writes the declared output, and `setExecutable` marks it as a program.
        // In TS: `copyFileSync(path.join(targetDirectory, 'debug', finished.name), finished); chmodSync(finished, 0o755)`.
        val builtProgram = targetDirectory.resolve("debug").resolve(finished.name)
        if (!builtProgram.isFile) throw GradleException("cargo build produced no generator at $builtProgram")
        builtProgram.copyTo(finished, overwrite = true)
        if (!finished.setExecutable(true)) throw GradleException("could not mark $finished as a program")
    }
}

/**
 * Runs compose-from-slint once over `app_window.slint` with every component in `components` and writes one Kotlin file
 * per reached component, global, enum and struct into [outputDir].
 */
@CacheableTask
abstract class GenerateComposeFromSlintKotlinTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** The `.slint` files, embedded pictures and generator sources the output comes from. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** The component names of `app_window.slint` to generate. */
    @get:Input
    abstract val components: ListProperty<String>

    /** Component names the app draws itself instead of the generated body. */
    @get:Input
    abstract val appDrawn: ListProperty<String>

    /** The Kotlin `package` of the generated files. */
    @get:Input
    abstract val kotlinPackage: Property<String>

    /** The generator binary [BuildComposeFromSlintTask] built; its sources are among [sources]. */
    @get:Internal
    abstract val generator: RegularFileProperty

    /** The desktop window `.slint` file; its contents are among [sources]. */
    @get:Internal
    abstract val slintFile: RegularFileProperty

    /** Actual compiler banner and active toolchain name. */
    @get:Input
    abstract val rustToolchain: Property<String>

    /** Environment variables that change what Cargo and rustc produce. */
    @get:Input
    abstract val cargoEnvironment: MapProperty<String, String>

    /** Directory that receives the generated Kotlin package. */
    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    /** Deletes the previous output and regenerates every selected component in one run. */
    @TaskAction
    fun generate() {
        val output = outputDir.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        val errors = ByteArrayOutputStream()
        val outputText = ByteArrayOutputStream()
        // What: `arguments` holds the one generator run over every listed screen.
        // Why: screens share components and globals, and one run writes each reached component to one file once.
        val arguments = mutableListOf(
            generator.get().asFile.absolutePath,
            "--slint-file",
            slintFile.get().asFile.absolutePath,
        )
        for (component in components.get()) {
            arguments.add("--component")
            arguments.add(component)
        }
        for (name in appDrawn.get()) {
            arguments.add("--app-drawn")
            arguments.add(name)
        }
        arguments.add("--kotlin-package")
        arguments.add(kotlinPackage.get())
        arguments.add("--output-folder")
        arguments.add(output.absolutePath)
        // What: `--heading HeadingText` makes every title wrapped in the shared heading component a TalkBack heading.
        // Why: Slint has no heading role, so the shared heading component's elements must keep their heading semantics.
        arguments.add("--heading")
        arguments.add("HeadingText")
        // What: `execOperations.exec` runs the generator and captures its streams so a refusal is the failure message itself.
        // Why: the build prints the file, line and reason exactly as the generator gives them, with no Gradle process noise above them.
        // In TS: `execFileSync(generator, arguments, { stdio: 'pipe' })`.
        val result = execOperations.exec {
            commandLine(arguments)
            standardOutput = outputText
            errorOutput = errors
            isIgnoreExitValue = true
        }
        if (result.exitValue != 0) {
            val refusal = errors.toString().trim()
            val message = refusal.ifEmpty { outputText.toString().trim() }
            throw GradleException(message.ifEmpty { "compose-from-slint refused ${components.get()} with status ${result.exitValue}" })
        }
    }
}

val buildComposeFromSlint: TaskProvider<BuildComposeFromSlintTask> = tasks.register<BuildComposeFromSlintTask>("buildComposeFromSlint") {
    crateDirectory.set(composeFromSlintDir)
    sources.from(composeFromSlintInputs)
    rustToolchain.set(rustCompiler)
    cargoEnvironment.set(rustEnvironment)
    cargoTargetDirectory.set(layout.buildDirectory.dir("compose-from-slint-cargo"))
    val ending = if (System.getProperty("os.name").startsWith("Windows")) ".exe" else ""
    program.set(layout.buildDirectory.file("compose-from-slint/compose-from-slint$ending"))
}

// The generated Kotlin is never committed; one run writes the components named in `composeFromSlintScreens` and every reached declaration into build/generated.
val generateComposeFromSlintKotlin: TaskProvider<GenerateComposeFromSlintKotlinTask> = tasks.register<GenerateComposeFromSlintKotlinTask>("generateComposeFromSlintKotlin") {
    dependsOn(buildComposeFromSlint)
    generator.set(buildComposeFromSlint.flatMap { it.program })
    slintFile.set(composeFromSlintWindow)
    sources.from(composeFromSlintScreenInputs)
    sources.from(composeFromSlintInputs)
    components.set(composeFromSlintScreens)
    appDrawn.set(composeFromSlintAppDrawn)
    kotlinPackage.set("dev.monochromatic.musicplayer.generated")
    rustToolchain.set(rustCompiler)
    cargoEnvironment.set(rustEnvironment)
    outputDir.set(layout.buildDirectory.dir("generated/compose-from-slint/kotlin"))
}

val buildHeadingHost: TaskProvider<BuildHeadingHostTask> = tasks.register<BuildHeadingHostTask>("buildHeadingHost") {
    rustDirectory.set(headingNativeDir)
    sources.from(pathCrateInputs)
    rustToolchain.set(rustCompiler)
    cargoEnvironment.set(rustEnvironment)
    cargoTargetDirectory.set(layout.buildDirectory.dir("heading-host-cargo"))
    outputLibrary.set(headingHostDir.map { it.file("debug/" + System.mapLibraryName("musicplayer_native")) })
}

tasks.withType<Test>().configureEach {
    dependsOn(syncRobolectricRuntime, buildHeadingHost)
    systemProperty("musicplayer.test.headingLibrary", headingHostDir.get()
        .file("debug/" + System.mapLibraryName("musicplayer_native")).asFile.absolutePath)
    inputs.files(buildHeadingHost)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
    // `-PwholeWindow=true` runs the tests with the window written from the desktop's files in place of the hand-written
    // pages (`WholeWindow.kt`).
    providers.gradleProperty("wholeWindow").orNull?.let { systemProperty("musicplayer.wholeWindow", it) }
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
        // Heading prefix that package/third-party-notices/core/src/android-section.ts renders and its unit test pins.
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
        variant.sources.kotlin?.addGeneratedSourceDirectory(generateComposeFromSlintKotlin, GenerateComposeFromSlintKotlinTask::outputDir)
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
