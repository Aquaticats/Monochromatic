import javax.inject.Inject
import org.gradle.api.DefaultTask
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.Directory
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.InputFile
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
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

// What:     `generatedPlayerKotlinDir` receives the twenty player screens generated from the player's files.
// Why:      they compile in this module under their own package, apart from the examples' package.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatedPlayerKotlinDir = buildDir("generated/player");
// ```
val generatedPlayerKotlinDir: Provider<Directory> = layout.buildDirectory.dir("generated/player")

// What:     `playerScreens` are the twenty components of the player window that the check generates and compiles.
// Why:      a change to a `.slint` file that no longer compiles on Android turns the push run red.
//
// In TS you'd write (pseudocode):
// ```ts
// const playerScreens = ['AppWindow', 'CoverTopRow', ...];
// ```
val playerScreens: List<String> = listOf(
    "AppWindow",
    "CoverTopRow",
    "DeckAsAButton",
    "FeedbackOverlay",
    "FileDetailsDialog",
    "FirstRunPane",
    "FolderPickerPane",
    "HeaderActions",
    "LicensesPage",
    "MemoryPage",
    "PermissionsPage",
    "SearchPage",
    "SettingsPage",
    "TemplateEditor",
    "TextSizePage",
    "TrackListPane",
    "TrackMenu",
    "TransportDeck",
    "UnfoldedFoldersHeader",
    "UnfoldedTrackHeader",
)

// What:     `repositoryRoot` is the checkout root above this Gradle module.
// Why:      the max-lines test reads the shared Inter font and Slint's measured cut lines by checkout-relative path.
val repositoryRoot: File = rootProject.layout.projectDirectory.dir("../../..").asFile

/** Runs compose-from-slint on OpenPill and the package's four examples. */
abstract class GenerateKotlinTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Built compose-from-slint executable. */
    @get:Input
    abstract val generator: Property<String>

    /** Folder holding the example `.slint` files. */
    @get:InputDirectory
    abstract val exampleFolder: DirectoryProperty

    /** Folder receiving generated window files and support files. */
    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    /** Clears the output and generates every example into one package. */
    @TaskAction
    fun generate() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        val examples = exampleFolder.get().asFile
        val files = listOf(
            "open_pill.slint" to "OpenPill",
            "one_rectangle.slint" to "*",
            "one_text.slint" to "*",
            "touch_and_callback.slint" to "*",
            "child_component.slint" to "*",
            "conditional_row.slint" to "*",
            "picture_in_conditional.slint" to "*",
            "list_in_conditional.slint" to "*",
            "repeated_rows.slint" to "*",
            "if_in_for.slint" to "*",
            "for_in_if.slint" to "*",
            "repeated_sources.slint" to "*",
            "motion.slint" to "*",
            "init_fade.slint" to "*",
            "states_and_timer.slint" to "*",
            "timer_restart.slint" to "*",
            "flex_rows.slint" to "*",
            "flickable.slint" to "FlickablePane",
            "flickable_sized_row.slint" to "*",
            "flickable_parent_height.slint" to "*",
            "hidden_layout.slint" to "*",
            "scroll_view.slint" to "ScrollViewPane",
            "accessibility.slint" to "*",
            "functions.slint" to "*",
            "handlers.slint" to "*",
            "init_callback.slint" to "*",
            "init_callback_after_values.slint" to "*",
            "global_callback.slint" to "*",
            "path.slint" to "*",
            "drop_shadow.slint" to "*",
            "array_length.slint" to "*",
            "color_channels.slint" to "*",
            "max_lines.slint" to "*",
            "styled_text.slint" to "*",
            "list_view.slint" to "*",
            "million_rows.slint" to "*",
            "children_slots.slint" to "*",
            "two_way.slint" to "*",
            "layout_constraints.slint" to "*",
            "layout_rows_size.slint" to "*",
            "layout_place_reads.slint" to "*",
            "layout_rows_performance.slint" to "*",
            "text_input.slint" to "*",
            "text_room.slint" to "*",
            "line_height.slint" to "*",
            "empty_text.slint" to "*",
            "preferred_height_row.slint" to "*",
            "root_sized_by_content.slint" to "*",
            "component_height_read.slint" to "*",
            "layout_stretch_from_preferred.slint" to "*",
            "middle_child_grows.slint" to "*",

            "nested_header_share.slint" to "*",
            "cross_fill_line.slint" to "*",
            "label_break_patch.slint" to "*",
            "opacity.slint" to "*",
            "focus_row.slint" to "*",
            "focus_list.slint" to "*",
            "root_key_scope.slint" to "*",
            "touch_events.slint" to "*",
            "touch_long_press.slint" to "*",
            "touch_cancel.slint" to "*",
            "font_variations.slint" to "*",
            "font_scroll.slint" to "*",
            "platform_os.slint" to "*",
            "window_icon.slint" to "*",
            "accent_color.slint" to "*",
            "flickable_animated_content_y.slint" to "*",
            "popup_menu.slint" to "*",
            "popup_in_if.slint" to "*",
            "popup_in_for.slint" to "*",
            "tooltip.slint" to "*",
            "popup_contents_slot.slint" to "*",
            "popup_in_supplied_contents.slint" to "*",
            "popup_text_input.slint" to "*",
            "tooltip_layout_cell.slint" to "*",
            "popup_animated_place.slint" to "*",
            "text_root_state.slint" to "*",
            "headings.slint" to "*",
            "child_inline_props.slint" to "*",
            "menu_card_children.slint" to "*",
            "repeater_item_name.slint" to "*",
            "about_slint.slint" to "*",
            "text_input_two_way.slint" to "*",
            "list_view_scroll_two_way.slint" to "*",
            "app_drawn.slint" to "*",
            "written_ids.slint" to "*",
            "rounded_corners.slint" to "*",
            "centered_text.slint" to "*",
            "scrollbar_visibility.slint" to "*",
            "zero_size.slint" to "*",
        )
        for ((name, component) in files) {
            // What: `arguments` holds one generator call for this example.
            // Why: the app-drawn example needs its extra option while every other example takes none.
            val arguments = mutableListOf(
                generator.get(),
                "--slint-file", File(examples, name).absolutePath,
                "--component", component,
                "--kotlin-package", "dev.monochromatic.composeslints.screens",
                "--output-folder", output.absolutePath,
            )
            // The app-drawn example's DrawnPane is the one component the app draws itself.
            if (name == "app_drawn.slint") {
                arguments.add("--app-drawn")
                arguments.add("DrawnPane")
            }
            // The headings example marks its headings with its HeadingText component.
            if (name == "headings.slint") {
                arguments.add("--heading")
                arguments.add("HeadingText")
            }
            execOperations.exec {
                commandLine(arguments)
            }
        }
    }
}

// What:     `generateKotlin` runs the generator on OpenPill and the package's four examples.
// Why:      compiling the result is the test that the generated Kotlin is accepted by the Kotlin compiler.
//
// In TS you'd write (pseudocode):
// ```ts
// const generateKotlin = task("generateKotlin", () => { for (const file of fixtures) exec(generator, ...); });
// ```
val generateKotlin: TaskProvider<GenerateKotlinTask> = tasks.register<GenerateKotlinTask>("generateKotlin") {
    // Every example `.slint` file and the generator binary are inputs of this generation.
    exampleFolder.set(layout.projectDirectory.dir("../../cli/example"))
    generator.set(generatorBinary)
    outputDirectory.set(generatedKotlinDir)
    // The generator binary is named by path only, so a rebuilt binary must always rerun generation.
    outputs.upToDateWhen { false }
}

/** Runs compose-from-slint over the player's desktop window for every screen in `screens` in one run. */
abstract class GeneratePlayerScreensTask @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    /** Built compose-from-slint executable. */
    @get:Input
    abstract val generator: Property<String>

    /** The player's desktop window `.slint` file. */
    @get:InputFile
    abstract val slintFile: RegularFileProperty

    /** Every `.slint` file and picture the window can read. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** Component names the run writes into the package. */
    @get:Input
    abstract val screens: ListProperty<String>

    /** Component names the app draws itself instead of the generated body. */
    @get:Input
    abstract val appDrawn: ListProperty<String>

    /** Folder receiving generated screen files and support files. */
    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    /** Clears the output and generates every player screen into one package. */
    @TaskAction
    fun generate() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        // What: `arguments` holds the one generator run over all twenty screens.
        // Why: the screens share components and globals, and one run writes each reached file once.
        val arguments = mutableListOf(
            generator.get(),
            "--slint-file",
            slintFile.get().asFile.absolutePath,
        )
        for (screen in screens.get()) {
            arguments.add("--component")
            arguments.add(screen)
        }
        // What: `appDrawn` names the components whose bodies the Android app draws itself.
        // Why: D214 leaves the song list to Android's own LazyColumn.
        for (name in appDrawn.get()) {
            arguments.add("--app-drawn")
            arguments.add(name)
        }
        arguments.add("--kotlin-package")
        arguments.add("dev.monochromatic.composeslints.player")
        arguments.add("--output-folder")
        arguments.add(output.absolutePath)
        // What: `--heading HeadingText` makes every title wrapped in the shared heading component a TalkBack heading.
        // Why: the player screens use the shared component for every title TalkBack announces as a heading.
        arguments.add("--heading")
        arguments.add("HeadingText")
        execOperations.exec {
            commandLine(arguments)
        }
    }
}

val generatePlayerScreens: TaskProvider<GeneratePlayerScreensTask> = tasks.register<GeneratePlayerScreensTask>("generatePlayerScreens") {
    generator.set(generatorBinary)
    slintFile.set(repositoryRoot.resolve("package/music-player/desktop-app/ui/app_window.slint"))
    sources.from(fileTree(repositoryRoot) {
        include("package/music-player/desktop-app/ui/**/*.slint")
        include("package/music-player/desktop-app/asset/icon.svg")
    })
    screens.set(playerScreens)
    // What: `appDrawn.set(listOf("TrackListPane", "FolderNames"))` leaves the song list and folder names list bodies to the app (D214).
    // Why: the whole window is written around Android's own lists.
    appDrawn.set(listOf("TrackListPane", "FolderNames"))
    outputDirectory.set(generatedPlayerKotlinDir)
    // The generator binary is named by path only, so a rebuilt binary must always rerun generation.
    outputs.upToDateWhen { false }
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
        getByName("main").kotlin.directories.add("build/generated/kotlin")
        getByName("main").kotlin.directories.add("build/generated/player")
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

// Connect the generators' output to every Kotlin compile task that reads the generated sources.
tasks.matching { it.name.startsWith("compile") && it.name.endsWith("Kotlin") }.configureEach {
    dependsOn(generateKotlin)
    dependsOn(generatePlayerScreens)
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
    outputs.upToDateWhen { false }
    testLogging {
        events("passed", "skipped", "failed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
        showStandardStreams = true
    }
    maxHeapSize = "1g"
    jvmArgs("-XX:+UseSerialGC")
    dependsOn(syncRobolectricRuntime)
    inputs.files(generateKotlin)
    systemProperty("robolectric.dependency.dir", robolectricRuntimeDir.get().asFile.absolutePath)
    systemProperty("composeFromSlint.repoRoot", repositoryRoot.absolutePath)
    systemProperty("composeFromSlint.playerGeneratedDir", generatedPlayerKotlinDir.get().asFile.absolutePath)
    systemProperty("composeSupport.repoRoot", repositoryRoot.absolutePath)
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
