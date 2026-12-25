//! Times how soon the built file manager shows its first window,
//! in turns with the smallest GTK 4 window in the same compositor,
//! and counts what it does to the files of its start folder before that window.
//!
//! Run through `pants --no-pantsd export-codegen //package/file-manager/app:test.wayland`.

#![cfg(target_os = "linux")]

/// The crate that starts a program in a headless compositor and times its first window.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     The crate is `package/nested-wayland-session/starting-a-program-in-a-test-rust`.
/// Why:
///     The window tests of this package start their program the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_file_manager_shows_its_first_window_about_as_soon_as_the_smallest_gtk_window() {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "file-manager-first-window");
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    std::fs::write(start_folder.join("a-file.txt"), "fixture\n").expect("write the fixture's file");
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-file-manager").into(),
        arguments: Vec::new(),
        environment: vec![
            ("FM_START_DIR".to_owned(), start_folder.into()),
            ("GDK_DISABLE".to_owned(), "vulkan".into()),
        ],
    };
    let mut control: headless::TimedProgram = headless::smallest_gtk_window(&folder);
    control
        .environment
        .push(("GDK_DISABLE".to_owned(), "vulkan".into()));

    // MEASUREMENT ONLY: replaced by the bound once the spread is known.
    let wev: headless::TimedProgram = headless::TimedProgram {
        path: std::path::PathBuf::from("wev"),
        arguments: Vec::new(),
        environment: Vec::new(),
    };
    for (what, first, second) in [
        ("against the control", &program, &control),
        ("against itself", &program, &program),
        ("control against itself", &control, &control),
        ("wev against itself", &wev, &wev),
    ] {
        let comparison: headless::Comparison = headless::compare_in_turns(
            |side| match side {
                headless::Side::Subject => return compositor.time_to_first_window(first),
                headless::Side::Control => return compositor.time_to_first_window(second),
            },
            0.0,
        );
        println!(
            "{}",
            headless::report_line(&format!("file manager: {what}"), &comparison)
        );
    }
}

/// What:
///     The program that counts disk work for a test in another language,
///     run by Node from its source.
///     `concat!` joins texts while the test is built;
///     `env!("CARGO_MANIFEST_DIR")` is this package's folder.
/// Why:
///     It runs a program under `strace` and fails when the program did more to the named folders than reading
///     each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTER = join(packageFolder, '../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts');
/// ```
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// What:
///     How many files the counted start folder holds.
///     `u32` is a whole number of 32 bits (siblings:
///     `u64`,
///     `usize`).
/// Why:
///     Enough that work done once for every entry stands apart from work done once a start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES = 40;
/// ```
const FILES: u32 = 40;

/// What:
///     Counts what one start does to the files of its start folder until its first window.
/// Why:
///     A slow drive makes every extra look at an entry show before the window does,
///     and a runner's fast drive
///     hides it from a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'looks at each entry once and opens none before its first window', fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_file_manager_looks_at_each_entry_once_before_its_first_window_and_opens_no_file() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "file-manager-disk-work");
    // The folder the file manager lists.
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    // What:     `for number in 0..FILES` counts from 0 to one below `FILES`. `format!` builds the name.
    //           `from_mode(0o000)` takes every permission from the file.
    // Why:      Listing needs no permission on a file, so any opening of one fails and is counted as a failed open,
    //           which the counter allows nowhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < FILES; n += 1) { writeFileSync(path, 'fixture\n'); chmodSync(path, 0); }
    // ```
    for number in 0..FILES {
        let path: std::path::PathBuf = start_folder.join(format!("file-{number}.txt"));
        std::fs::write(&path, "fixture\n").expect("write a fixture file");
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o000))
            .expect("take the file's permissions away");
    }
    // The compositor the file manager opens its window in.
    let compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // What:     Node runs the counter, which runs the file manager under `strace`, counting the start folder.
    //           `--must-open` names what a counted run has to open, so a run that counted nothing fails.
    // Why:      The count is of one real start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counter = spawn('node', [COUNTER, '--what', what, '--folder', startFolder,
    //   '--must-open', startFolder, '--', fileManager], options);
    // ```
    let mut command: std::process::Command = compositor.command(std::path::Path::new("node"));
    // What the counter says, kept in a file so that nothing waits on a full pipe.
    let said: std::path::PathBuf = folder.path.join("counter.log");
    let log: std::fs::File = std::fs::File::create(&said).expect("make the counter's log");
    command
        .arg(COUNTER)
        .args([
            "--what",
            "one start of the file manager until its first window",
        ])
        .arg("--folder")
        .arg(&start_folder)
        .arg("--must-open")
        .arg(&start_folder)
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_monochromatic-file-manager"))
        .env("FM_START_DIR", &start_folder)
        .env("GDK_DISABLE", "vulkan")
        .stdout(
            log.try_clone()
                .expect("a second handle on the counter's log"),
        )
        .stderr(log);
    // The counter, which ends when the file manager does.
    let mut counter: std::process::Child = command.spawn().expect("start the counter");
    compositor.wait_for_a_window(&mut counter);
    compositor.close_the_window();
    // What:     `.wait()` waits for the program's end and answers its status.
    // Why:      The counter judges the counts when the file manager has ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [status] = await once(counter, 'close');
    // ```
    let status: std::process::ExitStatus = counter.wait().expect("wait for the counter");
    // What the counter wrote: the counts, or what was done too often.
    let counts: String = std::fs::read_to_string(&said).expect("read the counter's log");
    println!("{counts}");
    assert!(status.success(), "{counts}");
}
