import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// What: `com.android.library` and `org.jetbrains.kotlin.plugin.compose` compile the support code as an Android
// library with Compose; its unit tests draw screens under Robolectric.
// Why: the layouts run inside Compose on Android, and the module's tests measure the same real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// plugins.apply("com.android.library");
// plugins.apply("org.jetbrains.kotlin.plugin.compose");
// ```
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "dev.monochromatic.composefromslint"
    compileSdk = 37
    compileSdkMinor = 2

    defaultConfig {
        minSdk = 26
    }

    buildFeatures {
        compose = true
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

// What: `robolectricRuntime` resolves the Android framework jar as a Gradle dependency.
// Why: Robolectric otherwise downloads that jar at test time into ~/.m2, which needs the network and bypasses the
// Gradle cache.
//
// In TS you'd write (pseudocode):
// ```ts
// const robolectricRuntime = configurations.create("robolectricRuntime", { canBeConsumed: false, canBeResolved: true });
// ```
val robolectricRuntime: Configuration = configurations.create("robolectricRuntime") {
    isCanBeConsumed = false
    isCanBeResolved = true
}

// What: `robolectricRuntimeDir` is where the framework jar is copied under its Maven file name.
// Why: Robolectric reads it from the folder named by `robolectric.dependency.dir`.
//
// In TS you'd write (pseudocode):
// ```ts
// const robolectricRuntimeDir = layout.buildDirectory.dir("robolectric-runtime");
// ```
val robolectricRuntimeDir: Provider<Directory> = layout.buildDirectory.dir("robolectric-runtime")

// What: `syncRobolectricRuntime` copies the resolved framework jar before tests run.
// Why: every test run needs the jar present at the path Robolectric is told.
//
// In TS you'd write (pseudocode):
// ```ts
// const syncRobolectricRuntime = tasks.register("syncRobolectricRuntime", Sync, () => { from(robolectricRuntime); into(robolectricRuntimeDir) });
// ```
val syncRobolectricRuntime: TaskProvider<Sync> = tasks.register<Sync>("syncRobolectricRuntime") {
    from(robolectricRuntime)
    into(robolectricRuntimeDir)
}

// What: `repositoryRoot` is the checkout root above the Gradle module, so tests read the shared Inter font and the
// Slint fixture measurements by checkout-relative path.
// Why: the font file is shared with the desktop and Android apps rather than copied beside this package.
//
// In TS you'd write (pseudocode):
// ```ts
// const repositoryRoot = path.resolve(rootProject.projectDir, '../../..');
// ```
val repositoryRoot: File = rootProject.layout.projectDirectory.dir("../../..").asFile

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    robolectricRuntime("org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7")
}

tasks.withType<Test>().configureEach {
    outputs.cacheIf { false }
    // Robolectric results must come from this run, never from an earlier one after Pants retries a task.
    outputs.upToDateWhen { false }
    dependsOn(syncRobolectricRuntime)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
    systemProperty("composeSupport.repoRoot", repositoryRoot.absolutePath)
    maxHeapSize = "1536m"
    jvmArgs("-XX:+UseSerialGC")
    testLogging {
        events("failed", "skipped", "passed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
        showStandardStreams = true
    }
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
