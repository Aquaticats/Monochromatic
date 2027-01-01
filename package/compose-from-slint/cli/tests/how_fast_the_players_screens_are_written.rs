//! What:
//! Times the generator writing the player's twenty screens in one run
//! against reading and selecting the window and against writing the selected components alone.
//! Why:
//! The Android build runs the generator in every build,
//! so a person waits for it;
//! a slowdown in reading,
//! selecting,
//! checking or writing larger than another part of the generator shows in their ratio,
//! while a busy machine slows every part alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-the-players-screens-are-written.unit.test.ts
//! ```

/// Import the placeholder that makes every test binary start with an empty home.
/// What:
/// `monochromatic_empty_home` has no names to call:
/// importing it runs its start-up code,
/// which points HOME and the XDG folders at a disposable folder before main.
/// Why:
/// every test binary here starts the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '@monochromatic-dev/empty-home';
/// ```
use monochromatic_empty_home as _;

/// Import the comparison of two programs that take turns.
/// What:
/// `compare_two_programs` holds one side against a control that runs twice each round
/// and judges their ratio,
/// `Rounds` gives the round counts,
/// `Side` names a side,
/// and `TimeASide` is the one method a turn answers.
/// Why:
/// a busy computer slows both sides,
/// so the ratio says what the timed part costs beside another part of the generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
/// `Bounds` holds the figure compared,
/// the most times allowed and the control's allowed spread,
/// and `Figure` picks the fastest or the middle turn.
/// Why:
/// the limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the generator's entry point and option record.
/// What:
/// `window_to_kotlin` runs the whole pipeline and returns each written file;
/// `GeneratorOptions` is the record the command line fills in.
/// Why:
/// the timed full run calls the same entry point the program calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowToKotlin, type GeneratorOptions } from '../src/lib';
/// ```
use compose_from_slint::{
    GeneratorOptions,
    window_to_kotlin,
};

/// Import the reader of the `.slint` file and the loader it returns.
/// What:
/// `reading_a_slint_file::read` compiles the window into the compiler's early document;
/// `ReadSlint` owns that document and its imports.
/// Why:
/// one control reads the window without writing Kotlin,
/// and the selected components borrow the documents `ReadSlint` keeps alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read, type ReadSlint } from '../src/reading_a_slint_file';
/// ```
use compose_from_slint::reading_a_slint_file::{
    self,
    ReadSlint,
};

/// Import the selection of components and globals the writer emits.
/// What:
/// `selection::select` returns the roots the options name and every component and global they reach.
/// Why:
/// one control writes the selected components alone and the other stops after selecting them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as selection from '../src/selection';
/// ```
use compose_from_slint::selection;

/// Import the writer of Kotlin text.
/// What:
/// `writing_kotlin::write` turns selected components into Kotlin files without reading the `.slint` file.
/// Why:
/// the write-only control measures the writing part of the full run without the reading part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as writing_kotlin from '../src/writing_kotlin';
/// ```
use compose_from_slint::writing_kotlin;

/// Import one compiler component record.
/// What:
/// `Component` is the compiler's early record of one component or global;
/// its sibling types are the selected `Rc<Component>` pointers that own it.
/// Why:
/// the fixture keeps the selected components once so the write-only control skips reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// Import the shared-pointer type components live in.
/// What:
/// `Rc` is a reference-counted shared pointer;
/// its siblings are `Box` (one owner) and `Arc` (thread-safe shared ownership).
/// Why:
/// selected components are shared between the fixture and the writer in `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: reference-counted objects are garbage collected.
/// ```
use std::rc::Rc;

/// Import the compiler hint that keeps a result alive.
/// What:
/// `black_box` returns its argument while telling the compiler to assume it is observed.
/// Why:
/// a generated file list nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// Import a moment on a clock and a span of time.
/// What:
/// `Instant::now` is a moment on a clock that never goes back;
/// its sibling `Duration` is the span between two moments.
/// Why:
/// each turn times its work between two instants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The twenty player components `compile-test/app/build.gradle.kts` names in `playerScreens`.
/// Why:
/// the test times the same twenty screens the Android build generates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAYER_SCREENS = ['AppWindow', 'CoverTopRow', ...];
/// ```
const PLAYER_SCREENS: [&str; 20] = [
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
];

/// What:
/// The component the Android app draws itself,
/// passed as `--app-drawn`.
/// Why:
/// `compile-test/app/build.gradle.kts` passes this option with the same package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_DRAWN_SCREEN = 'TrackListPane';
/// ```
const APP_DRAWN_SCREEN: &str = "TrackListPane";

/// What:
/// The Kotlin package name the compile test generates the player screens into.
/// Why:
/// the generated file names and support package match the screens the app compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KOTLIN_PACKAGE = 'dev.monochromatic.composeslints.player';
/// ```
const KOTLIN_PACKAGE: &str = "dev.monochromatic.composeslints.player";

/// What:
/// Counted rounds of each side thrown away first.
/// Why:
/// the first turn fills the file cache with the player's `.slint` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
/// Counted rounds of each side before the first verdict.
/// Why:
/// five turns settle the fastest turn of a run that takes tens of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 5;
/// ```
const TURNS: usize = 5;

/// What:
/// Counted rounds of each side before a failing verdict.
/// Why:
/// one busy moment of the computer costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS_AT_MOST = 15;
/// ```
const TURNS_AT_MOST: usize = 15;

/// What:
/// How far the two control arms may differ before the run says nothing.
/// Why:
/// the control runs the same work twice each round,
/// and a busy moment can push one arm above the other;
/// measured 1.000 to 1.021 over the ten test-profile runs on 2027-01-01,
/// so a quarter above leaves a shared machine room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 1.25;
/// ```
const MOST_CONTROL_SPREAD: f64 = 1.25;

/// What:
/// Most times the full run may take what writing alone takes.
/// Why:
/// One and a half times the highest ratio measured on unchanged code,
/// rounded up to a hundredth.
/// Measured 2027-01-01 on a rented Beam machine (4 vCPUs,
/// 8 GiB,
/// with nothing else to do):
/// ratios 4.903 to 5.099 over ten runs with the test profile,
/// and 4.511 to 4.673 over three runs with the release profile.
///
/// The full compiler passes added by the Slint-check change made the
/// test-profile ratio 8.003 at its highest on 2027-01-02 on a rented
/// 8-vCPU machine;
/// one and a half times that rounds to 12.01.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_AGAINST_WRITE_BOUND = 12.01;
/// ```
const FULL_AGAINST_WRITE_BOUND: f64 = 12.01;

/// What:
/// Most times writing alone may take what reading and selecting the window takes.
/// Why:
/// One and a half times the highest ratio measured on unchanged code,
/// rounded up to a hundredth.
/// Measured 2027-01-01 on a rented Beam machine (4 vCPUs,
/// 8 GiB,
/// with nothing else to do):
/// ratios 0.299 to 0.314 over ten runs with the test profile,
/// and 0.345 to 0.352 over three runs with the release profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_AGAINST_READ_BOUND = 0.53;
/// ```
const WRITE_AGAINST_READ_BOUND: f64 = 0.53;

/// What:
/// One fixture of the test's own:
/// the options of the player's twenty screens,
/// the read window and the components selected once.
/// Why:
/// the full run reads the window on every turn,
/// while the write-only control writes these selected components without reading again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlayerScreens = { options: GeneratorOptions; components: Component[]; folder: TempDir };
/// ```
struct PlayerScreens {
    /// The generator options for one full run of the player's twenty screens.
    options: GeneratorOptions,
    /// The read window kept alive while the selected components borrow its documents.
    _read: ReadSlint,
    /// The selected components the write-only control writes.
    components: Vec<Rc<Component>>,
    /// The disposable folder that removes the fixture when the test ends.
    _folder: tempfile::TempDir,
}

/// Making the fixture and timing one part of one run.
impl PlayerScreens {
    /// What:
    /// Reads the player's window once and selects its twenty screens.
    /// Why:
    /// the positive control proves the options generate every screen,
    /// and the write-only control needs the selected components beforehand.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newPlayerScreens(): PlayerScreens
    /// ```
    fn new() -> PlayerScreens {
        // What:     `tempfile::tempdir_in` makes a disposable folder under Cargo's test scratch folder.
        // Why:      the fixture stays off `/tmp` and is removed when it goes out of use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = mkdtempSync(join(targetTmpDir, 'player-screens-'));
        // ```
        let folder: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make the fixture folder");
        // What:     `options` names the player's window,
        //           all twenty components,
        //           the Kotlin package,
        //           an output folder under the fixture,
        //           no style folder and the app-drawn component.
        // Why:      one run writes every screen the Android build asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const options = { slintFile: playerWindow(), components: PLAYER_SCREENS, kotlinPackage: KOTLIN_PACKAGE,
        //   outputFolder: join(folder, 'output'), styleFolder: undefined, appDrawnComponents: [APP_DRAWN_SCREEN] };
        // ```
        let options: GeneratorOptions = GeneratorOptions {
            slint_file: Self::player_window(),
            components: PLAYER_SCREENS
                .iter()
                .map(|screen: &&str| return (*screen).to_string())
                .collect(),
            kotlin_package: KOTLIN_PACKAGE.to_string(),
            output_folder: folder.path().join("output"),
            style_folder: None,
            app_drawn_components: vec![APP_DRAWN_SCREEN.to_string()],
            // What:     `heading_component: None` names no component whose text carries heading semantics.
            // Why:      the speed run measures writing the twenty screens and marks no title as a heading.
            heading_component: None,
        };
        // What:     `reading_a_slint_file::read(&options)` reads the window and its imports into the early document.
        // Why:      the selected components live in the documents this loader returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = reading_a_slint_file.read(options); // throws on refusal
        // ```
        let read: ReadSlint = match reading_a_slint_file::read(&options) {
            // The read window is kept in the fixture.
            Ok(read) => read,
            // A refusal is the generator's own error text.
            Err(refusal) => panic!("the player's window was refused:\n{refusal}"),
        };
        // What:     `selection::select(&read, &options)` returns the roots and every component and global they reach.
        // Why:      the write-only control needs the same selection the full run makes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const components = selection.select(read, options); // throws on refusal
        // ```
        let components: Vec<Rc<Component>> = match selection::select(&read, &options) {
            // The selected components are kept in the fixture.
            Ok(components) => components,
            // A missing name or selection error is the generator's own error text.
            Err(refusal) => panic!("the player's screens could not be selected:\n{refusal}"),
        };
        // Return the fixture holding the options, the read window and the selected components.
        return PlayerScreens {
            options,
            _read: read,
            components,
            _folder: folder,
        };
    }

    /// What:
    /// The player's desktop window `.slint` file,
    /// in the checkout this test's package sits in.
    /// Why:
    /// the generator reads the same window the Android build generates its screens from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function playerWindow(): string { return join(__dirname, '../../music-player/desktop-app/ui/app_window.slint'); }
    /// ```
    fn player_window() -> std::path::PathBuf {
        // What:     `PathBuf::from(env!("CARGO_MANIFEST_DIR"))` is the package's folder, which owns its path text.
        // Why:      the player window is found from the checkout, not from the process's working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packageFolder = __dirname;
        // ```
        let package_folder: std::path::PathBuf =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        // What:     `.join("..")` climbs one folder;
        //           two joins climb from the package to `package/`,
        //           where `music-player` sits.
        // Why:      the path is built from the checkout, not written as an absolute path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repositoryFolder = join(packageFolder, '..', '..');
        // ```
        let repository_folder: std::path::PathBuf = package_folder.join("..").join("..");
        // Return the player's window path under the package folder.
        return repository_folder
            .join("music-player")
            .join("desktop-app")
            .join("ui")
            .join("app_window.slint");
    }

    /// What:
    /// Times the whole generator pipeline on the player's twenty screens.
    /// Why:
    /// this is what the Android build runs,
    /// so a slowdown anywhere in it reaches the person waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function timeFullRun(): Duration
    /// ```
    fn time_full_run(&self) -> Duration {
        // What:     `Instant::now()` reads the clock before the work.
        // Why:      the span between this reading and the one after the work is its time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = performance.now();
        // ```
        let started: Instant = Instant::now();
        // What:     `window_to_kotlin(&self.options)` runs the whole pipeline;
        //           `match` panics with the refusal on `Err` so a failed run cannot look fast.
        // Why:      a refused run writes no files and would make the turn useless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = windowToKotlin(this.options); // throws on refusal
        // ```
        let files: Vec<(String, String)> = match window_to_kotlin(&self.options) {
            // The produced files.
            Ok(files) => files,
            // The refusal text names the place that stopped the generator.
            Err(refusal) => panic!("the player's screens were refused:\n{refusal}"),
        };
        // What:     `black_box(files)` keeps the produced files observed so the optimiser cannot drop the work.
        // Why:      the result is not otherwise used by the timing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // blackBox(files);
        // ```
        black_box(files);
        // Return the span the whole run took.
        return started.elapsed();
    }

    /// What:
    /// Times writing the already selected components without reading the window again.
    /// Why:
    /// this is the writing part of the full run,
    /// and the control for the reading part.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function timeWritingOnly(): Duration
    /// ```
    fn time_writing_only(&self) -> Duration {
        // The clock reading before the writing.
        let started: Instant = Instant::now();
        // What:     `writing_kotlin::write(&self.components, &self.options)` writes each selected component and the support files;
        //           `match` panics with the refusal on `Err`.
        // Why:      a failed write would look faster than it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = writing_kotlin.write(this.components, this.options); // throws on refusal
        // ```
        let files: Vec<(String, String)> =
            match writing_kotlin::write(&self.components, &self.options) {
                // The produced files.
                Ok(files) => files,
                // The refusal text names the place that stopped the writer.
                Err(refusal) => panic!("the player's screens could not be written:\n{refusal}"),
            };
        // `black_box(files)` keeps the written files observed so the optimiser cannot drop the work.
        black_box(files);
        // Return the span the writing took.
        return started.elapsed();
    }

    /// What:
    /// Times reading the player's window and selecting its twenty screens without writing.
    /// Why:
    /// this is the reading part of the full run,
    /// and the control for the writing part.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function timeReadingAndSelecting(): Duration
    /// ```
    fn time_reading_and_selecting(&self) -> Duration {
        // The clock reading before the reading.
        let started: Instant = Instant::now();
        // What:     `reading_a_slint_file::read(&self.options)` reads and compiles the window;
        //           `match` panics with the refusal on `Err`.
        // Why:      a failed read would look faster than it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = reading_a_slint_file.read(this.options); // throws on refusal
        // ```
        let read: ReadSlint = match reading_a_slint_file::read(&self.options) {
            // The read window.
            Ok(read) => read,
            // The refusal text names the place that stopped the reader.
            Err(refusal) => panic!("the player's window could not be read:\n{refusal}"),
        };
        // What:     `selection::select(&read, &self.options)` selects the same components the full run uses;
        //           `match` panics with the refusal on `Err`.
        // Why:      selecting is part of the full run and not of writing alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const components = selection.select(read, this.options); // throws on refusal
        // ```
        let components: Vec<Rc<Component>> = match selection::select(&read, &self.options) {
            // The selected components.
            Ok(components) => components,
            // The refusal text names the missing component or selection error.
            Err(refusal) => panic!("the player's screens could not be selected:\n{refusal}"),
        };
        // `black_box(components)` keeps the selection observed so the optimiser cannot drop the work.
        black_box(components);
        // Return the span the reading and selecting took.
        return started.elapsed();
    }
}

/// What:
/// The two sides that take turns:
/// the full generator run and writing the selected components alone.
/// Why:
/// a slowdown in reading,
/// selecting or checking the window raises the full run's ratio against writing alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FullAndWritingOnly<'a> = { screens: 'a PlayerScreens };
/// ```
struct FullAndWritingOnly<'a> {
    /// The fixture both sides use.
    screens: &'a PlayerScreens,
}

/// One turn of either side of the first comparison.
impl TimeASide for FullAndWritingOnly<'_> {
    /// What:
    /// Times the full run for the subject and writing alone for the control.
    /// Why:
    /// the comparison asks for a turn until its verdict is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // The subject runs the whole pipeline; the control writes the selected components.
        if side == Side::Subject {
            return self.screens.time_full_run();
        }
        return self.screens.time_writing_only();
    }
}

/// What:
/// The two sides that take turns:
/// writing the selected components alone and reading and selecting the window alone.
/// Why:
/// a slowdown in writing raises the writing ratio against reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritingAndReadingOnly<'a> = { screens: 'a PlayerScreens };
/// ```
struct WritingAndReadingOnly<'a> {
    /// The fixture both sides use.
    screens: &'a PlayerScreens,
}

/// One turn of either side of the second comparison.
impl TimeASide for WritingAndReadingOnly<'_> {
    /// What:
    /// Times writing alone for the subject and reading and selecting for the control.
    /// Why:
    /// the comparison asks for a turn until its verdict is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // The subject writes the selected components; the control reads and selects the window.
        if side == Side::Subject {
            return self.screens.time_writing_only();
        }
        return self.screens.time_reading_and_selecting();
    }
}

/// What:
/// `#[test]` registers this function as a test;
/// it fails when the full run or the writing takes more time than its bound allows against another part of the generator.
/// Why:
/// a slower generator is a slower Android build for whoever runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the player\'s twenty screens cost little beside their own parts', () => {});
/// ```
#[test]
fn the_players_twenty_screens_cost_little_beside_their_own_parts() {
    // What:     `PlayerScreens::new()` reads the player's window once and selects its twenty screens.
    // Why:      a positive control must prove the options generate every screen before timing anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const screens = PlayerScreens.new();
    // ```
    let screens: PlayerScreens = PlayerScreens::new();
    // What:     `window_to_kotlin(&screens.options)` runs the generator once and returns each produced file;
    //           `match` panics with the refusal on `Err`.
    // Why:      a test must prove the generator wrote its screens before timing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const once = windowToKotlin(screens.options); // throws on refusal
    // ```
    let once: Vec<(String, String)> = match window_to_kotlin(&screens.options) {
        // The produced files.
        Ok(files) => files,
        // The refusal text names the place that stopped the generator.
        Err(refusal) => panic!("the player's screens were refused:\n{refusal}"),
    };
    // Walk each of the twenty screens to check its generated file exists and holds text.
    for screen in PLAYER_SCREENS {
        // What:     `.iter().find` looks for the produced pair whose path is this screen's file;
        //           `format!("{screen}.kt")` builds the file name.
        // Why:      a run that stopped early would miss some screens and look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = once.find(([name]) => name === `${screen}.kt`);
        // ```
        let found: Option<&(String, String)> = once
            .iter()
            .find(|(name, _text)| return name == &format!("{screen}.kt"));
        // `match` proves the file exists or stops the test naming the screen.
        let text: &String = match found {
            // The produced pair's text.
            Some((_name, text)) => text,
            // A missing screen names itself in the failure.
            None => panic!("{screen}.kt was not written"),
        };
        // `assert!` ends the test naming the screen when its file is empty.
        assert!(!text.is_empty(), "{screen}.kt is empty");
    }
    // What:     `FullAndWritingOnly { screens: &screens }` builds the first comparison's fixture;
    //           `mut` lets the comparison ask it for turns.
    // Why:      the full run is held to writing alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fullAndWritingOnly = { screens };
    // ```
    let mut full_and_writing_only: FullAndWritingOnly<'_> = FullAndWritingOnly {
        screens: &screens,
    };
    // What:     `compare_two_programs` takes the turns and answers a judgement;
    //           `.expect_within` prints its numbers and stops the test unless within the bound.
    // Why:      every run leaves the ratio it was judged on in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(fullAndWritingOnly, rounds, bounds).expectWithin('the full run against writing alone');
    // ```
    compare_two_programs(
        &mut full_and_writing_only,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: FULL_AGAINST_WRITE_BOUND,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: the full run of the player's twenty screens against writing alone");
    // What:     `WritingAndReadingOnly { screens: &screens }` builds the second comparison's fixture.
    // Why:      writing alone is held to reading and selecting the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writingAndReadingOnly = { screens };
    // ```
    let mut writing_and_reading_only: WritingAndReadingOnly<'_> = WritingAndReadingOnly {
        screens: &screens,
    };
    // What:     `compare_two_programs` and `.expect_within` judge the writing ratio.
    // Why:      the run's log keeps the numbers the verdict was made from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(writingAndReadingOnly, rounds, bounds).expectWithin('writing alone against reading the window');
    // ```
    compare_two_programs(
        &mut writing_and_reading_only,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: WRITE_AGAINST_READ_BOUND,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within(
        "speed: writing the player's twenty screens alone against reading and selecting its window",
    );
}
