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

/// What:
///     The most the fastest first window may take,
///     as a multiple of the fastest window of the control.
///     `f64` is a 64-bit fraction,
///     as a TS `number` is.
/// Why:
///     On 2026-12-25 on GitHub's runner (run 51753276083) the file manager took 1.36 times the smallest GTK 4
///     window (110.8 ms against 81.6 ms),
///     the file manager against itself 1.00 and the control against itself 0.99.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 1.75;
/// ```
const MOST_TIMES: f64 = 1.75;

#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_file_manager_shows_its_first_window_about_as_soon_as_the_smallest_gtk_window() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them; `let` declares the
    //           local that owns it, and the folders are removed when it goes out of scope. `env!("CARGO_TARGET_TMPDIR")`
    //           is a folder under Cargo's build folder for a test's files, written into the test while it is built;
    //           the `!` marks a macro, code that writes code. `::` walks a path of names, as `.` walks an object.
    // Why:      The fixtures and the logs go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, name);
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "file-manager-first-window");
    // What:     `.join` appends a name to a path; `std::path::PathBuf` is an owned path (its sibling `&Path` is a
    //           borrowed view). `std::fs::create_dir_all` makes a folder and every missing parent, `std::fs::write`
    //           writes a file, and `.expect` stops the test with that text when either failed.
    // Why:      The program lists a folder with one folder and one file in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(startFolder, 'a-folder'), { recursive: true });
    // writeFileSync(join(startFolder, 'a-file.txt'), 'fixture\n');
    // ```
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    std::fs::write(start_folder.join("a-file.txt"), "fixture\n").expect("write the fixture's file");
    // What:     `let mut` declares a local that may change; `&folder` lends the folder record without giving it up.
    // Why:      The one compositor both programs are started into, one at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compositor = headless.CompositorForTimedStarts.open(folder);
    // ```
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // What:     `headless::TimedProgram { ... }` builds a record of a program's path, arguments and variables.
    //           `env!("CARGO_BIN_EXE_...")` is the path of this package's built program, `.into()` converts a text or
    //           a path into what the field holds, `Vec::new()` is an empty list, `vec![...]` a list written out, and
    //           `.to_owned()` makes an owned copy of a borrowed text.
    // Why:      The program under test, listing the fixture folder. `GDK_DISABLE=vulkan` keeps GTK from picking a graphics card.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = { path: builtProgram, arguments: [], environment: [['FM_START_DIR', startFolder], ['GDK_DISABLE', 'vulkan']] };
    // ```
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-file-manager").into(),
        arguments: Vec::new(),
        environment: vec![
            ("FM_START_DIR".to_owned(), start_folder.into()),
            ("GDK_DISABLE".to_owned(), "vulkan".into()),
        ],
    };
    // What:     `headless::smallest_gtk_window` answers how to start the smallest GTK 4 window;
    //           `.environment.push` adds a variable to its list.
    // Why:      The control opens a window of the same toolkit, with the same variables, and does nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = headless.smallestWindow(folder);
    // control.environment.push(['GDK_DISABLE', 'vulkan']);
    // ```
    let mut control: headless::TimedProgram = headless::smallest_gtk_window(&folder);
    control
        .environment
        .push(("GDK_DISABLE".to_owned(), "vulkan".into()));

    // What:     `&mut compositor` lends it so that the function called may change it; `&program` lends it to read.
    // Why:      Takes turns between the two and fails when the program's fastest first window is over the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFirstWindowWithinTimesOf('the file manager', compositor, program, control, MOST_TIMES);
    // ```
    headless::expect_first_window_within_times_of(
        "the file manager",
        &mut compositor,
        &program,
        &control,
        MOST_TIMES,
    );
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
///     and a runner's fast drive hides it from a time.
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
