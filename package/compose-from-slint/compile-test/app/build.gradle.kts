import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// What:     The plugins that compile the generated Kotlin with Compose and host its Robolectric tests.
// Why:      Android's Compose compiler plugin turns `@Composable` into drawable code and Robolectric runs the
//           Compose test rule on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// plugins { android.application; kotlin.compose }
// ```
plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// What:     `generatorBinary` is the path to the built compose-from-slint program, passed with -P.
// Why:      the compile task runs the generator to produce the Kotlin it compiles, so the test always compiles
//           what the current generator writes.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatorBinary = gradleProperty("composeFromSlintBinary") ?? "../../cli/target/debug/compose-from-slint";
// ```
val generatorBinary: Provider<String> = providers.gradleProperty("composeFromSlintBinary")
    .orElse(layout.projectDirectory.file("../../cli/target/debug/compose-from-slint").asFile.absolutePath)

// What:     `generatedKotlinDir` is where the generator writes operation Kotlin before compilation.
// Why:      source files are build outputs, never hand-written in the tree.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatedKotlinDir = buildDir("generated/kotlin");
// ```
val generatedKotlinDir: Provider<Directory> = layout.buildDirectory.dir("generated/kotlin")

// What:     `generateKotlin` runs the generator on OpenPill and the package's four examples.
// Why:      compiling the result is the test that the generated Kotlin is accepted by the Kotlin compiler.
//
// In TS you'd write (pseudocode):
// ```ts
// const generateKotlin = task("generateKotlin", () => { for (const file of fixtures) exec(generator, ...); });
// ```
val generateKotlin: TaskProvider<Exec> = tasks.register<Exec>("generateKotlin") {
    // Every example `.slint` file and the generator binary are inputs of this generation.
    val exampleFolder = layout.projectDirectory.dir("../../cli/example")
    inputs.dir(exampleFolder)
    inputs.property("generator", generatorBinary)
    outputs.dir(generatedKotlinDir)
    doFirst {
        // Clear the previous generated folder so stale files never compile.
        val output = generatedKotlinDir.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        // Generate each fixture into the same package, one invocation per `.slint` file.
        val files = listOf(
            "open_pill.slint" to "OpenPill",
            "one_rectangle.slint" to "*",
            "one_text.slint" to "*",
            "touch_and_callback.slint" to "*",
            "child_component.slint" to "*",
        )
        for ((name, component) in files) {
            // Each generator run writes its window file and the shared support files into the output folder.
            val command = listOf(
                generatorBinary.get(),
                "--slint-file", exampleFolder.file(name).asFile.absolutePath,
                "--component", component,
                "--kotlin-package", "dev.monochromatic.composeslints.screens",
                "--output-folder", output.absolutePath,
            )
            val process = ProcessBuilder(command).inheritIO().start()
            val status = process.waitFor()
            if (status != 0) {
                throw GradleException("compose-from-slint failed for $name with status $status")
            }
        }
    }
}

android {
    namespace = "dev.monochromatic.composeslints"
    compileSdk = 37
    compileSdkMinor = 2
    defaultConfig {
        applicationId = "dev.monochromatic.composeslints"
        minSdk = 26
        targetSdk = 37
    }
    buildFeatures {
        compose = true
    }
    sourceSets {
        getByName("main").kotlin.srcDir("build/generated/kotlin")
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

// Connect the generator's output to every Kotlin compile task that reads the generated sources.
tasks.matching { it.name.startsWith("compile") && it.name.endsWith("Kotlin") }.configureEach {
    dependsOn(generateKotlin)
}

// Robolectric resolves its Android runtime jar through Gradle so an offline run uses the warm cache.
val robolectricRuntime: Configuration = configurations.create("robolectricRuntime") {
    isCanBeConsumed = false
    isCanBeResolved = true
}

// Directory Robolectric reads its framework jar from.
val robolectricRuntimeDir: Provider<Directory> = layout.buildDirectory.dir("robolectric-runtime")

// Copy the resolved Robolectric framework jar where Robolectric looks for it.
val syncRobolectricRuntime: TaskProvider<Sync> = tasks.register<Sync>("syncRobolectricRuntime") {
    from(robolectricRuntime)
    into(robolectricRuntimeDir)
}

tasks.withType<Test>().configureEach {
    outputs.cacheIf { false }
    maxHeapSize = "1g"
    jvmArgs("-XX:+UseSerialGC")
    dependsOn(syncRobolectricRuntime)
    inputs.files(generateKotlin)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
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
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.activity:activity-compose:1.13.0")
    testImplementation(composeBom)
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.18.1")
    "robolectricRuntime"("org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
