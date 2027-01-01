import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "dev.monochromatic.conformance"
    compileSdk = 37
    compileSdkMinor = 2

    defaultConfig {
        applicationId = "dev.monochromatic.conformance"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "1"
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

    sourceSets {
        getByName("test").kotlin.srcDir(
            providers.gradleProperty("conformanceKotlinDir").orNull ?: "src/test/kotlin",
        )
    }
}

val robolectricRuntime: Configuration = configurations.create("robolectricRuntime") {
    isCanBeConsumed = false
    isCanBeResolved = true
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    "robolectricRuntime"("org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}

val robolectricRuntimeDir: Provider<Directory> = layout.buildDirectory.dir("robolectric-runtime")
val syncRobolectricRuntime: TaskProvider<Sync> = tasks.register<Sync>("syncRobolectricRuntime") {
    from(robolectricRuntime)
    into(robolectricRuntimeDir)
}

val conformanceWorkDir = providers.gradleProperty("conformanceWorkDir").orNull
    ?: error("conformanceWorkDir must name the bench's work folder")

tasks.withType<Test>().configureEach {
    outputs.cacheIf { false }
    // The case list and the pictures it writes are inputs the task does not declare, so the test always runs.
    outputs.upToDateWhen { false }
    dependsOn(syncRobolectricRuntime)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
    systemProperty("conformance.workDir", conformanceWorkDir)
    maxHeapSize = "1536m"
    jvmArgs("-XX:+UseSerialGC")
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
