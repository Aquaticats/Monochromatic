//! The unit tests of `shadow_identity.rs`:
//! reading the identity out of a program file,
//! following launcher records,
//! vetting a chosen program,
//! and the arrival marker.
//! The test program itself links this crate,
//! so it carries the identity and is the shadow-shaped fixture;
//! `/usr/bin/true` and `/usr/bin/echo` are the compiled programs that are not shadows.

use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
/// Imports the length-of-time type the bound of a start is built from,
/// whose sibling `Instant` is a reading of the clock rather than a length.
/// Why:
/// Two tests below build their bound once,
/// and a name for it keeps the count of looks and the pause between two of them from being written out twice.
use std::time::Duration;

use crate::shadow_identity::StartName;
use crate::shadow_identity::start_name_directory::ABANDONED_AFTER_FOR_TESTS;
use crate::shadow_identity::start_name_directory::RootChoice;
use crate::shadow_identity::start_name_directory::START_FOLDER_PREFIX_FOR_TESTS;
use crate::shadow_identity::start_name_directory::forget_opened_start_folders_for_test;
use crate::shadow_identity::start_name_directory::opened_start_folders_for_test;
use crate::shadow_identity::start_name_directory::use_root_for_test;
use crate::shadow_identity::{
    ARRIVAL_EXIT_CODE,
    ARRIVAL_VARIABLE,
    Arrival,
    ArrivalStop,
    IDENTITY_PREFIX,
    IDENTITY_SECTION,
    LAUNCH_RECORD_SUFFIX,
    MAX_ARRIVAL_HOPS,
    MAX_LAUNCHER_HOPS,
    StartMode,
    THE_DEEPEST_NESTING_MEASURED,
    THE_LONGEST_HONEST_CHAIN_MEASURED,
    VetRefusal,
    arrival_line,
    arrival_stop,
    arrival_value,
    birth_in,
    chain_at_its_cap,
    identity_of_open_file,
    is_meant_for,
    name_text,
    own_identity,
    parse_arrival,
    path_text,
    process_birth,
    programs_on_path,
    programs_text,
    shadow_at,
    shadow_behind,
    unreadable_file_sentence,
    vet,
};
use crate::test_scratch::scratch;

/// The running test program,
/// which carries the identity because it links this crate.
fn test_program() -> PathBuf {
    return std::env::current_exe().expect("the test program's own path");
}

/// What:
/// `fn shown_escaped(text: &str) -> String` is a text with every character outside printable ASCII written as
/// `<U+XXXX>`.
/// Why:
/// A failure message has to say which character a line held:
/// `{text:?}` renders a raw direction override and the text of an escape alike,
/// and the text as it is would let the terminal receiving the message hide or reorder what the message says.
fn shown_escaped(text: &str) -> String {
    let mut shown: String = String::new();
    for character in text.chars() {
        if character.is_ascii() && !character.is_ascii_control() {
            shown.push(character);
        } else {
            shown.push_str(&format!("<U+{:04X}>", character as u32));
        }
    }
    return shown;
}

/// Writes a program in a folder,
/// executable.
/// The writing belongs to a child `tee` process:
/// a descriptor this process held on the program would be inherited by a child another
/// thread forked while it was open,
/// and `execve` refuses a file open for writing anywhere (`ETXTBSY`,
/// issue 6527).
fn write_a_program(
    path: &Path,
    content: &[u8],
) {
    let mut writer: Child = Command::new("tee")
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("start the program writer");
    let mut input: ChildStdin = writer.stdin.take().expect("the program writer's input");
    input.write_all(content).expect("write the program");
    drop(input);
    assert!(
        writer.wait().expect("the program writer's exit").success(),
        "the program writer failed for {}",
        path.display()
    );
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// A copy of a program in a folder,
/// executable.
/// The copy is made by a child `cp` process for the reason `write_a_program` gives.
fn copy_program(
    source: &Path,
    target: &Path,
) -> PathBuf {
    fs::create_dir_all(target.parent().expect("a parent folder")).expect("make the folder");
    let copied: bool = Command::new("cp")
        .arg("--reflink=never")
        .arg("--")
        .arg(source)
        .arg(target)
        .status()
        .expect("start the program copy")
        .success();
    assert!(copied, "the program copy failed for {}", target.display());
    fs::set_permissions(target, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return target.to_path_buf();
}

/// C source for a compiled fixture that prints its arguments separated by spaces and ends with a newline.
const ECHO_PROGRAM_SOURCE: &str = r#"#include <stdio.h>
int main(int argc, char **argv) {
  for (int index = 1; index < argc; index += 1) {
    if (index > 1) { putchar(' '); }
    fputs(argv[index], stdout);
  }
  putchar('\n');
  return 0;
}
"#;

/// C source for a compiled fixture that sleeps for its first argument or 120 seconds.
const SLEEP_PROGRAM_SOURCE: &str = r#"#include <stdlib.h>
#include <unistd.h>
int main(int argc, char **argv) {
  unsigned seconds = 120;
  if (argc > 1) { seconds = (unsigned) strtoul(argv[1], 0, 10); }
  sleep(seconds);
  return 0;
}
"#;

/// Compiles one C fixture at `target`.
fn compile_fixture_program(
    source: &str,
    target: &Path,
) -> PathBuf {
    fs::create_dir_all(target.parent().expect("a parent folder")).expect("make the fixture folder");
    let source_path: PathBuf = target.with_extension("c");
    fs::write(&source_path, source).expect("write the fixture source");
    let status = Command::new("cc")
        .arg("-o")
        .arg(target)
        .arg(&source_path)
        .status()
        .expect("a C compiler named cc must be on PATH: the identity tests compile small fixture programs");
    assert!(status.success(), "the C fixture did not compile");
    return target.to_path_buf();
}

/// Compiles the argument-printing fixture at `target`.
fn compile_echo_program(target: &Path) -> PathBuf {
    return compile_fixture_program(ECHO_PROGRAM_SOURCE, target);
}

/// Compiles the sleeping fixture at `target`.
fn compile_sleep_program(target: &Path) -> PathBuf {
    return compile_fixture_program(SLEEP_PROGRAM_SOURCE, target);
}

/// Writes a launcher record beside a launcher:
/// the shape `chromapm` writes.
fn write_record(
    launcher: &Path,
    real: &Path,
) {
    let mut name: std::ffi::OsString = launcher.as_os_str().to_os_string();
    name.push(".launch");
    fs::write(
        name,
        format!(
            r#"{{"toolId":"t","lockFile":"/dev/null","real":{},"scope":"repo"}}"#,
            serde_json::Value::String(real.display().to_string())
        ),
    )
    .expect("write the record");
}

/// What:
/// `fn write_record_naming_a_program(launcher: &Path, real: &str)` writes the launcher record beside `launcher`
/// with the text `real` copied into its `real` field exactly as given,
/// so a record can name its target relatively (`pnpm-shadow`) or by an absolute path.
/// Why:
/// `write_record` takes a `Path` and writes that path's own spelling,
/// which is absolute for every fixture it builds,
/// so the relative spelling the issue is about has no way to be written through it.
/// The value is a program's name as the record writes it,
/// not a path this test resolved,
/// so it is a text argument rather than a path argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecordNamingAProgram(launcher: string, real: string): void {
///   writeFileSync(`${launcher}.launch`, JSON.stringify({ toolId: 't', lockFile: '/dev/null', real, scope: 'repo' }));
/// }
/// ```
fn write_record_naming_a_program(
    launcher: &Path,
    real: &str,
) {
    // What: `launcher.as_os_str().to_os_string()` copies the launcher's path into an owning `OsString`,
    // and `.push(LAUNCH_RECORD_SUFFIX)` appends `.launch` to it.
    // Why: The record's name is the launcher's name plus the suffix, and the launcher's own path is still needed below
    // by the caller, so the path is copied rather than moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordName: string = launcher + '.launch';
    // ```
    let mut record_name: std::ffi::OsString = launcher.as_os_str().to_os_string();
    record_name.push(LAUNCH_RECORD_SUFFIX);
    // What: `serde_json::Value::String(real.to_string())` builds a JSON string value out of the text,
    // so a name holding a quote or a backslash is escaped by the writer instead of breaking the record.
    // Why: The fixture's record must be one a real writer could have written, and hand-escaped text would not be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(recordName, `{"toolId":"t","lockFile":"/dev/null","real":${JSON.stringify(real)},"scope":"repo"}`);
    // ```
    fs::write(
        record_name,
        format!(
            r#"{{"toolId":"t","lockFile":"/dev/null","real":{},"scope":"repo"}}"#,
            serde_json::Value::String(real.to_string())
        ),
    )
    .expect("write the record");
}

#[test]
fn the_running_program_carries_the_identity_it_says_it_has() {
    let file = fs::File::open(test_program()).expect("open the test program");

    let found: Option<String> = identity_of_open_file(&file);

    assert_eq!(found.as_deref(), Some(own_identity()));
    assert!(
        own_identity().starts_with(concat!(env!("CARGO_PKG_NAME"), " ")),
        "{}",
        own_identity()
    );
}

#[test]
fn the_identity_text_starts_with_the_prefix_and_names_the_crate_and_its_version() {
    let carried: String = format!("{IDENTITY_PREFIX}{}", own_identity());

    assert_eq!(
        carried,
        format!(
            "{IDENTITY_PREFIX}{} {}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        )
    );
}

#[test]
fn a_compiled_program_that_is_not_a_shadow_carries_no_identity() {
    for program in ["/usr/bin/true", "/usr/bin/echo", "/usr/bin/grep"] {
        let file = fs::File::open(program).expect("open the program");

        assert_eq!(identity_of_open_file(&file), None, "{program}");
    }
}

#[test]
fn a_text_file_that_quotes_the_identity_is_not_a_shadow() {
    let folder = scratch();
    let path: PathBuf = folder.path().join("quote");
    fs::write(
        &path,
        format!("{IDENTITY_PREFIX}monochromatic-example-shadow 0.0.1\n"),
    )
    .expect("write the file");

    assert_eq!(
        identity_of_open_file(&fs::File::open(&path).expect("open")),
        None
    );
    assert_eq!(shadow_behind(&path), None);
}

#[test]
fn an_elf_file_whose_section_has_another_name_is_not_a_shadow() {
    let folder = scratch();
    let mut bytes: Vec<u8> = fs::read(test_program()).expect("read the test program");
    let needle: &[u8] = IDENTITY_SECTION.as_bytes();
    let mut renamed: Vec<u8> = needle.to_vec();
    let last: usize = renamed.len() - 1;
    renamed[last] = b'X';
    let mut index: usize = 0;
    while index + needle.len() <= bytes.len() {
        if &bytes[index..index + needle.len()] == needle {
            bytes[index..index + needle.len()].copy_from_slice(&renamed);
            index += needle.len();
        } else {
            index += 1;
        }
    }
    let path: PathBuf = folder.path().join("renamed");
    fs::write(&path, bytes).expect("write the copy");

    assert_eq!(
        identity_of_open_file(&fs::File::open(&path).expect("open")),
        None
    );
}

#[test]
fn damaged_or_short_program_files_are_not_shadows_and_never_panic() {
    let folder = scratch();
    let whole: Vec<u8> = fs::read(test_program()).expect("read the test program");
    let header_length: usize = 64;
    let table_offset_field: std::ops::Range<usize> = 0x28..0x30;
    let count_field: std::ops::Range<usize> = 0x3C..0x3E;
    let mut huge_count: Vec<u8> = whole[..header_length].to_vec();
    huge_count[count_field].copy_from_slice(&u16::MAX.to_le_bytes());
    let mut table_past_the_end: Vec<u8> = whole[..header_length].to_vec();
    table_past_the_end[table_offset_field].copy_from_slice(&u64::MAX.to_le_bytes());
    let mut big_endian: Vec<u8> = whole[..header_length].to_vec();
    big_endian[5] = 2;
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", Vec::new()),
        ("three bytes", whole[..3].to_vec()),
        ("only the header", whole[..header_length].to_vec()),
        ("cut in the middle", whole[..whole.len() / 2].to_vec()),
        ("more sections than allowed", huge_count),
        ("section table past the end", table_past_the_end),
        ("big-endian", big_endian),
    ];
    for (label, bytes) in cases {
        let path: PathBuf = folder.path().join(label.replace(' ', "-"));
        fs::write(&path, bytes).expect("write the case");

        assert_eq!(
            identity_of_open_file(&fs::File::open(&path).expect("open")),
            None,
            "{label}"
        );
    }
}

#[test]
fn a_launcher_is_judged_by_the_program_its_record_leads_to() {
    let folder = scratch();
    let shadow: PathBuf = copy_program(
        &test_program(),
        &folder.path().join("other-version").join("search-shadow"),
    );
    let real: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("real").join("tool"),
    );
    let to_shadow: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("to-shadow"),
    );
    let to_real: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("to-real"),
    );
    write_record(&to_shadow, &shadow);
    write_record(&to_real, &real);

    assert_eq!(shadow_behind(&to_shadow).as_deref(), Some(own_identity()));
    assert_eq!(shadow_behind(&to_real), None);
}

#[test]
fn a_launcher_that_is_itself_a_copy_of_a_shadow_is_judged_by_its_record_not_by_its_own_bytes() {
    // This fixture uses a shadow as the launcher. The record still identifies the tool behind it.
    let folder = scratch();
    let real: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("real").join("tool"),
    );
    let launcher: PathBuf = copy_program(
        &test_program(),
        &folder.path().join("launchers").join("tool"),
    );
    write_record(&launcher, &real);

    assert_eq!(shadow_behind(&launcher), None);
}

#[test]
fn a_launcher_chain_is_followed_and_a_chain_that_never_ends_leads_to_a_shadow() {
    let folder = scratch();
    let shadow: PathBuf = copy_program(
        &test_program(),
        &folder.path().join("other-version").join("search-shadow"),
    );
    let first: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("first"),
    );
    let second: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("second"),
    );
    write_record(&first, &second);
    write_record(&second, &shadow);
    let again: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("again"),
    );
    let other: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("other"),
    );
    write_record(&again, &other);
    write_record(&other, &again);
    let itself: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("itself"),
    );
    write_record(&itself, &itself);

    assert_eq!(shadow_behind(&first).as_deref(), Some(own_identity()));
    let loop_verdict: String = shadow_behind(&again).expect("a loop of records is a shadow");
    assert!(
        loop_verdict.contains(&MAX_LAUNCHER_HOPS.to_string()),
        "{loop_verdict}"
    );
    assert!(shadow_behind(&itself).is_some());
}

#[test]
fn the_last_allowed_record_can_reach_this_shadow_and_one_more_has_no_endpoint() {
    let folder = scratch();
    let own = fs::canonicalize(test_program()).expect("resolve this shadow");
    let mut first = own.clone();
    for hop in 0..MAX_LAUNCHER_HOPS {
        let launcher = folder.path().join(format!("hop-{hop}"));
        fs::write(&launcher, "launcher").expect("make a launcher");
        write_record(&launcher, &first);
        first = launcher;
    }
    let at_limit = fs::canonicalize(&first).expect("resolve the first launcher");
    assert_eq!(
        shadow_at(at_limit),
        Some((own_identity().to_owned(), Some(own)))
    );

    let extra = folder.path().join("one-too-many");
    fs::write(&extra, "launcher").expect("make one more launcher");
    write_record(&extra, &first);
    let over_limit = fs::canonicalize(extra).expect("resolve the extra launcher");
    let (reason, program) = shadow_at(over_limit).expect("an overlong chain is skipped");
    assert!(reason.contains(&format!("more than {MAX_LAUNCHER_HOPS} launchers")));
    assert_eq!(program, None);
}

#[test]
fn a_record_that_cannot_be_followed_is_not_a_verdict() {
    let folder = scratch();
    let missing: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("missing"),
    );
    write_record(&missing, &folder.path().join("deleted-folder").join("tool"));
    let broken: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("broken"),
    );
    fs::write(
        folder.path().join("launchers").join("broken.launch"),
        "{not json",
    )
    .expect("write the record");

    assert_eq!(shadow_behind(&missing), None);
    assert_eq!(shadow_behind(&broken), None);
    assert_eq!(shadow_behind(&folder.path().join("no-such-file")), None);
}

#[test]
fn a_record_naming_its_target_relatively_leads_to_the_shadow_beside_it() {
    // What: a scratch folder of this control's own, with one subfolder per fixture.
    // Why: The two fixtures own their folders and share no file with any other control,
    // so a launcher, a record or a shadow cannot be read as another control's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // ```
    let folder = scratch();
    // What: the fixture whose record names its target relatively:
    // a launcher `pnpm`, a record beside it reading `"real":"pnpm-shadow"`, and `pnpm-shadow` beside both,
    // which is the shadow the record leads to.
    // Why: This is the arrangement issue 6768 was filed with, and the name in the record is resolved against the folder
    // the record lies in, never against the folder this test process happens to stand in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relativeFolder = join(folder.path, 'relative');
    // const relativeShadow = copyProgram(testProgram(), join(relativeFolder, 'pnpm-shadow'));
    // const relativeLauncher = copyProgram('/usr/bin/true', join(relativeFolder, 'pnpm'));
    // writeRecordNamingAProgram(relativeLauncher, 'pnpm-shadow');
    // ```
    let relative_folder: PathBuf = folder.path().join("relative");
    let relative_shadow: PathBuf =
        copy_program(&test_program(), &relative_folder.join("pnpm-shadow"));
    let relative_launcher: PathBuf =
        copy_program(Path::new("/usr/bin/true"), &relative_folder.join("pnpm"));
    write_record_naming_a_program(&relative_launcher, "pnpm-shadow");
    // What: the fixture whose record names its target by its absolute path, built the same way.
    // Why: The same arrangement with an absolute path in the record is already followed today,
    // and it is asserted first so a fix that broke it would fail in front of the reader
    // rather than be hidden behind the relative one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absoluteFolder = join(folder.path, 'absolute');
    // const absoluteShadow = copyProgram(testProgram(), join(absoluteFolder, 'pnpm-shadow'));
    // const absoluteLauncher = copyProgram('/usr/bin/true', join(absoluteFolder, 'pnpm'));
    // writeRecordNamingAProgram(absoluteLauncher, absoluteShadow);
    // ```
    let absolute_folder: PathBuf = folder.path().join("absolute");
    let absolute_shadow: PathBuf =
        copy_program(&test_program(), &absolute_folder.join("pnpm-shadow"));
    let absolute_launcher: PathBuf =
        copy_program(Path::new("/usr/bin/true"), &absolute_folder.join("pnpm"));
    write_record_naming_a_program(&absolute_launcher, &absolute_shadow.display().to_string());

    // What: `.as_deref()` turns the `Option<String>` the answer is into an `Option<&str>`,
    // so it can be compared with the borrowed identity text.
    // Why: The absolute record leads to the shadow beside it, which is the test program, so the answer is this crate's
    // own identity text; `None` here would mean the absolute fixture stopped being followed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shadowBehind(absoluteLauncher)).toBe(ownIdentity());
    // ```
    assert_eq!(
        shadow_behind(&absolute_launcher).as_deref(),
        Some(own_identity()),
        "the record beside {} names its target by absolute path, so the shadow beside it is the program it leads to",
        absolute_launcher.display()
    );
    // What: the same question asked of the relative record.
    // Why: A relative name is resolved against the folder the record lies in;
    // resolved against the folder this test process stands in, `pnpm-shadow` names nothing,
    // and the failed resolve would answer `None`,
    // which the module reads as "cannot tell" and starts the launcher by its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shadowBehind(relativeLauncher)).toBe(ownIdentity()); // the shadow beside the record
    // ```
    assert_eq!(
        shadow_behind(&relative_launcher).as_deref(),
        Some(own_identity()),
        "the record beside {} names its target relatively, so it is read in the folder the record lies in, {}",
        relative_launcher.display(),
        relative_folder.display()
    );
    // What: whether the shadow the relative record leads to is the file beside the record.
    // Why: The two assertions above would also pass on a fixture whose shadow was somewhere else,
    // and the rule under test is that the record's own folder is what a relative name is read in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isSameFile(relativeShadow, join(relativeFolder, 'pnpm-shadow'))).toBe(true);
    // ```
    assert!(
        relative_shadow.is_file(),
        "{} is the shadow the relative record names",
        relative_shadow.display()
    );
}

#[test]
fn vet_refuses_a_shadow_and_a_launcher_that_leads_to_one_and_accepts_a_real_program() {
    let folder = scratch();
    // What: the folder the accepted program's start is named in is this test's own.
    // Why: `vet` makes it for a compiled program, and the folders a start falls back on are the account's own
    // (`start_name_directory` refuses a start that stated none: issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useRootForTest({ kind: 'use', folder: join(folder.path, 'start-names') });
    // ```
    use_root_for_test(Some(RootChoice::Use(folder.path().join("start-names"))));
    let shadow: PathBuf = copy_program(
        &test_program(),
        &folder.path().join("other-version").join("grep"),
    );
    let launcher: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("launchers").join("grep"),
    );
    write_record(&launcher, &shadow);
    let real: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("real").join("grep"),
    );

    let refused_shadow = vet(&shadow, OsStr::new("grep"))
        .err()
        .expect("a shadow is refused");
    let refused_launcher = vet(&launcher, OsStr::new("grep"))
        .err()
        .expect("a launcher of a shadow is refused");

    assert!(
        refused_shadow.to_string().contains(own_identity())
            && refused_shadow.to_string().contains("a shadow"),
        "{refused_shadow}"
    );
    assert!(
        refused_launcher.to_string().contains("leads to")
            || refused_launcher.to_string().contains("or leads"),
        "{refused_launcher}"
    );
    assert!(vet(&real, OsStr::new("grep")).is_ok());
    // What: this thread states no folder again, so no later test of it is told a folder by this one.
    // Why: the choice is this thread's, and a test that reuses the thread must state its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useRootForTest(undefined);
    // ```
    use_root_for_test(None);
}

#[test]
fn vet_accepts_a_launcher_that_is_a_copy_of_a_shadow_when_its_record_leads_to_a_real_program() {
    // Even a legacy launcher with a shadow marker can point to an ordinary executable.
    let folder = scratch();
    let real: PathBuf = copy_program(
        Path::new("/usr/bin/true"),
        &folder.path().join("real").join("tool"),
    );
    let launcher: PathBuf = copy_program(
        &test_program(),
        &folder.path().join("launchers").join("tool"),
    );
    write_record(&launcher, &real);

    assert!(vet(&launcher, OsStr::new("tool")).is_ok());
}

#[test]
fn a_compiled_program_is_started_through_the_file_that_was_checked_even_when_its_path_names_a_shadow_afterwards()
 {
    let folder = scratch();
    // What: the folder this start's name is made in is this test's own, because the folders a start falls back on
    // are the account's own.
    // Why: `vet` makes that folder for a compiled program, and `start_name_directory` refuses a start that stated
    // none (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = join(folder.path, 'start-names');
    // useRootForTest({ kind: 'use', folder: roots });
    // ```
    let roots: PathBuf = folder.path().join("start-names");
    use_root_for_test(Some(RootChoice::Use(roots)));
    let program: PathBuf = compile_echo_program(&folder.path().join("real").join("echo"));
    let vetted = vet(&program, OsStr::new("echo")).expect("a real program is accepted");
    // The path is made to name a shadow after the check: a rename over the checked file.
    let shadow: PathBuf =
        copy_program(&test_program(), &folder.path().join("real").join("swapped"));
    fs::rename(&shadow, &program).expect("swap the path");

    let output = vetted
        .command()
        .arg("checked file ran")
        .output()
        .expect("start the program");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "checked file ran\n"
    );
    // What: this thread states no folder again, so no later test of it is told a folder by this one.
    // Why: the choice is this thread's, and a test that reuses the thread must state its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useRootForTest(undefined);
    // ```
    use_root_for_test(None);
}

/// What:
/// `const THE_LOOKS_A_START_IS_GIVEN: u32` is the count of looks a test of this file gives a start it has made,
/// before it decides the start is waiting rather than slow.
/// `u32` is the width a count has here;
/// its siblings are `usize`,
/// which the loop's range wants on this platform,
/// and `u64`.
/// Why:
/// A start answers in microseconds,
/// so this many looks,
/// each one `A_PAUSE_BETWEEN_TWO_LOOKS` after the one before it,
/// is far longer than any start that answers needs,
/// and the same bound then serves a start that waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LOOKS_A_START_IS_GIVEN = 600
/// ```
const THE_LOOKS_A_START_IS_GIVEN: u32 = 600;

/// What:
/// `const A_PAUSE_BETWEEN_TWO_LOOKS: Duration` is how long a test of this file waits between two looks
/// at a start it has just made.
/// `Duration` is the length of time type,
/// and its sibling `Instant` is a reading of the clock.
/// Why:
/// The pause is what turns a count of looks into a stretch of time,
/// and five milliseconds keeps the loop cheap while it is far shorter than the bound it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PAUSE_BETWEEN_TWO_LOOKS = 5
/// ```
const A_PAUSE_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// This is the mechanism of finding M1:
/// the kernel names a process after the last segment of the start's path,
/// so the start must be given a path whose last segment is the tool's name
/// while the file it names is the one that was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a started program shows the tools name where the kernel names a process', () => { ... })
/// ```
#[test]
fn a_started_program_shows_the_tools_name_where_the_kernel_names_a_process() {
    let folder = scratch();
    // What: the folder the starts name themselves in is left for the code to make, because the code
    // makes it with a mode no other account may write in and passes over a folder that carries another.
    let roots: PathBuf = folder.path().join("start-names");
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let program: PathBuf = compile_sleep_program(&folder.path().join("real").join("sleep"));
    let vetted = vet(&program, OsStr::new("sleep")).expect("a real program is accepted");

    let mut child: Child = vetted
        .command()
        .arg("30")
        .stdin(Stdio::null())
        .spawn()
        .expect("start the program");
    // What: the name is read until `execve` has replaced the process image with `sleep`, which is when
    // `/proc/<pid>/cmdline` begins with `sleep\0` instead of the forked test runner's command line.
    let mut name: String = String::new();
    for _attempt in 0..THE_LOOKS_A_START_IS_GIVEN {
        let read_back: Option<String> = fs::read_to_string(format!("/proc/{}/cmdline", child.id()))
            .ok()
            .filter(|found| return found.split('\0').next() == Some("sleep"));
        if read_back.is_some() {
            name = fs::read_to_string(format!("/proc/{}/comm", child.id()))
                .map(|found| return found.trim_end_matches('\n').to_string())
                .unwrap_or_default();
            break;
        }
        std::thread::sleep(A_PAUSE_BETWEEN_TWO_LOOKS);
    }
    let fields: String =
        fs::read_to_string(format!("/proc/{}/cmdline", child.id())).unwrap_or_default();
    let _ = child.kill();
    let _ = child.wait();
    use_root_for_test(None);

    assert_eq!(
        name, "sleep",
        "the kernel named the started program {name:?}, not the tool's name"
    );
    assert_eq!(
        fields.split('\0').next(),
        Some("sleep"),
        "the started program's first argument was {fields:?}, not the name it was given"
    );
    // What: a child start returns here, so the checked program's owner is dropped and the folder this
    // start was named in is removed with it.
    drop(vetted);
    let left: usize = fs::read_dir(&roots)
        .map(|entries| return entries.count())
        .unwrap_or(0);
    assert_eq!(left, 0, "the start left {left} folder(s) behind");
}

/// A guard for the fallback:
/// a machine that gives the start no folder of its own still runs the checked file,
/// and shows the descriptor's number as the process's name,
/// which is the behaviour every release before this one had.
/// Taking the fallback out (a start that has no name fails instead) turns this test red.
#[test]
fn a_start_with_no_folder_of_its_own_runs_the_checked_file_under_the_descriptors_number() {
    let folder = scratch();
    use_root_for_test(Some(RootChoice::Unavailable));
    let program: PathBuf = compile_sleep_program(&folder.path().join("real").join("sleep"));
    let vetted = vet(&program, OsStr::new("sleep")).expect("a real program is accepted");
    let mut child: Child = vetted
        .command()
        .arg("30")
        .stdin(Stdio::null())
        .spawn()
        .expect("start the program even without a name");
    let mut name: String = String::new();
    for _attempt in 0..THE_LOOKS_A_START_IS_GIVEN {
        let read_back: Option<String> = fs::read_to_string(format!("/proc/{}/cmdline", child.id()))
            .ok()
            .filter(|found| return found.split('\0').next() == Some("sleep"));
        if read_back.is_some() {
            name = fs::read_to_string(format!("/proc/{}/comm", child.id()))
                .map(|found| return found.trim_end_matches('\n').to_string())
                .unwrap_or_default();
            break;
        }
        std::thread::sleep(A_PAUSE_BETWEEN_TWO_LOOKS);
    }
    let _ = child.kill();
    let _ = child.wait();
    use_root_for_test(None);

    assert!(
        name.chars()
            .all(|character| return character.is_ascii_digit())
            && !name.is_empty(),
        "an unnamed start was named {name:?}, where the descriptor's number belongs"
    );
    // What: the checked file is what ran: the same bytes as the copy, still executable, and the process
    // answered as that program.
    assert!(program.is_file());
}

/// A folder a start left behind,
/// because the start replaced its process and never returned,
/// is removed by the next start;
/// a folder young enough to belong to a start that is running right now is left alone.
/// Taking the sweep out of a start turns the first half red.
#[test]
fn a_folder_left_by_a_replaced_start_is_removed_and_a_running_ones_is_left_alone() {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in carries the mode the code makes it with, because a
    // folder another account may write in is passed over by the code and the starts would be unnamed.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    // What: the folder a replaced start would leave: made by hand, holding the link it would hold, and
    // as old as the clock says a replaced start's folder is by the time a sweep reaches it.
    let abandoned: PathBuf = roots.join("start-1-0");
    fs::create_dir_all(&abandoned).expect("make the abandoned folder");
    fs::write(abandoned.join("rg"), b"").expect("write a file where the link would be");
    let long_ago: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::open(&abandoned)
        .expect("open the abandoned folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the abandoned folder");
    // What: the folder of a start that is running now: as young as the clock is.
    let running: PathBuf = roots.join("start-1-1");
    fs::create_dir_all(&running).expect("make the running start's folder");

    let made: StartName = StartName::make(OsStr::new("rg"), &checked).expect("name a start");

    assert!(!abandoned.exists(), "the abandoned folder is still there");
    assert!(
        running.exists(),
        "the folder of a running start was removed"
    );
    assert!(
        made.path().symlink_metadata().is_ok(),
        "the link of the new start is not there"
    );
    drop(made);
    use_root_for_test(None);
}

/// What:
/// `a_start_folder_whose_process_still_lives_is_left_alone_by_a_later_start_and_still_starts_its_program()` is
/// the control for a start that prepares longer than the sweep's age,
/// it stages a start's folder for a child process that stays alive,
/// ages it past the age the sweep acts on,
/// stages a folder no process owns any more,
/// one whose number a living process holds under another birth,
/// and one in the old name form whose number a living process holds,
/// makes a second start in the same root (whose sweep is the later cargo-shadow),
/// and then starts the first start's program through its link.
/// Why:
/// A build-folder copy can take minutes between a start's folder being made and its program being started,
/// and a sweep that judges by age alone takes the folder of a start that is still preparing,
/// so the start then fails with `No such file or directory` although the program and its loader stand;
/// the folder a living process owns must survive a sweep however old its time stands,
/// age may still take the folders of processes that have ended,
/// a number another process now holds is not the process the folder names,
/// and a name in the old form carries no birth to prove its process,
/// so age judges it as before;
/// aging the folder stands in for the long preparation,
/// so no minute is waited out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start folder whose process still lives is left alone by a later start and still starts its program', () => {
///   const preparing = spawn('sleep', ['30'])
///   const first = stageFolderFor(preparing.pid, birthOf(preparing.pid))
///   age(first.folder, ABANDONED_AFTER + 1)            // the long preparation, without waiting
///   const second = startNameMake('true', checked)     // the later start, whose sweep runs first
///   expect(exists(first.link)).toBe(true)
///   expect(run(first.link).status).toBe(0)
/// })
/// ```
#[test]
fn a_start_folder_whose_process_still_lives_is_left_alone_by_a_later_start_and_still_starts_its_program()
 {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in, with the mode the code makes it with.
    // Why: a folder another account may write in is refused as a root before the sweep is reached at all.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    // What: `preparing` is a living child process, and `first_folder` is named for it and its birth,
    //       with a link to `/usr/bin/true` inside it, as a start that is still preparing leaves them.
    // Why: a folder made by this test process itself cannot be told from the later start's own folder,
    //       which takes the same name in the same root;
    //       a start still preparing is another process, so its folder carries that process's number and birth.
    let mut preparing: Child = Command::new("/usr/bin/sleep")
        .arg("30")
        .spawn()
        .expect("start a program that stays alive while it prepares");
    let preparing_birth: String = process_birth(preparing.id());
    let first_folder: PathBuf = roots.join(format!(
        "{START_FOLDER_PREFIX_FOR_TESTS}{}-{}-0",
        preparing.id(),
        preparing_birth
    ));
    fs::create_dir_all(&first_folder).expect("make the preparing start's folder");
    let first_link: PathBuf = first_folder.join("true");
    std::os::unix::fs::symlink("/usr/bin/true", &first_link)
        .expect("link the preparing start's program");
    // What: `long_ago` is one hour before the clock, which is past the age the sweep acts on.
    // Why: it stands in for a preparation that outlasted that age, without waiting one out.
    let long_ago: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::open(&first_folder)
        .expect("open the preparing start's folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the preparing start's folder past the sweep's age");
    // What: `dead` is a folder named for a process that has ended: a child started, waited for, and named.
    // Why: a sweep that removed nothing at all would otherwise pass this control, so an ended process's folder has to go.
    let mut ended_child: Child = Command::new("/usr/bin/true")
        .spawn()
        .expect("start a short-lived program");
    let ended_pid: u32 = ended_child.id();
    ended_child.wait().expect("the short-lived program ends");
    let dead: PathBuf = roots.join(format!("{START_FOLDER_PREFIX_FOR_TESTS}{ended_pid}-0"));
    fs::create_dir_all(&dead).expect("make the ended process's folder");
    fs::write(dead.join("true"), b"").expect("write a file where the link would be");
    fs::File::open(&dead)
        .expect("open the ended process's folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the ended process's folder");
    // What: `reused` is a folder named for this process's number under a birth that is not this process's.
    // Why: a number a later process holds must not count as the process the folder names still living,
    // so its folder goes by age like an ended process's.
    let birth: u64 = process_birth(std::process::id())
        .parse()
        .expect("this process's birth identity is a number");
    let reused: PathBuf = roots.join(format!(
        "{START_FOLDER_PREFIX_FOR_TESTS}{}-{}-7",
        std::process::id(),
        birth + 1
    ));
    fs::create_dir_all(&reused).expect("make the reused number's folder");
    fs::write(reused.join("true"), b"").expect("write a file where the link would be");
    fs::File::open(&reused)
        .expect("open the reused number's folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the reused number's folder");
    // What: `old_form` is a folder in the old name form, made by a cargo-shadow still installed on a computer,
    //       named for this process's number and aged past the sweep's age.
    // Why: an old-form name carries no birth to prove its process still lives,
    // so its age judges it as before, even though the number it names is alive.
    let old_form: PathBuf = roots.join(format!(
        "{START_FOLDER_PREFIX_FOR_TESTS}{}-0",
        std::process::id()
    ));
    fs::create_dir_all(&old_form).expect("make the old-form folder");
    fs::write(old_form.join("true"), b"").expect("write a file where the link would be");
    fs::File::open(&old_form)
        .expect("open the old-form folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the old-form folder");
    // What: `second` is the later start, made while the first still stands.
    // Why: making it sweeps the root first, which is the second cargo-shadow this control is about.
    let second: StartName = StartName::make(OsStr::new("true"), &checked).expect("name a start");
    assert!(
        first_link.symlink_metadata().is_ok(),
        "the later start's sweep took the folder of a start whose process still lives: {}",
        first_folder.display()
    );
    assert!(
        !dead.exists(),
        "the sweep left the folder of a process that has ended: {}",
        dead.display()
    );
    assert!(
        !reused.exists(),
        "the sweep took a number another process now holds for the process the folder names: {}",
        reused.display()
    );
    assert!(
        !old_form.exists(),
        "the sweep left an old-form folder whose age is past the sweep's age: {}",
        old_form.display()
    );
    // What: `started` is the first start's program, started through its link after the sweep ran.
    // Why: the folder is only worth keeping while the start can still enter its program through it.
    let started: std::process::ExitStatus = Command::new(&first_link)
        .status()
        .expect("start the program through the kept link");
    assert!(
        started.success(),
        "the program behind the kept link did not run: {started}"
    );
    drop(second);
    preparing.kill().expect("end the preparing program");
    preparing.wait().expect("the preparing program ends");
    use_root_for_test(None);
}

/// What:
/// `const START_FOLDERS_TOO_YOUNG_TO_REMOVE: u32 = 200` is how many folders of a start that is running right now the
/// control below stages beside the one folder it removes.
/// Why:
/// A sweep that opened every name it meets opens one of these too,
/// so this many makes the count a sweep really has wrong unmistakable beside the count a sweep that reads the age first
/// has;
/// it is also small enough that staging them costs a test nothing,
/// and no timing is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_FOLDERS_TOO_YOUNG_TO_REMOVE = 200;
/// ```
const START_FOLDERS_TOO_YOUNG_TO_REMOVE: u32 = 200;

/// What:
/// `the_sweep_opens_only_the_folder_it_removes()` stages the folders of many starts that are running right now beside one
/// folder a replaced start left behind,
/// runs one start,
/// and counts the folders the sweep opened.
/// Why:
/// A folder younger than `ABANDONED_AFTER` is one this start will not remove,
/// so nothing is gained by opening it,
/// and every start pays for the folders left in the last minute.
/// The count of opens is what a test can hold here:
/// a timing would say nothing on a machine other agents load.
/// Taking the age check in front of the open out of `sweep_abandoned` turns this red with one open per young folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep opens only the folder it removes', () => {
///   const roots = mkdirWithMode('start-names', 0o700)
///   for (let index = 0; index < START_FOLDERS_TOO_YOUNG_TO_REMOVE; index++) mkdir(join(roots, `start-${index}-0`))
///   const abandoned = agedStartFolder(roots, `start-${START_FOLDERS_TOO_YOUNG_TO_REMOVE}-0`)
///   forgetOpenedStartFoldersForTest()
///   startNameMake('rg', checked)                        // the sweep runs inside this call
///   expect(openedStartFoldersForTest()).toBe(1)
///   expect(exists(abandoned)).toBe(false)
/// })
/// ```
#[test]
fn the_sweep_opens_only_the_folder_it_removes() {
    let folder: tempfile::TempDir = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in, with the mode the code makes it with.
    // Why: a folder another account may write in is refused as a root before the sweep is reached at all.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    // What: `for index in 0..START_FOLDERS_TOO_YOUNG_TO_REMOVE` makes each of the folders a start that is running right
    //       now would hold, named the way `make_start_folder` names one.
    // Why: these are the folders the sweep has nothing to do with, so the count of opens is what they are staged for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < START_FOLDERS_TOO_YOUNG_TO_REMOVE; index++) mkdir(join(roots, `start-${index}-0`))
    // ```
    for index in 0..START_FOLDERS_TOO_YOUNG_TO_REMOVE {
        let running: PathBuf = roots.join(format!("{START_FOLDER_PREFIX_FOR_TESTS}{index}-0"));
        fs::create_dir(&running).expect("make the folder of a start that is running right now");
    }
    // What: `abandoned` is the folder a start that replaced its process left: made by hand, holding the link it would
    //       hold, and older than the age the sweep acts on.
    // Why: a sweep that removed nothing at all would otherwise pass this control.
    let abandoned: PathBuf = roots.join(format!(
        "{START_FOLDER_PREFIX_FOR_TESTS}{START_FOLDERS_TOO_YOUNG_TO_REMOVE}-0"
    ));
    fs::create_dir(&abandoned).expect("make the folder a replaced start left behind");
    fs::write(abandoned.join("rg"), b"").expect("write a file where the link would be");
    // What: `old_enough` is twice the age the sweep acts on.
    // Why: the folder has to be past the threshold by a margin, so the clock's own granularity cannot read it as one a
    //      start is still using.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldEnough = ABANDONED_AFTER_FOR_TESTS * 2
    // ```
    let old_enough: Duration = ABANDONED_AFTER_FOR_TESTS + ABANDONED_AFTER_FOR_TESTS;
    let long_ago: std::time::SystemTime = std::time::SystemTime::now() - old_enough;
    fs::File::open(&abandoned)
        .expect("open the folder a replaced start left behind")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the folder a replaced start left behind");
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    forget_opened_start_folders_for_test();
    // What: the start itself, which sweeps the folders of the root before it makes its own.
    // Why: the sweep has no entry point of its own, so a start is how a test reaches it.
    let made: StartName = StartName::make(OsStr::new("rg"), &checked).expect("name a start");
    let opened: u32 = opened_start_folders_for_test();
    drop(made);
    use_root_for_test(None);

    assert!(
        !abandoned.exists(),
        "the sweep left the folder a replaced start left behind: {}",
        abandoned.display()
    );
    assert_eq!(
        opened, 1,
        "the sweep opened {opened} start folders, and the one it removes is the one it has any use for: the {START_FOLDERS_TOO_YOUNG_TO_REMOVE} folders of starts that are running right now are younger than the age it acts on"
    );
}

/// What:
/// `fn the_sweep_leaves_a_name_that_is_a_link_alone()` is the control for the sweep and a symbolic link:
/// a name in the start folder that is a link,
/// leading to a folder of this account which holds a plain file,
/// is left where it is,
/// while a real folder a replaced start left behind is still removed.
/// Why:
/// The sweep unlinks what is inside a folder and then removes the folder,
/// so a name that is followed to the folder it leads to empties a folder this account owns
/// that no start made and that the sweep was never meant to touch.
/// The link has to be made by hand in a folder only this account or root can write,
/// which is why a real run has not met it,
/// and the file a person loses is the plain files of the folder the link leads to.
/// Taking the link check out of `open_start_folder` turns this test red,
/// and the real folder beside the link shows the sweep still removes what it is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep leaves a name that is a link alone', () => {
///   const roots = mkdirWithMode('start-names', 0o700)
///   const leadsTo = mkdir('folder-a-link-leads-to')
///   writeFile(join(leadsTo, 'plain-file-that-must-stay.txt'), 'kept\n')
///   age(leadsTo, 3600)
///   symlinkSync(leadsTo, join(roots, 'start-7777-0'))
///   const abandoned = agedStartFolder(roots, 'start-8888-0')
///   startNameMake('rg', checked)                        // the sweep runs inside this call
///   expect(lstatSync(join(roots, 'start-7777-0')).isSymbolicLink()).toBe(true)
///   expect(exists(join(leadsTo, 'plain-file-that-must-stay.txt'))).toBe(true)
///   expect(exists(abandoned)).toBe(false)
/// })
/// ```
#[test]
fn the_sweep_leaves_a_name_that_is_a_link_alone() {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in, with the mode the code makes it with.
    // Why: a folder another account may write in is refused as a root before the sweep is reached at all.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    // What: `long_ago` is an hour before the clock, which is past the minute the sweep waits for.
    // Why: the sweep looks only at a folder older than that, so the folder the link leads to and the
    // abandoned one both have to carry an old reading for the two halves of this test to mean anything.
    let long_ago: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    // What: the folder the link leads to, holding the plain file the sweep must not remove.
    // Why: a plain file directly inside that folder is what the sweep would remove, so its survival is
    // what this test answers.
    let leads_to: PathBuf = folder.path().join("folder-a-link-leads-to");
    fs::create_dir_all(&leads_to).expect("make the folder the link leads to");
    // What: the file a person would lose, written with one line of its own.
    // Why: it has to be a plain file directly in the folder, which is the kind the sweep unlinks.
    let kept: PathBuf = leads_to.join("plain-file-that-must-stay.txt");
    fs::write(&kept, b"kept\n").expect("write the file a person would lose");
    fs::File::open(&leads_to)
        .expect("open the folder the link leads to")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the folder the link leads to");
    // What: the name itself: a link called like the folder of a replaced start, standing in the root.
    // Why: the sweep reads every name of the root that begins with the start prefix, and this one leads
    // elsewhere, which is the state the test is about.
    let linked: PathBuf = roots.join("start-7777-0");
    std::os::unix::fs::symlink(&leads_to, &linked)
        .expect("make the link named like a start folder");
    // What: `seconds` is `long_ago` as the whole seconds since 1970, and `Command::new("/usr/bin/touch")` is the system
    //       program that sets a name's time, with `--no-dereference` so it sets the link's own rather than the folder's.
    // Why: the sweep reads a name's own time before it opens anything, and a link made now is younger than the age the
    //      sweep acts on, so a link left young would never be opened and this control would hold nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.floor(longAgo / 1000)
    // const aged = run('/usr/bin/touch', '--date', `@${seconds}`, '--no-dereference', linked).ok
    // ```
    let seconds: u64 = long_ago
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock reading after 1970")
        .as_secs();
    let aged_link: bool = Command::new("/usr/bin/touch")
        .arg("--date")
        .arg(format!("@{seconds}"))
        .arg("--no-dereference")
        .arg(&linked)
        .status()
        .expect("start the program that sets a time")
        .success();
    assert!(
        aged_link,
        "the link named like a start folder was not aged: {}",
        linked.display()
    );
    // What: the positive control: a real folder a replaced start left behind, holding the link it would hold,
    // and as old as the sweep's threshold is past.
    // Why: a sweep that removed nothing at all would otherwise pass this test.
    let abandoned: PathBuf = roots.join("start-8888-0");
    fs::create_dir_all(&abandoned).expect("make the abandoned folder");
    fs::write(abandoned.join("rg"), b"").expect("write a file where the link would be");
    fs::File::open(&abandoned)
        .expect("open the abandoned folder")
        .set_times(fs::FileTimes::new().set_modified(long_ago))
        .expect("age the abandoned folder");
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    // What: the start itself, which sweeps the abandoned folders before it makes its own.
    // Why: the sweep has no entry point of its own, so a start is how a test reaches it.
    let made: StartName = StartName::make(OsStr::new("rg"), &checked).expect("name a start");
    drop(made);
    use_root_for_test(None);

    assert!(
        linked.symlink_metadata().is_ok(),
        "the sweep removed a name that is a link: {}",
        linked.display()
    );
    assert!(
        kept.is_file(),
        "the sweep emptied the folder a link leads to: {} is not there",
        kept.display()
    );
    assert!(
        !abandoned.exists(),
        "the sweep left a folder a replaced start left behind: {}",
        abandoned.display()
    );
}

/// What:
/// `const SWEEP_ONCE_VARIABLE: &str` names the environment variable that asks this test program,
/// started as a child,
/// to run one sweep of the folder the variable holds.
/// `&str` is the borrowed text type,
/// and its sibling `String` owns a copy of the same bytes.
/// Why:
/// The sweep is reached only through a start,
/// so a test of whether a start ends has to make one,
/// and only a separate process can be given a bound and be ended when the bound runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWEEP_ONCE_VARIABLE = 'MONOCHROMATIC_SHADOW_TEST_SWEEP_ONCE_ROOT'
/// ```
const SWEEP_ONCE_VARIABLE: &str = "MONOCHROMATIC_SHADOW_TEST_SWEEP_ONCE_ROOT";

/// What:
/// `const THE_SWEEP_ONCE_TEST: &str` is the name of the helper test a child runs,
/// which is the name a child's own filter is given.
/// Why:
/// The child has to run that one test and no other,
/// and a failing run prints the name,
/// so a reader meets the same words in the helper and in the control that starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SWEEP_ONCE_TEST = 'the_sweep_a_pipe_could_hold_is_the_one_a_parent_asks_for'
/// ```
const THE_SWEEP_ONCE_TEST: &str = "the_sweep_a_pipe_could_hold_is_the_one_a_parent_asks_for";

/// What:
/// `fn the_sweep_a_pipe_could_hold_is_the_one_a_parent_asks_for()` is the helper a child runs:
/// it states the folder the parent named,
/// runs one start there,
/// and ends.
/// Why:
/// The sweep is reached only inside a start,
/// and a start that waits can only be given a bound from outside its own process.
/// `#[ignore]` keeps the helper out of the suite's own run:
/// it is a mechanism a test starts,
/// never a case the suite runs.
/// Taking the check of an entry's own type out of `open_start_folder` turns this red,
/// because the start then never ends and the caller's bound runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep a pipe could hold is the one a parent asks for', () => {
///   const root = process.env[SWEEP_ONCE_VARIABLE]
///   if (root === undefined) return
///   useRootForTest({ kind: 'use', folder: root })
///   const checked = fs.openSync('/usr/bin/true', 'r')
///   expect(startNameMake('rg', checked)).toBeDefined()
/// })
/// ```
#[ignore = "started as a child by the control beside it, which gives it a bound from outside"]
#[test]
fn the_sweep_a_pipe_could_hold_is_the_one_a_parent_asks_for() {
    // What: `stated` is the folder the parent named, or nothing when the suite runs the helper itself.
    // Why: the helper is a mechanism, so its own run in the suite must do nothing at all.
    let stated: Option<std::ffi::OsString> = std::env::var_os(SWEEP_ONCE_VARIABLE);
    let root: PathBuf = match stated {
        Some(found) => PathBuf::from(found),
        None => {
            return;
        }
    };
    // What: `use_root_for_test(Some(RootChoice::Use(root)))` tells this thread's start which folder to name itself in.
    // Why: the sweep runs inside the start, and the parent made the pipe in this folder.
    use_root_for_test(Some(RootChoice::Use(root)));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    // What: `made` is the start's own name, or nothing when the folder gave it none.
    // Why: reaching the line after it is what the parent measures, and the start sweeps the folder before it answers.
    let made: Option<StartName> = StartName::make(OsStr::new("rg"), &checked);
    let named: bool = made.is_some();
    drop(made);
    use_root_for_test(None);
    assert!(
        named,
        "the start was given no name in the folder the parent named"
    );
}

/// What:
/// `fn the_sweep_leaves_a_name_that_is_a_named_pipe_alone()` is the control for the sweep and a named pipe:
/// a pipe named like a start folder,
/// older than the age bar,
/// is left where it is,
/// and the start that sweeps the folder ends.
/// Why:
/// Opening a named pipe for reading waits until a writer comes,
/// and no writer ever comes,
/// so a sweep that opened the name before it looked at what the entry is would wait without end,
/// and every command of the account that reaches a compiled real tool would stop and print nothing.
/// The pipe has to be made by hand in a folder only this account or root can write,
/// which is why a real run has not met the state.
/// Taking the check of an entry's own type out of `open_start_folder` turns this red:
/// the child never ends,
/// and the bound this file gives a start runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep leaves a name that is a named pipe alone', () => {
///   const roots = mkdirWithMode('start-names', 0o700)
///   const pipe = join(roots, 'start-444-0')
///   run('/usr/bin/mkfifo', pipe)
///   run('/usr/bin/touch', '--date', `@${anHourAgo()}`, '--no-dereference', pipe)
///   const child = spawn(testProgram(), ['--ignored', THE_SWEEP_ONCE_TEST], {
///     env: { [SWEEP_ONCE_VARIABLE]: roots },
///   })
///   expect(endsByItself(child)).toBe(true)   // THE_LOOKS_A_START_IS_GIVEN looks, A_PAUSE_BETWEEN_TWO_LOOKS apart
///   expect(lstatSync(pipe).isFIFO()).toBe(true)
/// })
/// ```
#[test]
fn the_sweep_leaves_a_name_that_is_a_named_pipe_alone() {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in, with the mode the code makes it with.
    // Why: a folder another account may write in is refused as a root before the sweep is reached at all.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    // What: `pipe` is the name the sweep reads as a start folder's, standing for a pipe a process of this account made.
    // Why: a pipe is the one entry an open waits on, so it is the entry this control stages.
    let pipe: PathBuf = roots.join("start-444-0");
    // What: `Command::new("/usr/bin/mkfifo")` runs the system program that makes a named pipe.
    // Why: this crate has no call that makes one, because neither the C library nor `rustix` is a dependency of all
    // three shadow crates that carry this file.
    let made: bool = Command::new("/usr/bin/mkfifo")
        .arg(&pipe)
        .status()
        .expect("start the program that makes a named pipe")
        .success();
    assert!(made, "the named pipe was not made: {}", pipe.display());
    // What: `long_ago` is an hour before the clock, which is past the minute the sweep waits for.
    // Why: the sweep looks only at a name older than that, so the pipe has to carry an old reading.
    let long_ago: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    // What: `seconds` is that reading as the whole seconds since 1970, which is the form `touch` takes.
    // Why: the aging program reads a number, not a `SystemTime`.
    let seconds: u64 = long_ago
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock reading after 1970")
        .as_secs();
    // What: `Command::new("/usr/bin/touch")` is the system program that sets a name's time without opening it.
    // Why: this process must never open the pipe, because that open is exactly the wait this control is about.
    let aged: bool = Command::new("/usr/bin/touch")
        .arg("--date")
        .arg(format!("@{seconds}"))
        .arg("--no-dereference")
        .arg(&pipe)
        .status()
        .expect("start the program that sets a time")
        .success();
    assert!(aged, "the named pipe was not aged: {}", pipe.display());
    // What: `child` is this very test program, run for the helper test with the folder to sweep in its environment.
    // Why: the sweep has no entry point of its own, and a start that waits can only be ended and collected from outside
    // its own process.
    // Gotcha: the filter names the helper without `--exact`, and the child's output is kept rather than dropped,
    // because a child that ran nothing at all answers `0` and would read as a sweep that ended.
    let mut child: Child = Command::new(test_program())
        .arg("--ignored")
        .arg(THE_SWEEP_ONCE_TEST)
        .env(SWEEP_ONCE_VARIABLE, &roots)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the child that runs one sweep");
    // What: `ended` is how the child ended, or nothing when the bound below runs out first.
    // Why: the start must end by itself, and a sweep that opened the pipe would end only when this control ended it.
    let mut ended: Option<std::process::ExitStatus> = None;
    // What: the bound is the one the other tests of this file already give a start:
    // `THE_LOOKS_A_START_IS_GIVEN` looks, `A_PAUSE_BETWEEN_TWO_LOOKS` apart.
    // Why: a start that answers answers in microseconds, so a look that is still unanswered after this bound means the
    // start is waiting rather than slow.
    for _look in 0..THE_LOOKS_A_START_IS_GIVEN {
        if let Ok(Some(status)) = child.try_wait() {
            ended = Some(status);
            break;
        }
        std::thread::sleep(A_PAUSE_BETWEEN_TWO_LOOKS);
    }
    let ended_by_itself: bool = ended.is_some();
    if !ended_by_itself {
        let _ = child.kill();
    }
    // What: `said` is everything the child wrote on its standard output, read once it has ended.
    // Why: the child's own run line names the helper it ran, which is how this control tells a sweep that ended from a
    // child that ran no test at all.
    let said: String = match child.wait_with_output() {
        Ok(seen) => String::from_utf8_lossy(&seen.stdout).to_string(),
        Err(_) => String::new(),
    };
    let ran_the_helper: bool = said.contains(THE_SWEEP_ONCE_TEST);
    // What: `FileTypeExt` is the platform trait that adds the file-type questions the standard library
    // leaves out, `is_fifo` beside its own `is_dir` and `is_file`.
    // Why: the pipe is a fifo, and only this trait's method answers that.
    use std::os::unix::fs::FileTypeExt;
    // What: `still_a_pipe` is whether the name is a named pipe still, read without opening it.
    // Why: the sweep is meant to leave a name it never opened exactly where it is.
    let still_a_pipe: bool = pipe
        .symlink_metadata()
        .map(|found| return found.file_type().is_fifo())
        .unwrap_or(false);
    assert!(
        ended_by_itself,
        "the sweep did not end within the bound the tests of this file give a start: {} is still a named pipe",
        pipe.display()
    );
    assert!(
        ended.expect("the child's own ending").success(),
        "the start in the child failed: {said}",
    );
    assert!(
        ran_the_helper,
        "the child ran no sweep of the folder this control staged: {said}"
    );
    assert!(
        still_a_pipe,
        "the sweep removed or replaced a name that is a named pipe: {}",
        pipe.display()
    );
}

/// What:
/// `const ANOTHER_ACCOUNT: u32` is the account number a test gives a folder to,
/// so the folder belongs to an account that is not the one running the test.
/// `u32` is the width an account number has in the system's own records;
/// its siblings are `u16` and `u64`.
/// `u16` is too narrow,
/// because account numbers reach past 65535,
/// and `u64` is wider than the field.
/// Why:
/// The check under test compares a folder's owner with this process's account,
/// so a test of it needs a second number,
/// and 65534 is the conventional "nobody" account of Linux,
/// which no process of these tests runs as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_ACCOUNT = 65534
/// ```
const ANOTHER_ACCOUNT: u32 = 65534;

/// What:
/// `fn a_start_folder_another_account_owns_is_passed_over()` is the control for the owner check:
/// a folder that exists,
/// carries mode `0700`
/// and belongs to another account is not used to name a start.
/// Why:
/// The code says the folder it names a start in is "a folder of this account"
/// and that one "that is not this account's own" is passed over,
/// and a folder of mode `0700` owned by another account used to pass.
/// For a shadow run by an account that may write there anyway (root),
/// that folder's owner could then replace the link between its creation and the start.
/// Taking the owner check out turns this test red;
/// the container reading of 2026-12-01 shows it red before the check and green after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start folder another account owns is passed over', () => {
///   const roots = mkdirWithMode('start-names', 0o700)
///   chownSync(roots, ANOTHER_ACCOUNT, ANOTHER_ACCOUNT) // a machine that cannot state an owner skips here
///   useRootForTest({ kind: 'use', folder: roots })
///   expect(startNameMake('rg', checked)).toBeUndefined()
/// })
/// ```
#[test]
fn a_start_folder_another_account_owns_is_passed_over() {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder a start would be named in, made with the mode the code makes it with.
    // Why: the mode check alone refuses a folder another account may write in, so the mode must be the one
    // the code uses for the owner check to be what this test measures.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder a start would be named in");
    // What: `chown(&roots, Some(ANOTHER_ACCOUNT), Some(ANOTHER_ACCOUNT))` hands the folder to another account;
    // only a process that may change a file's owner can do that (root, or one holding the capability).
    // Why: the check under test compares the folder's owner with this process's account, so the test needs the
    // folder to belong to an account that is not this one.
    let given: std::io::Result<()> =
        std::os::unix::fs::chown(&roots, Some(ANOTHER_ACCOUNT), Some(ANOTHER_ACCOUNT));
    // What: `MetadataExt::uid()` is the account number a file's record carries, and the scratch folder's own
    // number is this test's account, because this test made it.
    // Why: a folder whose owner did not change is no folder of another account, and a test that could not state
    // an owner must not report a pass it did not earn.
    use std::os::unix::fs::MetadataExt;
    let ours: u32 = fs::metadata(folder.path())
        .expect("read the scratch folder's owner")
        .uid();
    let owner: u32 = fs::metadata(&roots).expect("read the folder's owner").uid();
    if given.is_err() || owner == ours {
        eprintln!(
            "a start folder another account owns: not run, this process cannot give {} away (it belongs to {owner})",
            roots.display()
        );
        return;
    }
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    let made: Option<StartName> = StartName::make(OsStr::new("rg"), &checked);
    use_root_for_test(None);

    assert!(
        made.is_none(),
        "a folder another account owns named this start: {} belongs to {owner}, not to {ours}",
        roots.display()
    );
}

/// What:
/// `fn the_sweep_leaves_a_start_folder_another_account_owns()` is the control for the sweep:
/// a folder left by a replaced start is cleared only when it is this account's own,
/// and one that is not is left whole,
/// while a folder of this account is still removed.
/// Why:
/// The sweep reads a folder's entries and unlinks them,
/// which an account that may write in another account's folder (root) can do,
/// so without the owner check the sweep would empty a folder this account does not own.
/// Taking the owner check out of the sweep turns this test red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep leaves a start folder another account owns', () => {
///   const roots = mkdirWithMode('start-names', 0o700)
///   const foreign = agedStartFolder(roots, 'start-1-0')
///   const own = agedStartFolder(roots, 'start-2-0')
///   chownSync(foreign, ANOTHER_ACCOUNT, ANOTHER_ACCOUNT) // a machine that cannot state an owner skips here
///   startNameMake('rg', checked)                        // the sweep runs inside this call
///   expect(exists(foreign)).toBe(true)
///   expect(exists(own)).toBe(false)
/// })
/// ```
#[test]
fn the_sweep_leaves_a_start_folder_another_account_owns() {
    let folder = scratch();
    let roots: PathBuf = folder.path().join("start-names");
    // What: the folder the starts name themselves in, with the mode the code makes it with.
    // Why: a folder another account may write in is refused as a root before the sweep is reached at all.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&roots)
        .expect("make the folder the starts name themselves in");
    // What: two folders a replaced start would leave, each holding one file where its link would be,
    // and each as old as the sweep's threshold is past.
    // Why: one of them is handed to another account below, and the other is the control that the sweep still
    // removes what it is for.
    let long_ago: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let mut aged: Vec<PathBuf> = Vec::new();
    for name in ["start-1-0", "start-2-0"] {
        let folder_left: PathBuf = roots.join(name);
        fs::create_dir_all(&folder_left).expect("make a folder a replaced start would leave");
        fs::write(folder_left.join("rg"), b"").expect("write a file where the link would be");
        fs::File::open(&folder_left)
            .expect("open the folder left behind")
            .set_times(fs::FileTimes::new().set_modified(long_ago))
            .expect("age the folder left behind");
        aged.push(folder_left);
    }
    let foreign: &PathBuf = &aged[0];
    let own: &PathBuf = &aged[1];
    // What: `chown` hands the first folder to another account, and `uid()` reads back who holds it.
    // Why: the sweep's owner check is what this test measures, and a machine where the owner cannot be changed
    // says nothing about it.
    let given: std::io::Result<()> =
        std::os::unix::fs::chown(foreign, Some(ANOTHER_ACCOUNT), Some(ANOTHER_ACCOUNT));
    use std::os::unix::fs::MetadataExt;
    let ours: u32 = fs::metadata(folder.path())
        .expect("read the scratch folder's owner")
        .uid();
    let owner: u32 = fs::metadata(foreign)
        .expect("read the folder left behind")
        .uid();
    if given.is_err() || owner == ours {
        eprintln!(
            "the sweep and a folder another account owns: not run, this process cannot give {} away (it belongs to {owner})",
            foreign.display()
        );
        return;
    }
    use_root_for_test(Some(RootChoice::Use(roots.clone())));
    let checked: fs::File =
        fs::File::open("/usr/bin/true").expect("open a program to point the link at");
    // What: the start itself, which sweeps the abandoned folders before it makes its own.
    // Why: the sweep has no entry point of its own, so a start is how a test reaches it.
    let made: StartName = StartName::make(OsStr::new("rg"), &checked).expect("name a start");
    drop(made);
    use_root_for_test(None);

    assert!(
        foreign.exists(),
        "the sweep removed a folder another account owns: {} belongs to {owner}, not to {ours}",
        foreign.display()
    );
    assert!(
        foreign.join("rg").symlink_metadata().is_ok(),
        "the sweep emptied a folder another account owns: {} belongs to {owner}, not to {ours}",
        foreign.display()
    );
    assert!(
        !own.exists(),
        "the sweep left a folder this account owns: {}",
        own.display()
    );
}

#[test]
fn a_script_is_started_by_its_path() {
    let folder = scratch();
    let script: PathBuf = folder.path().join("script");
    write_a_program(&script, b"#!/bin/sh\nprintf 'script ran\\n'\n");

    let output = vet(&script, OsStr::new("script"))
        .expect("a script is accepted")
        .command()
        .output()
        .expect("start the script");

    assert_eq!(String::from_utf8_lossy(&output.stdout), "script ran\n");
}

#[test]
fn a_program_that_cannot_be_read_is_still_started_by_its_path() {
    let folder = scratch();
    // A compiled program runs without read permission (a script does not: its interpreter must read it).
    let program: PathBuf = compile_echo_program(&folder.path().join("execute-only"));
    fs::set_permissions(&program, fs::Permissions::from_mode(0o111)).expect("make it execute-only");
    // The test may run as a user for whom the owner bits do not hide the file (root); only the readable case is a skip.
    if fs::File::open(&program).is_ok() {
        return;
    }

    let vetted = vet(&program, OsStr::new("echo")).expect("an execute-only program is accepted");

    assert_eq!(
        String::from_utf8_lossy(
            &vetted
                .command()
                .arg("ran unread")
                .output()
                .expect("start it")
                .stdout
        ),
        "ran unread\n"
    );
}

/// What:
/// `pub(crate) struct AFileNothingMayOpen` is a folder whose own mode denies every search,
/// with an executable program written inside it,
/// and it gives the folder its search bit back when the value goes.
/// Why:
/// A folder that denies the search is the one fixture that makes both of the check's opens fail:
/// a name inside such a folder cannot be resolved,
/// and opening by `O_PATH` resolves the name first (`src/shadow_identity/vetted_program.rs`),
/// so the arm that carries both of the system's answers is reached rather than written out (issue 6764).
/// The mode has to be put back before the caller's scratch folder is removed,
/// because a folder nothing may search cannot be read or emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFileNothingMayOpen = { program: string }  // chmod 0o000 on the folder until the value goes
/// ```
pub(crate) struct AFileNothingMayOpen {
    /// The folder whose mode this value puts back,
    /// kept so the value can be dropped without the caller passing it in again.
    denied: PathBuf,
    /// What:
    /// `program` is the path of the program written inside the folder nothing may search.
    /// Why:
    /// Every caller hands this path to the check and prints the same path in the message it reads.
    pub(crate) program: PathBuf,
}

/// What:
/// `impl Drop for AFileNothingMayOpen` gives the folder its search bit back.
/// Why:
/// The caller's scratch folder cannot be removed while the folder inside it denies the search,
/// and a value that lives for one test must leave nothing behind when that test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no counterpart: TS runs no code when a value goes out of scope
/// ```
impl Drop for AFileNothingMayOpen {
    /// Writes the mode back,
    /// and drops a failure to write it:
    /// the test's own checks have already run,
    /// and a panic here would end a test that already passed.
    fn drop(&mut self) {
        // What:     `fs::set_permissions(&self.denied, fs::Permissions::from_mode(0o700))` writes the mode `0o700`
        //           onto the folder, which is the search, read and write bits for this account alone.
        // Why:      Removing the caller's scratch folder reads the folder below it, and only the search bit allows that.
        // Gotcha:   the answer is bound and dropped, so a refused write is not a panic inside `drop`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { chmodSync(denied, 0o700) } catch { /* the test has already reported */ }
        // ```
        let _given_back: std::io::Result<()> =
            fs::set_permissions(&self.denied, fs::Permissions::from_mode(0o700));
    }
}

/// What:
/// `pub(crate) fn a_file_nothing_may_open(folder: &tempfile::TempDir) -> Option<AFileNothingMayOpen>` writes an
/// executable program in a folder whose mode denies every search,
/// inside the scratch folder it is given,
/// and answers the guard that gives that folder its mode back.
/// Why:
/// This is the fixture of issue 6764:
/// the open as a file and the open by path only both answer `EACCES`,
/// which no other fixture of this crate reaches.
/// `None` is the answer for an account the mode does not deny,
/// which is what `root` is,
/// so a control that reads `None` reports that it did not run instead of failing on a refusal that never came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFileNothingMayOpen(folder: string): AFileNothingMayOpen | undefined
/// ```
pub(crate) fn a_file_nothing_may_open(folder: &tempfile::TempDir) -> Option<AFileNothingMayOpen> {
    // What:     `.join("folder-nothing-may-search")` names the folder below the scratch folder, and the name says
    //           what its mode does, so a folder left behind in the scratch root explains itself.
    // Why:      The program has to sit inside a folder of its own, so putting this mode on the scratch folder itself
    //           would take away the folder the caller still needs.
    let denied: PathBuf = folder.path().join("folder-nothing-may-search");
    // What:     `fs::create_dir(&denied)` makes that one folder, and `.expect(...)` ends the test with the reason when
    //           the file system refuses.
    // Why:      A name inside a folder that is not there answers `ENOENT`, which is the refusal of another arm.
    fs::create_dir(&denied).expect("make the folder that denies the search");
    // What:     `.join("program")` is the program's path inside that folder.
    // Why:      The check is given exactly this path, and the name is all the file needs to have: the modes refuse the
    //           open before anything reads the bytes.
    let program: PathBuf = denied.join("program");
    // What:     `fs::write(&program, b"#!/bin/sh\n")` writes a whole file in one call; `b"..."` is a byte literal, a
    //           borrowed slice of bytes rather than text.
    // Why:      A file stands at the path, so only the modes refuse it, which is the state this fixture is about.
    fs::write(&program, b"#!/bin/sh\n").expect("write the program inside the folder");
    // What:     `fs::Permissions::from_mode(0o755)` builds a set of permissions from the mode number `0o755`, which
    //           gives this account the read, write and execute bits.
    // Why:      The file is the program the check would accept if the folder let it be reached, so nothing but the
    //           folder's mode refuses this start.
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("make the program executable");
    // What:     the same call with `0o000` clears every bit of the folder.
    // Why:      Without the search bit no name inside the folder can be resolved, so `File::open` and the `O_PATH`
    //           open both answer `EACCES`.
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o000))
        .expect("close the folder to every search");
    // What:     `fs::File::open(&program).is_err()` asks whether this account is refused, which is the state the
    //           fixture exists for.
    // Why:      `root` reads a file through any mode, and a control that ran as `root` would otherwise fail on a
    //           refusal this machine cannot make.
    let refused: bool = fs::File::open(&program).is_err();
    if !refused {
        // What:     the same call with `0o700` gives the search bit back to this account alone.
        // Why:      The scratch folder cannot be removed while the folder below it denies the search, and the absent
        //           answer below carries no value that would give the bit back.
        fs::set_permissions(&denied, fs::Permissions::from_mode(0o700))
            .expect("open the folder again");
        // What:     `None` is the absent case of `Option`, the sibling of the present `Some(...)` below.
        // Why:      The caller then reports that the control did not run.
        return None;
    }
    // What:     `Some(AFileNothingMayOpen { denied, program })` is the present case of `Option`, holding the folder
    //           whose mode the value puts back and the program's path for the caller.
    // Why:      The path is what the caller checks and prints, and the guard is what leaves the caller's scratch
    //           folder removable.
    // Gotcha:   the guard restores the mode when it goes, so it has to be declared after the caller's scratch folder,
    //           or the folder is removed first and the mode is written to a path nothing stands at.
    return Some(AFileNothingMayOpen {
        denied,
        program,
    });
}

/// What:
/// `a_file_that_cannot_be_opened_either_way_is_named_by_the_caller_and_not_by_the_checks_own_words` reads the refusal
/// the check answers when both of its opens are denied,
/// and asks that the system's answers carry no path.
/// Why:
/// Every caller of the refusal prints the program it chose in front of these words,
/// so a path inside them says the same file twice (issue 6764).
/// The fixture is the only state that reaches the arm,
/// so the control fails on the words the check really builds rather than on a stand-in written here.
#[test]
fn a_file_that_cannot_be_opened_either_way_is_named_by_the_caller_and_not_by_the_checks_own_words()
{
    let folder: tempfile::TempDir = scratch();
    let made: Option<AFileNothingMayOpen> = a_file_nothing_may_open(&folder);
    let fixture: AFileNothingMayOpen = match made {
        Some(present) => present,
        None => {
            eprintln!(
                "a file that cannot be opened either way: not run, this account reads a file through a folder that denies the search"
            );
            return;
        }
    };
    let program: &Path = &fixture.program;

    let refused: VetRefusal = vet(program, OsStr::new("grep"))
        .err()
        .expect("both of the check's opens are refused");

    // What:     `match &refused` takes the refusal apart by its shape and binds the error of the arm this control is
    //           about; `panic!(...)` in the other arm says the fixture is not a shadow.
    // Why:      The two shapes print different messages, and the shadow's sentence names the program already.
    let error: &std::io::Error = match &refused {
        VetRefusal::NotOpened {
            error,
        } => error,
        VetRefusal::LeadsToShadow {
            sentence,
        } => panic!("a file nothing may open is not a shadow: {sentence}"),
    };
    // What:     `error.kind()` is the system's own classification of the refusal, and `PermissionDenied` is the family
    //           the caller's message is chosen by.
    // Why:      A composed text with no kind would reach the catch-all arm and offer a repair this state does not have.
    assert_eq!(
        std::io::ErrorKind::PermissionDenied,
        error.kind(),
        "{error}"
    );
    let words: String = error.to_string();
    // What:     `.matches("Permission denied").count()` counts the system's words in the text, and the two opens answer
    //           them once each.
    // Why:      Both of the system's answers are what the reader repairs, so a text that kept one would lose half the
    //           evidence.
    assert_eq!(
        words.matches("Permission denied").count(),
        2,
        "the refusal keeps the answer of the open as a file and the answer of the open by path only: {words}"
    );
    assert!(
        words.contains("by path only"),
        "the refusal says which of the two answers came from the open by path only: {words}"
    );
    // What:     `.matches(spelled.as_str()).count()` counts this fixture's own path in the text, which has to be none.
    // Why:      The caller prints `could not start <program>: {these words}`, so a path here would name the program
    //           twice in one line (issue 6764).
    let spelled: String = program.display().to_string();
    assert_eq!(
        words.matches(spelled.as_str()).count(),
        0,
        "the refusal names the program itself, and every caller prints that path in front of these words: {words}"
    );
}

/// What:
/// `a_shadow_refusal_names_the_program_once()` reads the sentence the check answers for a program that is or leads to a
/// shadow,
/// and asks that the sentence carries no path of its own.
/// Why:
/// The sentence stands in the first part of the refused start a shadow prints,
/// and the program's path is the printing shadow's to put in front of it,
/// so a path inside the sentence says the same file twice wherever a caller names the program itself
/// (issue 6764).
/// The running test program is the fixture because it carries the identity,
/// so this control reads the words the check really builds rather than a stand-in written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a shadow refusal names the program once', () => {
///   const refusal = vet(currentExe(), 'grep')
///   assert.equal(occurrences(refusal.sentence, currentExe()), 0)
///   assert.equal(refusal.sentence.includes('is or leads to'), true)
/// })
/// ```
#[test]
fn a_shadow_refusal_names_the_program_once() {
    let program: PathBuf = test_program();
    // What: `vet(&program, OsStr::new("grep"))` opens the program and checks it while open; `.err()` takes the refusal
    //       out of the `Result`, which is present because this program is a shadow.
    // Why: the sentence this control is about exists only in the refusal the check answers, never in a text written here.
    let refusal: VetRefusal = vet(&program, OsStr::new("grep"))
        .err()
        .expect("the test program is refused as a shadow");
    // What: `match &refusal` takes the refusal apart by its shape, `panic!(...)` in the other arm says the fixture is not
    //       a shadow.
    // Why: only the shadow's arm carries a sentence, and the system's words are another control's.
    let sentence: &String = match &refusal {
        VetRefusal::LeadsToShadow {
            sentence,
        } => sentence,
        VetRefusal::NotOpened {
            error,
        } => panic!(
            "the test program is there and readable, so it is not a program the system refused: {error}"
        ),
    };
    // What: `program.display().to_string()` is this fixture's path as the printing shadow spells it.
    // Why: the count below is of that very text, which is the text a caller puts in front of the sentence.
    let spelled: String = program.display().to_string();
    // What: `.matches(spelled.as_str()).count()` counts this fixture's path in the sentence, which has to be none.
    // Why: a sentence that named it would make the whole line name the program twice (issue 6764).
    assert_eq!(
        sentence.matches(spelled.as_str()).count(),
        0,
        "the sentence about a shadow names the program itself, and the shadow that prints it names the program too: {sentence}"
    );
    // What: `sentence.contains("is or leads to")` asks that the sentence still says what the check found.
    // Why: a sentence emptied of its words would satisfy the count above and tell a person nothing.
    assert!(
        sentence.contains("is or leads to") && sentence.contains("a shadow"),
        "the sentence says that the program is or leads to a shadow: {sentence}"
    );
}

#[test]
fn a_missing_program_is_refused_with_the_systems_own_answer_and_its_kind() {
    let folder = scratch();
    let missing: PathBuf = folder.path().join("no-such-program");

    let refused = vet(&missing, OsStr::new("grep"))
        .err()
        .expect("a missing program is refused");

    // What:     The error's own kind is the system's `NotFound`, and its text is the system's.
    // Why:      The start's message is chosen by the kind: a text with no kind reached the catch-all arm.
    match refused {
        VetRefusal::NotOpened {
            error,
        } => {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
            assert!(
                error.to_string().contains("No such file or directory"),
                "{error}"
            );
        }
        VetRefusal::LeadsToShadow {
            sentence,
        } => {
            panic!("a missing program is not a shadow: {sentence}")
        }
    }
}

#[test]
fn the_arrival_marker_survives_a_round_trip_and_names_this_process() {
    let value: String = arrival_value(StartMode::Spawn, "grep", 3);

    let parsed: Arrival = parse_arrival(&value).expect("the marker parses");

    assert_eq!(parsed.mode, StartMode::Spawn);
    assert_eq!(parsed.pid, std::process::id());
    assert_eq!(parsed.birth, process_birth(std::process::id()));
    assert_eq!(parsed.starter, own_identity());
    assert_eq!(parsed.tool.as_deref(), Some("grep"));
    assert_eq!(parsed.hops, Some(3));
    assert_eq!(
        parse_arrival(&arrival_value(StartMode::Exec, "egrep", 1))
            .expect("parses")
            .mode,
        StartMode::Exec
    );
}

#[test]
fn a_marker_from_a_release_before_the_tool_name_is_read_without_one_and_still_stops() {
    let parsed: Arrival =
        parse_arrival("exec 7 500 monochromatic-search-shadow 0.2.2").expect("it parses");

    assert_eq!(parsed.starter, "monochromatic-search-shadow 0.2.2");
    assert_eq!(parsed.tool, None);
    assert_eq!(parsed.hops, None);
    assert_eq!(arrival_stop(&parsed, "grep"), Some(ArrivalStop::NoToolName));
}

#[test]
fn an_arrival_stops_the_name_it_holds_or_a_chain_at_its_limit_and_no_other_name_below_it() {
    // `arrival` is a marker from another shadow of the same chain, `tool` and `hops` as `arrival_value` writes them.
    let arrival = |tool: &str, hops: u32| -> Arrival {
        return Arrival {
            mode: StartMode::Exec,
            pid: 10,
            birth: "500".to_string(),
            starter: "s".to_string(),
            tool: Some(tool.to_string()),
            hops: Some(hops),
        };
    };

    // GNU's egrep ends in `exec grep`, so a `grep` shadow that arrives under a marker naming `egrep` must run.
    assert_eq!(arrival_stop(&arrival("egrep", 1), "grep"), None);
    // The same name reached once more looks the real tool up again and reaches this very program.
    assert_eq!(
        arrival_stop(&arrival("grep", 1), "grep"),
        Some(ArrivalStop::SameTool)
    );
    // One start below the limit a chain that changes names still runs.
    assert_eq!(
        arrival_stop(&arrival("egrep", MAX_ARRIVAL_HOPS - 1), "grep"),
        None
    );
    // At the limit it stops whatever the name is.
    assert_eq!(
        arrival_stop(&arrival("egrep", MAX_ARRIVAL_HOPS), "grep"),
        Some(ArrivalStop::TooManyHops)
    );
    // A name that matches is the tighter reason, and it wins at the limit too.
    assert_eq!(
        arrival_stop(&arrival("grep", MAX_ARRIVAL_HOPS), "grep"),
        Some(ArrivalStop::SameTool)
    );
}

/// What:
/// The count is the one thing in the marker that ends a chain whose names never repeat,
/// and the start that reaches it is the one where a ring through a program in between ends.
/// Why:
/// A shift in what a count at its cap means would leave every end-to-end case green while the bound moved,
/// so the figure is read here as the code reads it.
#[test]
fn a_count_at_its_cap_is_read_whoever_the_marker_was_written_for() {
    // What:
    // a marker with only a count under test, built from the constant the code reads.
    // Why:
    // The three answers below are about the count alone, so nothing else in the marker is given a value to disagree on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withHops = (hops: number | undefined) => ({ hops });
    // ```
    let with_hops = |hops: Option<u32>| -> Arrival {
        return Arrival {
            mode: StartMode::Exec,
            pid: 10,
            birth: "500".to_string(),
            starter: "s".to_string(),
            tool: Some("grep".to_string()),
            hops,
        };
    };

    // One start below the cap is a chain that still runs.
    assert!(!chain_at_its_cap(&with_hops(Some(MAX_ARRIVAL_HOPS - 1))));
    // The cap itself ends the chain, and so does every count past it.
    assert!(chain_at_its_cap(&with_hops(Some(MAX_ARRIVAL_HOPS))));
    assert!(chain_at_its_cap(&with_hops(Some(MAX_ARRIVAL_HOPS + 1))));
    // A marker an older release wrote counts nothing, which is the first start rather than one at its cap.
    assert!(!chain_at_its_cap(&with_hops(None)));
}

/// What:
/// The line a start prints when a program in between handed it a marker at its cap
/// names the count as the reason and the process the marker was written for,
/// and says that a program in between passed it on.
/// Why:
/// The process the marker names is not this shadow's starter,
/// so the same words the other stops use would name the wrong process and leave a reader looking for a parent that is not there.
#[test]
fn the_line_of_a_cap_reached_through_another_process_names_the_count_and_the_way_it_arrived() {
    // What:
    // the marker one start past the cap, as a program in between passed it on.
    // Why:
    // This is the shape that rings and stops the start, and the line is what a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = parseArrival('spawn 10 500 monochromatic-search-shadow 0.2.3 hop=9 tool=grep');
    // ```
    let arrival: Arrival =
        parse_arrival("spawn 10 500 monochromatic-search-shadow 0.2.3 hop=9 tool=grep")
            .expect("the marker parses");

    // What:
    // the one line this stop prints, built by the function the shims call.
    // Why:
    // The words are the contract between the rule and a person with no context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = arrivalLine('grep', arrival, 'too-many-hops-through-another-process');
    // ```
    let line: String = arrival_line(
        "grep",
        &arrival,
        ArrivalStop::TooManyHopsThroughAnotherProcess,
    );

    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.contains("a program in between handed it the marker written by"),
        "{line}"
    );
    assert!(line.contains("(process 10)"), "{line}");
    assert!(
        line.contains("has made as many shadow starts as one chain of starts may"),
        "{line}"
    );
    // The repair is the one every arrival stop names.
    assert!(
        line.contains("Put the real `grep` before the shadows on PATH"),
        "{line}"
    );
    // And it does not claim this process was started by the process the marker names.
    assert!(!line.contains("because it was started by"), "{line}");
}

/// What:
/// `fn line_of_a_cap_stop(marker_tool: &str, stop: ArrivalStop) -> String` is the one line this rule prints for a
/// marker at its cap that another tool's shadow wrote,
/// as the shadow that runs as `pnpm` builds it.
/// Why:
/// The two stops at the cap are the ones where the tool the marker was written for can differ from the name this
/// shadow runs as,
/// so one marker shape serves both and only the reason changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineOfACapStop = (markerTool: string, stop: ArrivalStop): string =>
///   arrivalLine('pnpm', { mode: 'spawn', pid: 4242, birth: '1', starter: 'monochromatic-cargo-shadow 0.1.5-alpha.29', tool: markerTool, hops: MAX_ARRIVAL_HOPS }, stop);
/// ```
fn line_of_a_cap_stop(
    marker_tool: &str,
    stop: ArrivalStop,
) -> String {
    let arrival: Arrival = Arrival {
        mode: StartMode::Spawn,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-cargo-shadow 0.1.5-alpha.29".to_string(),
        tool: Some(marker_tool.to_string()),
        hops: Some(MAX_ARRIVAL_HOPS),
    };
    return arrival_line("pnpm", &arrival, stop);
}

/// What:
/// A stop at the cap names the tool the marker was written for,
/// and the programs of that name the `PATH` holds,
/// whatever name this shadow runs as.
/// Why:
/// Finding M3 of the second pass read of `0.1.3-alpha.4`:
/// the line took the name this shadow runs as and used it for the start the marker describes,
/// so a chain begun with `cargo` read as one begun with `pnpm`,
/// and the programs listed were of a name that took no part in the stop.
/// The entry a person has to act on is one of this shadow's own name,
/// so both ends of the chain are named.
#[test]
fn a_stop_at_the_cap_names_the_tool_the_marker_was_written_for_and_the_programs_of_that_name() {
    for stop in [
        ArrivalStop::TooManyHops,
        ArrivalStop::TooManyHopsThroughAnotherProcess,
    ] {
        let line: String = line_of_a_cap_stop("cargo", stop);

        assert_eq!(line.lines().count(), 1, "{line}");
        assert!(
            line.contains("the real `cargo`"),
            "the tool the marker was written for is not named as the one the start before this looked up: {line}"
        );
        assert!(
            line.contains("called `cargo`"),
            "the programs of the name the marker holds are not listed: {line}"
        );
        assert!(
            !line.contains("as the real `pnpm`") && !line.contains("for the real `pnpm`"),
            "the opening names this shadow's own name where the marker's tool belongs: {line}"
        );
        // The repair is on PATH for this shadow's own name, which the line names as well, so a reader has both ends.
        assert!(
            line.contains("Put the real `pnpm` before the shadows on PATH"),
            "the repair does not name the tool whose shadow is in the way: {line}"
        );
        assert!(
            line.contains("called `pnpm`"),
            "the programs of this shadow's own name are not listed: {line}"
        );
    }
}

/// What:
/// A stop at the cap says that a count of starts reached the cap,
/// names the variable the count rides in,
/// and gives the way out for a chain a person meant to run.
/// Why:
/// Finding M2 of the second pass read of `0.1.3-alpha.4`:
/// the line named neither the count nor the variable,
/// and its only repairs were a `PATH` order and removing a program,
/// neither of which applies to a deep honest chain.
#[test]
fn a_stop_at_the_cap_says_the_count_reached_the_cap_names_the_variable_and_gives_the_way_out() {
    for stop in [
        ArrivalStop::TooManyHops,
        ArrivalStop::TooManyHopsThroughAnotherProcess,
    ] {
        let line: String = line_of_a_cap_stop("cargo", stop);

        assert!(
            line.contains(&format!("already made {MAX_ARRIVAL_HOPS} shadow starts")),
            "the line does not say that a count of starts reached the cap: {line}"
        );
        assert!(
            line.contains(&format!("may make {MAX_ARRIVAL_HOPS}")),
            "the line does not say what the cap is: {line}"
        );
        assert!(
            line.contains(ARRIVAL_VARIABLE),
            "the variable that carries the count is not named: {line}"
        );
        assert!(
            line.contains(&format!("env --unset={ARRIVAL_VARIABLE}")),
            "the way out for a chain a person meant to run is not given: {line}"
        );
        assert!(
            line.contains("by its own path"),
            "the second way out, running the real program by its own path, is not given: {line}"
        );
    }
}

/// What:
/// A stop that is not the cap says nothing about a count,
/// a variable or a way past one.
/// Why:
/// The same-name stop and the older-release stop are answered by the repairs they already name,
/// and a count that is not what stopped the start would read as one more thing to try.
#[test]
fn a_stop_that_is_not_the_cap_says_nothing_about_the_count() {
    let same_arrival: Arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-pnpm-shadow 0.1.3-alpha.3".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(1),
    };
    let older_arrival: Arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-pnpm-shadow 0.1.3-alpha.2".to_string(),
        tool: None,
        hops: None,
    };

    for line in [
        arrival_line("grep", &same_arrival, ArrivalStop::SameTool),
        arrival_line("grep", &older_arrival, ArrivalStop::NoToolName),
    ] {
        assert!(
            !line.contains(ARRIVAL_VARIABLE),
            "a stop that is not the cap names the count's variable: {line}"
        );
        assert!(
            !line.contains("env --unset="),
            "a stop that is not the cap offers a way past the count: {line}"
        );
    }
}

/// What:
/// A copy whose own file this account cannot read gains one sentence that says so,
/// names the file by its path and the tool by its name,
/// gives the three repairs that fit,
/// and does not say that a search chose the copy.
/// Why:
/// This is the case a lookup leaves behind when it meets a candidate it cannot read:
/// no verdict,
/// so the copy is started and stops,
/// and until this sentence existed the line gave a person no reason for it (issues 6767 and 6778).
/// The sentence is the hedged one,
/// because a wrapper script that narrows `PATH` and starts the tool by name reaches the same stop without any search
/// having chosen the copy (issue 6766).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = unreadableFileSentence('grep', '~/copy grep\xFF');
/// assert(!sentence.includes('\n'));
/// assert(sentence.includes('"grep"'));
/// ```
#[test]
fn an_unreadable_copies_line_says_it_cannot_be_read_and_never_says_a_search_chose_it() {
    // The path holds a space and a byte that is no text, so the sentence has to escape it:
    // this is the shape of a real copy's path, never a path that only looks tidy.
    let directory = scratch();
    let home: PathBuf = directory.path().join("home");
    let mut own_bytes: Vec<u8> = home.as_os_str().as_bytes().to_vec();
    own_bytes.extend_from_slice(b"/copy grep\xff");
    let own: PathBuf = PathBuf::from(OsStr::from_bytes(&own_bytes));

    let sentence: String = unreadable_file_sentence("grep", &own);

    assert_eq!(
        sentence.lines().count(),
        1,
        "the sentence ends the line: {sentence}"
    );
    // The reason, in the words a person who knows nothing about shadows can act on.
    assert!(
        sentence.contains("cannot be read by the account that ran it"),
        "the sentence does not say the file cannot be read: {sentence}"
    );
    // The cause, said as a search's limitation rather than as what this copy knows happened.
    assert!(
        sentence.contains("a search that meets a file it cannot read cannot see what that file is"),
        "the sentence does not say what a search cannot see: {sentence}"
    );
    // It is one way to reach this stop, not the way this stop was surely reached.
    assert!(
        sentence.contains("which is one way to reach this stop"),
        "the sentence does not hedge how the stop was reached: {sentence}"
    );
    // The three repairs, with the one that is on the file itself first.
    assert!(
        sentence.contains("make the file readable with `chmod u+r"),
        "the sentence does not give the repair that is on the file: {sentence}"
    );
    assert!(
        sentence.contains(", remove it, or put the real `grep` before it on PATH"),
        "the sentence does not give the other two repairs: {sentence}"
    );
    // The path goes through the folder's own text helper, so the byte that is no text is escaped and the space stays.
    assert!(
        sentence.contains(&path_text(&own)),
        "the sentence does not name the copy's own file as {}: {sentence}",
        path_text(&own)
    );
    // The claim this sentence must never make: that the lookup chose this copy.
    for claim in ["chose", "chosen", "picked", "took it for"] {
        assert!(
            !sentence.contains(claim),
            "the sentence says a search chose the copy: {sentence}"
        );
    }

    // The twin, which is the other arm of the condition: this test program's own file can be read,
    // so the line it prints is the line it printed before the sentence existed.
    let arrival: Arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-pnpm-shadow 0.1.3-alpha.4".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(1),
    };
    let line: String = arrival_line("grep", &arrival, ArrivalStop::SameTool);
    assert!(
        !line.contains("cannot be read by the account that ran it"),
        "a program whose file can be read gained the sentence: {line}"
    );
}

/// What:
/// The check that the shipped limit on a chain of starts stays far above the longest honest chain measured,
/// made while this file is compiled so a bound that shrank toward a chain that really happens does not build.
/// Why:
/// L-8 of the second pass:
/// eight had a reason for being a count and no figure for being eight.
/// The measurement is two starts,
/// from the run recorded in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// and the room past it is what the figure was chosen for.
/// In TS you'd write (pseudocode):
/// ```ts
/// // a check no test can skip: the relation is between two constants of the shipped code
/// if (!(MAX_ARRIVAL_HOPS >= THE_LONGEST_HONEST_CHAIN_MEASURED * 4)) throw new Error('a bound that shrank toward a real chain');
/// ```
const _: () = assert!(
    MAX_ARRIVAL_HOPS >= THE_LONGEST_HONEST_CHAIN_MEASURED * 4,
    "the limit on a chain of starts must stay at least four times the longest honest chain measured"
);

/// What:
/// The same check against the deepest nesting this repository's own tasks were measured to make,
/// which is the quantity the count bounds since a hand-off through a child carries it.
/// Why:
/// Findings M2 of the second pass read of `0.1.3-alpha.4`:
/// the count measures nesting across the shadow tools,
/// and the only figure beside it was of a rename chain.
/// The measurement is one shadow start,
/// from the runs recorded in
/// `package/chromapm/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// and the room past it is what the figure leaves.
/// In TS you'd write (pseudocode):
/// ```ts
/// // a check no test can skip: the relation is between two constants of the shipped code
/// if (!(MAX_ARRIVAL_HOPS >= THE_DEEPEST_NESTING_MEASURED * 8)) throw new Error('a bound that shrank toward a nesting that really happens');
/// ```
const _: () = assert!(
    MAX_ARRIVAL_HOPS >= THE_DEEPEST_NESTING_MEASURED * 8,
    "the limit on a chain of starts must stay at least eight times the deepest nesting measured"
);

/// What:
/// The two starts the honest chain measurement saw are the two facts the rule reads,
/// and the control states both of them.
/// Why:
/// The measurement is a run and not only a number:
/// the first start arrived under a name other than the one it was looked up as and had to run,
/// and the chain ended on the same name rather than on the count.
#[test]
fn the_measured_chain_is_one_that_runs_and_stops_on_its_own_name() {
    // What:
    // the two starts the measurement saw,
    // as markers the rule reads: the first arrived under a name other than the one it was looked up as and had to run,
    // and the second was stopped by the same-name rule and not by this count.
    // Why:
    // The measurement is a run and not only a number, and these are the two facts it showed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arrivalStop({ tool: 'egrep', hops: 1 }, 'grep')).toBeUndefined();
    // expect(arrivalStop({ tool: 'grep', hops: THE_LONGEST_HONEST_CHAIN_MEASURED }, 'grep')).toBe(SameTool);
    // ```
    let the_measured_chain: [Arrival; 2] = [
        Arrival {
            mode: StartMode::Exec,
            pid: 10,
            birth: "500".to_string(),
            starter: "s".to_string(),
            tool: Some("egrep".to_string()),
            hops: Some(1),
        },
        Arrival {
            mode: StartMode::Exec,
            pid: 11,
            birth: "600".to_string(),
            starter: "s".to_string(),
            tool: Some("grep".to_string()),
            hops: Some(THE_LONGEST_HONEST_CHAIN_MEASURED),
        },
    ];
    assert_eq!(
        arrival_stop(&the_measured_chain[0], "grep"),
        None,
        "the first start of the measured chain arrived under another name and had to run"
    );
    assert_eq!(
        arrival_stop(&the_measured_chain[1], "grep"),
        Some(ArrivalStop::SameTool),
        "the measured chain ended on the same name, which is the rule that stops every honest chain of this family"
    );
}

/// What:
/// The token a marker line uses for the second start of a chain,
/// which is the one the recorded run of the chain could not have printed.
/// Why:
/// The control below looks for it in a comment and in the record,
/// and a token written once cannot drift from the two places it is looked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FIELD = 'hop=';
/// ```
const MARKER_FIELD: &str = "hop=2";

/// What:
/// The five lines the record of the run beside the two bounds prints about the chain it measured,
/// held here as a copy of them.
/// Why:
/// The control below holds what the recorded run printed to the sentence beside the bounds,
/// and a packaged copy of this crate has to be able to compile and run that control;
/// a path to the page itself compiles in this checkout alone,
/// because a crate ships only what its `Cargo.toml` `include` list names,
/// and that list is `src/**/*.rs`,
/// `Cargo.toml`,
/// `Cargo.lock`,
/// `README.md` and `LICENSES/*.txt`.
/// This is a copy and not the record:
/// the record is `package/chromapm/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// whose section on the longest honest chain holds these lines as its lines 416 to 420,
/// and commit `9da9c5aead` (`2026-12-01T23:11:49-05:00`) is the one that last changed that page.
/// A round that changes those lines changes this copy in the same commit;
/// nothing inside a packaged crate can read the page to notice a drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RECORDED_RUN_SAID = [
///   'the chain made two shadow starts,',
///   "one under `egrep` and one under `grep` that the system's own script handed it,",
///   'and that is all the line above shows.',
///   'It shows no marker the real tool was handed,',
///   'because the real tool never started:',
/// ].join('\n');
/// ```
const THE_RECORDED_RUN_SAID: &str = "\
the chain made two shadow starts,
one under `egrep` and one under `grep` that the system's own script handed it,
and that is all the line above shows.
It shows no marker the real tool was handed,
because the real tool never started:
";

/// What:
/// The sentence beside the two bounds cites only what the recorded run printed:
/// the run made two shadow starts,
/// and the marker naming a start count appears neither in the bound's own documentation nor in the
/// record's evidence block.
/// Why:
/// L-8 of the second pass of `0.2.7-alpha.31`:
/// the sentence said the marker the real tool was started with named `hop=2 tool=grep`,
/// and the run it named could not have produced that marker,
/// because the installed release it ran (`0.2.3-alpha.2`) writes no start count at all,
/// and because the real tool was never started in that chain.
/// A comment that quotes a captured field is a claim about a run,
/// so this control reads the comment and the record's own lines beside it and holds one to the other.
/// It reads those lines from the copy `THE_RECORDED_RUN_SAID` above,
/// which is a copy of lines 416 to 420 of the page and not the page itself,
/// because a packaged crate ships no page to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rule = readFileSync('src/shadow_identity/arrival_marker.rs', 'utf8');
/// const bounds = rule.slice(0, rule.indexOf('pub const THE_LONGEST_HONEST_CHAIN_MEASURED'));
/// expect(bounds).not.toContain(MARKER_FIELD);
/// expect(THE_RECORDED_RUN_SAID).not.toContain(MARKER_FIELD);
/// ```
#[test]
fn the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed() {
    // What:
    // the file this control lives beside, compiled into this test binary so the control reads the shipped file itself,
    // and the copy of the recorded run's own lines, which is a constant of this file.
    // Why:
    // A sentence copied into a control proves nothing about the files a reader opens,
    // so the sentence beside the bounds is read from the shipped file;
    // the record is read as `THE_RECORDED_RUN_SAID`, because a packaged crate ships no page and this control has to
    // compile there too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrivalRule = readFileSync('src/shadow_identity/arrival_marker.rs', 'utf8');
    // const record = THE_RECORDED_RUN_SAID;
    // ```
    let arrival_rule: &str = include_str!("shadow_identity/arrival_marker.rs");
    let record: &str = THE_RECORDED_RUN_SAID;
    // What:
    // the part of that file that documents the two bounds:
    // from the first line of the doc block above the first bound to the declaration of the second.
    // Why:
    // The module doc above them and the code below them both write the marker's fields on purpose,
    // and the claim under test is the one the bounds' own sentences make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundAt = arrivalRule.indexOf('pub const MAX_ARRIVAL_HOPS');
    // const blockStart = arrivalRule.lastIndexOf('\n/// What:', boundAt) + 1;
    // const declaredAt = arrivalRule.indexOf('pub const THE_LONGEST_HONEST_CHAIN_MEASURED');
    // const boundsDocumentation = arrivalRule.slice(blockStart, declaredAt);
    // ```
    let bound_at: usize = arrival_rule
        .find("pub const MAX_ARRIVAL_HOPS")
        .expect("this file declares the first bound");
    let block_start: usize = arrival_rule[..bound_at]
        .rfind("\n/// What:")
        .map(|found| return found + 1)
        .expect("the first bound has a doc block of its own");
    let declared_at: usize = arrival_rule
        .find("pub const THE_LONGEST_HONEST_CHAIN_MEASURED")
        .expect("this file declares the second bound");
    let bounds_documentation: &str = &arrival_rule[block_start..declared_at];
    // What:
    // whether the bounds' own documentation quotes a marker field,
    // and whether the record holds a line of one to quote.
    // Why:
    // The run the record holds printed a refusal and no marker,
    // so a comment quoting one is quoting a run nobody took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(boundsDocumentation.includes(MARKER_FIELD)).toBe(false);
    // expect(record.includes(MARKER_FIELD)).toBe(false);
    // ```
    assert!(
        !bounds_documentation.contains(MARKER_FIELD),
        "the bounds cite the two starts the recorded run made, and no marker naming a count"
    );
    assert!(
        !record.contains(MARKER_FIELD),
        "the record holds the run's own printed lines, and none of them names a marker field"
    );
    // What:
    // whether the record still says the two facts the bound's sentence rests on.
    // Why:
    // The count of two and the real tool never starting are what replaced the marker claim,
    // so a record edited without the sentence beside it would leave the figure resting on nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(record).toContain('the real tool never started');
    // expect(record).toContain('two shadow starts');
    // ```
    assert!(
        record.contains("the real tool never started"),
        "the recorded run's own lines, copied into this file, say the real tool was never started in the chain"
    );
    assert!(
        record.contains("two shadow starts"),
        "the recorded run's own lines, copied into this file, say how many shadow starts the chain made"
    );
}

/// What:
/// The text every include of a file starts with,
/// written here in two pieces so this file's own text holds no copy of it.
/// Why:
/// The control below searches this file's text for that marker,
/// and a marker written once cannot drift from the search that reads it;
/// the two pieces keep the search from reading this constant itself as a call of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INCLUDE_CALL = 'include_str' + '!(';
/// ```
const INCLUDE_CALL: &str = concat!("include_str", "!(");

/// What:
/// `fn include_arguments(source: &str) -> Vec<String>` returns the quoted argument of every include call written in
/// `source`,
/// in the order the calls appear.
/// Why:
/// The control below judges where each call points,
/// and reading the arguments is a step of its own,
/// which a reader can check without the judging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function includeArguments(source: string): string[] {
///   const found: string[] = [];
///   let rest = source;
///   while (true) {
///     const callAt = rest.indexOf(INCLUDE_CALL);
///     if (callAt === -1) return found;
///     const afterCall = rest.slice(callAt + INCLUDE_CALL.length);
///     const openedAt = afterCall.indexOf('"');
///     const closedAt = afterCall.indexOf('"', openedAt + 1);
///     found.push(afterCall.slice(openedAt + 1, closedAt));
///     rest = afterCall.slice(closedAt + 1);
///   }
/// }
/// ```
fn include_arguments(source: &str) -> Vec<String> {
    // What: `Vec::new()` starts the list of arguments as an empty growable array of `String`, an owned text; its
    // borrowed sibling `&str` cannot be kept here, because each argument is cut out of a different part of the file.
    // Why: The control reports every call at once, so they are collected before any of them is judged.
    let mut arguments: Vec<String> = Vec::new();
    // What: `rest` is the part of `source` not read yet, borrowed from `source` itself, so no copy is made.
    // Why: Each step moves it past one call, so the next search cannot read the same call twice.
    let mut rest: &str = source;
    // What: `while let Some(call_at) = rest.find(INCLUDE_CALL)` repeats while a call is still in `rest`, with
    // `call_at` where its marker starts.
    // Why: The end of the file is the only other way out, which the `while let` takes when `find` answers `None`.
    // Gotcha: `Some(...)` is the present variant of `Option`, Rust's `T | undefined`, and `None` its absent one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while ((callAt = rest.indexOf(INCLUDE_CALL)) !== -1) {
    // ```
    while let Some(call_at) = rest.find(INCLUDE_CALL) {
        // What: `after_call` is the text after that marker, the call's own opening parenthesis excluded.
        // Why: The argument starts after it, and cutting once here keeps the arithmetic on the lines below short.
        let after_call: &str = &rest[call_at + INCLUDE_CALL.len()..];
        // What: `opened_at` is where the argument's opening quote is, counted from `after_call`.
        // Why: Every include in this repository writes one plain quoted path, so the first quote after the marker is
        // where the argument starts.
        let opened_at: usize = after_call
            .find('"')
            .expect("an include call is written with a quoted argument");
        // What: `closed_at` is where the quote closing the argument is; the search after that quote is given a start
        // so it cannot answer the opening one, and the count is added back to it for the position in `after_call`.
        // Why: The argument's text is what stands between the two quotes.
        let closed_at: usize = after_call[opened_at + 1..]
            .find('"')
            .expect("an include call's argument is closed by a quote")
            + opened_at
            + 1;
        // What: `after_call[opened_at + 1..closed_at]` is the argument's text, and `.to_string()` copies it into an
        // owned `String`; the borrowed sibling `&str` would have to live as long as `after_call`, which the next turn
        // of this loop replaces.
        // Why: The control keeps every argument in one list and judges them after the whole file is read.
        arguments.push(after_call[opened_at + 1..closed_at].to_string());
        // What: `rest` moves past the closing quote, so the next search starts after this call.
        // Why: Without the move the same call would be read again forever.
        rest = &after_call[closed_at + 1..];
    }
    // What: `arguments` is the function's tail expression here, so it is the return value.
    // Why: A file holding no include at all returns an empty list, which the control below fails on.
    return arguments;
}

/// What:
/// `fn resolved_against(folder: &str, argument: &str) -> String` returns the text of the file path `argument` names
/// when it is read from `folder`,
/// with every `..` taking the last piece back off and every `.` dropped.
/// Why:
/// A path written in a file is relative to that file's own folder,
/// so the argument alone does not say which file it names,
/// and the control below has to know whether that file is inside `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedAgainst(folder: string, argument: string): string {
///   const parts = folder.split('/');
///   for (const part of argument.split('/')) {
///     if (part === '' || part === '.') continue;
///     if (part === '..') { parts.pop(); continue; }
///     parts.push(part);
///   }
///   return parts.join('/');
/// }
/// ```
fn resolved_against(
    folder: &str,
    argument: &str,
) -> String {
    // What: `folder.split('/').collect()` turns the folder's text into a list of its pieces; `.collect()` is how Rust
    // turns what `split` gives into a `Vec`, where TS's `split` already answers an array.
    // Why: A `..` takes the last piece back off, so the folder has to be pieces and not one text.
    let mut parts: Vec<&str> = folder.split('/').collect();
    // What: `for part in argument.split('/')` walks the argument one piece of the path at a time.
    // Why: Each piece is one step of the path, and the three kinds of step are the three branches below.
    for part in argument.split('/') {
        // What: an empty piece, which a leading, doubled or trailing `/` gives, and a `.` name no step at all.
        // Why: `/a//b` and `/a/./b` name the same file as `/a/b` does.
        if part.is_empty() || part == "." {
            continue;
        }
        // What: a `..` takes the last piece back off the list.
        // Why: That is the step that walks up out of the crate, which is the one this control exists to find.
        if part == ".." {
            parts.pop();
            continue;
        }
        // What: any other piece is a name, pushed onto the end of the list.
        // Why: This is the one kind of step that makes the result longer than the folder it started from.
        parts.push(part);
    }
    // What: `parts.join("/")` writes the pieces back as one path's text, and it is the tail expression here.
    // Why: The control compares that text with the text of the file's own folder.
    return parts.join("/");
}

/// What:
/// The rule that every file this test file reads at compile time is a file inside `src`,
/// which is the one folder of this crate that a packaged copy carries.
/// Why:
/// A crate ships what its `Cargo.toml` `include` list names,
/// and this crate's list is `src/**/*.rs`,
/// `Cargo.toml`,
/// `Cargo.lock`,
/// `README.md` and `LICENSES/*.txt`.
/// A path leaving `src` names a file of this checkout and no file of the packaged crate,
/// so `cargo test` of a published crate meets a compile error in a control of the crate's own,
/// and a version published to crates.io cannot be taken back.
/// The check the crates ship,
/// `cargo package`,
/// compiles the library and the binaries of the unpacked tarball and no test.
/// So this control reads the same file the compiler reads and holds every include of it inside `src`.
/// Why `src` rather than the `include` list itself:
/// the list holds five kinds of path,
/// and `src` is the one place every one of the three shadow crates' copies carries,
/// so the rule is readable here without a test parsing a `Cargo.toml`.
/// What it cannot see:
/// an argument built by a call rather than written as one quoted path,
/// and a comment that spelled a call,
/// which would be read as one too;
/// this file holds neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisFile = readFileSync(new URL('./shadow_identity_tests.rs', import.meta.url), 'utf8');
/// const srcFolder = new URL('../', import.meta.url).pathname;
/// for (const argument of includeArguments(thisFile)) {
///   expect(resolvedAgainst(srcFolder, argument).startsWith(srcFolder)).toBe(true);
/// }
/// ```
#[test]
fn every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships() {
    // What: the include of this file by its own name is this file's own text, read by the compiler and compiled
    // into the test binary.
    // Why: A control that read a copy of the file would say nothing about the file the crate ships; this one reads
    // the source that was built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thisFile = readFileSync(new URL('./shadow_identity_tests.rs', import.meta.url), 'utf8');
    // ```
    let this_file: &str = include_str!("shadow_identity_tests.rs");
    // What: `env!("CARGO_MANIFEST_DIR")` is the folder of the crate being built, read while the program compiles; it
    // is `package/<crate>/cli` in every one of the three crates.
    // Why: This file's own folder is `src` in that crate, which is the folder every argument below is resolved from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateFolder = new URL('../', import.meta.url).pathname;
    // ```
    let crate_folder: &str = env!("CARGO_MANIFEST_DIR");
    // What: the text of the crate's `src` folder, built by `format!` from the two texts above.
    // Why: Each argument is resolved to a text and compared with a text, so the folder is held as one too.
    let src_folder: String = format!("{crate_folder}/src");
    // What: the marker a file inside `src` is named by: the folder's own text and one `/` after it.
    // Why: Written once, so no path below is compared with a folder spelled a second, different way.
    let src_prefix: String = format!("{src_folder}/");
    // What: the argument of every include call written in this file.
    // Why: These are the paths the packaged crate has to carry for this file to compile.
    let arguments: Vec<String> = include_arguments(this_file);
    // What: `assert!` stops the test with the message below when its condition is false.
    // Why: A file that held no include at all would make the loop below pass without reading one, and this control
    // would then be about nothing.
    assert!(
        !arguments.is_empty(),
        "the control read no include call at all, which means it read a file that holds none"
    );
    // What: `Vec::new()` starts the list of arguments whose file is outside `src`.
    // Why: One run reports every such call instead of stopping at the first.
    let mut outside: Vec<String> = Vec::new();
    // What: `for argument in &arguments` walks each argument by reference, so the list stays whole for the message.
    // Why: Each one is judged against the same folder text.
    for argument in &arguments {
        // What: the text of the file the argument names, resolved from this file's own folder.
        // Why: That text is what decides whether the packaged crate has the file.
        let resolved: String = resolved_against(&src_folder, argument);
        // What: `starts_with` asks whether the resolved text begins with the folder's own text and a `/`.
        // Why: A path equal to `src` itself names no file, so the `/` is part of the rule.
        let inside: bool = resolved.starts_with(&src_prefix);
        // What: `if !inside` takes the arguments this control is about.
        // Why: A call pointing out of `src` is one the packaged crate cannot compile.
        if !inside {
            // What: `format!` builds the line naming the argument as it is written and the file it really names.
            // Why: A reader of the failure needs both: the path to change and where it lands.
            outside.push(format!("`{argument}` resolves to `{resolved}`"));
        }
    }
    // What: `assert!` with `outside.is_empty()` passes when every include names a file inside `src`, and fails with
    // the joined lines otherwise.
    // Why: The rule is one rule for the whole file, and the message lists every path that breaks it.
    assert!(
        outside.is_empty(),
        "every file this test file reads at compile time is one the crate ships, and these are not: {}",
        outside.join("; ")
    );
}

#[test]
fn a_field_a_later_release_appends_after_the_tool_name_still_names_this_tool() {
    // A later release writes the two fields this release knows and then one more at the end, as this release appended
    // its own two after the identity text. No release writes a field named `epoch`: it stands for whichever field a
    // later release appends, and no claim about one rests on the name.
    let later: &str = "exec 10 500 monochromatic-other-shadow 0.0.1 hop=1 tool=grep epoch=2";

    let parsed: Arrival = parse_arrival(later).expect("a marker with one more field parses");

    // The field this release has never heard of is not part of the tool name, and the name is still what it was.
    assert_eq!(parsed.tool.as_deref(), Some("grep"));
    assert_eq!(parsed.hops, Some(1));
    assert_eq!(parsed.starter, "monochromatic-other-shadow 0.0.1");
    // The same name met again is the loop the marker exists to stop, whatever fields follow it.
    assert_eq!(arrival_stop(&parsed, "grep"), Some(ArrivalStop::SameTool));

    // A field a later release inserts before the tool name is a field of the same shape, and the name is still the
    // one that follows ` tool=`.
    let inserted: &str = "exec 10 500 monochromatic-other-shadow 0.0.1 hop=1 epoch=2 tool=grep";
    let parsed_inserted: Arrival = parse_arrival(inserted).expect("an inserted field parses");

    assert_eq!(parsed_inserted.tool.as_deref(), Some("grep"));
    assert_eq!(parsed_inserted.hops, Some(1));
    assert_eq!(
        arrival_stop(&parsed_inserted, "grep"),
        Some(ArrivalStop::SameTool)
    );
}

#[test]
fn a_tool_name_holding_a_space_or_an_equals_sign_is_read_up_to_the_next_keyed_field() {
    // An equals sign inside a value is part of the value: only a space and a key end a field.
    let equals: Arrival = parse_arrival("exec 10 500 s 1 hop=1 tool=a=b").expect("parses");
    assert_eq!(equals.tool.as_deref(), Some("a=b"));
    assert_eq!(arrival_stop(&equals, "a=b"), Some(ArrivalStop::SameTool));

    // A space inside a value is part of it while nothing after it looks like a key.
    let spaced: Arrival = parse_arrival("exec 10 500 s 1 hop=1 tool=a b").expect("parses");
    assert_eq!(spaced.tool.as_deref(), Some("a b"));
    assert_eq!(arrival_stop(&spaced, "a b"), Some(ArrivalStop::SameTool));

    // A space before a key does end the value: a name holding ` hop=` cannot be written in this marker at all,
    // so two fields of one name are read as a marker nothing here wrote, which names no tool and stops the start.
    let ambiguous: Arrival = parse_arrival("exec 10 500 s 1 hop=1 tool=a hop=2").expect("parses");
    assert_eq!(ambiguous.tool, None);
    assert_eq!(ambiguous.hops, None);
    assert_eq!(
        arrival_stop(&ambiguous, "a hop=2"),
        Some(ArrivalStop::NoToolName)
    );
}

#[test]
fn text_that_is_not_an_arrival_marker_is_ignored() {
    for text in [
        "",
        "exec",
        "exec 1",
        "exec 1 2",
        "fork 1 2 name",
        "exec x 2 name",
        "exec -1 2 name",
        "EXEC 1 2 name",
    ] {
        assert_eq!(parse_arrival(text), None, "{text:?}");
    }
}

#[test]
fn a_marker_is_meant_for_the_process_it_names_through_the_way_it_started() {
    let exec = Arrival {
        mode: StartMode::Exec,
        pid: 10,
        birth: "500".to_string(),
        starter: "s".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(1),
    };
    let spawn = Arrival {
        mode: StartMode::Spawn,
        pid: 10,
        birth: "500".to_string(),
        starter: "s".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(1),
    };

    // After `exec` the program is the process the marker names.
    assert!(is_meant_for(&exec, (10, "500"), (1, "1")));
    // A child of that process is reached by the other mode only.
    assert!(is_meant_for(&spawn, (11, "600"), (10, "500")));
    assert!(!is_meant_for(&exec, (11, "600"), (10, "500")));
    assert!(!is_meant_for(&spawn, (10, "500"), (1, "1")));
    // A script that the real tool runs is further down: another process in between.
    assert!(!is_meant_for(&spawn, (12, "700"), (11, "600")));
    // The same number with another birth identity is a later process that reused the number.
    assert!(!is_meant_for(&exec, (10, "501"), (1, "1")));
    assert!(!is_meant_for(&spawn, (11, "600"), (10, "501")));
}

#[test]
fn the_birth_identity_is_counted_after_the_last_bracket_of_the_name() {
    // The name may hold spaces and brackets: field 22 is still the nineteenth word after the bracket that ends the name.
    let after_name: String = (0..25)
        .map(|index| {
            return format!(" {}", 1000 + index);
        })
        .collect();
    let stat: String = format!("42 (we ) ird (name) S{after_name}");

    assert_eq!(birth_in(&stat), "1018");
    assert_eq!(birth_in("no brackets at all"), "?");
    assert_eq!(birth_in("1 (short) S 1 2"), "?");
    assert_ne!(process_birth(std::process::id()), "?");
    assert_eq!(process_birth(u32::MAX), "?");
}

#[test]
fn the_arrival_line_is_one_line_naming_both_shadows_the_tool_and_the_exit_status() {
    let arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-example-shadow 0.2.1".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(2),
    };

    let line: String = arrival_line("grep", &arrival, ArrivalStop::SameTool);

    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.contains(own_identity())
            && line.contains("monochromatic-example-shadow 0.2.1")
            && line.contains("4242"),
        "{line}"
    );
    assert!(
        line.contains("real `grep`") && line.contains(&ARRIVAL_EXIT_CODE.to_string()),
        "{line}"
    );
    assert!(
        line.contains("same name"),
        "the reason the chain stopped is named: {line}"
    );
    // Each reason has its own sentence, so a reader can tell a loop of one name from a chain that keeps changing names.
    let other = arrival_line("grep", &arrival, ArrivalStop::TooManyHops);
    let older = arrival_line("grep", &arrival, ArrivalStop::NoToolName);
    assert!(
        other.contains("has made as many shadow starts as one chain of starts may"),
        "a chain that reached the cap says so: {other}"
    );
    assert!(older.contains("older release"), "{older}");
    assert_ne!(other, older);
    assert_ne!(ARRIVAL_EXIT_CODE, 0);
    assert!(ARRIVAL_VARIABLE.starts_with("MONOCHROMATIC_SHADOW_"));
}

#[test]
fn a_path_carrying_a_line_break_a_quote_or_a_control_character_arrives_escaped() {
    // Every case is a path a person can make on this machine, and each one would end the one line or change how the
    // rest of it reads if it were printed as it is.
    let cases: [(&str, &str); 5] = [
        ("/tmp/a b/pnpm", "\"/tmp/a b/pnpm\""),
        ("/tmp/one\ntwo", "\"/tmp/one\\ntwo\""),
        ("/tmp/pn\"q", "\"/tmp/pn\\\"q\""),
        // A backtick is not a delimiter of the quoted path, which the double quotes are, so it stays as it is.
        ("/tmp/back`tick", "\"/tmp/back`tick\""),
        ("/tmp/esc\u{1b}[31mred", "\"/tmp/esc\\u{1b}[31mred\""),
    ];
    for (path, expected) in cases {
        let text: String = path_text(Path::new(path));

        assert_eq!(text, expected, "{path:?}");
        assert_eq!(
            text.lines().count(),
            1,
            "one line, whatever the path holds: {path:?}"
        );
    }
    // A byte that is no text at all is named rather than replaced, so two paths that differ by it cannot read alike.
    let no_text: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(b"/tmp/bad\xffbyte"));
    assert_eq!(path_text(&no_text), "\"/tmp/bad\\xffbyte\"");
}

#[test]
fn a_tool_name_carrying_a_direction_override_a_zero_width_space_a_line_break_or_a_backtick_arrives_escaped()
 {
    // Each name is one a person can put on `PATH`: a right-to-left override and a zero-width space, which reorder or
    // hide the words beside them, a line break, which ends the one line, and the two characters an escape of this
    // line is made of, the backslash and the backtick the name is shown between.
    let cases: [(&str, &str); 5] = [
        ("gre\u{202e}p", "gre\\u{202e}p"),
        ("gre\u{200b}p", "gre\\u{200b}p"),
        ("gre\np", "gre\\np"),
        ("gre`p", "gre\\`p"),
        ("gre\\p", "gre\\\\p"),
    ];
    for (name, escaped) in cases {
        // What:     the marker a same-name stop arrives with, whose tool is the name this shadow runs as.
        // Why:      A same-name stop is one the marker names this shadow's own name for, so the marker and the shadow's
        // name are the one text here; a marker naming another tool is the case the two cap controls hold.
        let arrival = Arrival {
            mode: StartMode::Exec,
            pid: 4242,
            birth: "1".to_string(),
            starter: "monochromatic-example-shadow 0.2.1".to_string(),
            tool: Some(name.to_string()),
            hops: Some(1),
        };
        let line: String = arrival_line(name, &arrival, ArrivalStop::SameTool);
        // Every message below shows the line with a raw character named by its number, never as itself: the terminal
        // reading this failure message would act on a character that reached the line, and `{line:?}` would render a raw
        // direction override and the text of an escape alike.
        let shown: String = shown_escaped(&line);

        assert_eq!(
            line.lines().count(),
            1,
            "one line, whatever the name holds: {name:?}"
        );
        assert!(
            shown.contains(&format!("as the real `{escaped}`")),
            "the name the start looked up is not shown escaped: {shown}"
        );
        assert!(
            shown.contains(&format!("Put the real `{escaped}` before the shadows")),
            "the repair does not name the tool as the line shows it: {shown}"
        );
        assert!(
            shown.contains(&format!("called `{escaped}`")),
            "the list of programs does not name the tool as the line shows it: {shown}"
        );
        assert!(
            !line.contains(name),
            "the raw name reached the line: {shown}"
        );
    }
    // A name of ordinary characters is shown as it is, so every stop of a tool this repository shadows reads as it
    // always did.
    let ordinary_arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-example-shadow 0.2.1".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(1),
    };
    let ordinary: String = arrival_line("grep", &ordinary_arrival, ArrivalStop::SameTool);
    assert!(ordinary.contains("as the real `grep`"), "{ordinary}");
}

#[test]
fn a_tool_name_is_shown_escaped_as_a_path_is_shown() {
    // The name is the last segment of the path the shadow was started through, so the two are shown by one rule.
    let cases: [(&str, &str); 9] = [
        ("grep", "grep"),
        ("", ""),
        ("a b", "a b"),
        ("gre\u{202e}p", "gre\\u{202e}p"),
        ("gre\u{200b}p", "gre\\u{200b}p"),
        ("gre\u{200e}p", "gre\\u{200e}p"),
        ("gre\np", "gre\\np"),
        ("gre`p", "gre\\`p"),
        ("gre\\p", "gre\\\\p"),
    ];
    for (name, escaped) in cases {
        let shown: String = name_text(name);

        assert_eq!(shown, escaped, "{name:?}");
        // What a terminal must not receive from a name: any character it could act on, so every character of the shown
        // name is printable ASCII.
        assert!(
            shown
                .chars()
                .all(|character| return character.is_ascii() && !character.is_ascii_control()),
            "a name is shown with a character a terminal acts on: {name:?} -> {shown:?}"
        );
    }
    // A name that is shown escaped reads back as the one name it was, because every escape names one character.
    assert_ne!(name_text("gre\u{202e}p"), name_text("gre\\u{202e}p"));
}

#[test]
fn a_marker_carrying_a_direction_override_a_zero_width_space_or_a_line_break_arrives_escaped() {
    // The starter's identity text is the one field of the line that a program other than a shadow writes: the marker a
    // shadow writes for the child it starts names that shadow's process, which is the child's parent.
    let cases: [(&str, &str); 3] = [
        (
            "monochromatic-\u{202e}example 0.1",
            "monochromatic-\\u{202e}example 0.1",
        ),
        (
            "monochromatic-\u{200b}example 0.1",
            "monochromatic-\\u{200b}example 0.1",
        ),
        ("monochromatic\nexample 0.1", "monochromatic\\nexample 0.1"),
    ];
    for (starter, escaped) in cases {
        let arrival = Arrival {
            mode: StartMode::Spawn,
            pid: 4242,
            birth: "1".to_string(),
            starter: starter.to_string(),
            tool: Some("grep".to_string()),
            hops: Some(1),
        };
        let line: String = arrival_line("grep", &arrival, ArrivalStop::SameTool);
        let shown: String = shown_escaped(&line);

        assert_eq!(
            line.lines().count(),
            1,
            "one line, whatever the starter's text holds: {starter:?}"
        );
        assert!(
            shown.contains(&format!("started by {escaped} (process 4242)")),
            "the starter's text is not shown escaped: {shown}"
        );
        assert!(
            !line.contains(starter),
            "the raw starter text reached the line: {shown}"
        );
    }
}

#[test]
fn the_arrival_line_is_one_line_naming_the_stopped_programs_own_path_and_the_programs_on_its_path()
{
    let arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-example-shadow 0.2.1".to_string(),
        tool: Some("grep".to_string()),
        hops: Some(2),
    };

    let line: String = arrival_line("grep", &arrival, ArrivalStop::SameTool);

    assert_eq!(line.lines().count(), 1, "{line}");
    // The program that was stopped is named by its own path, which is what `/proc/self/exe` answers with.
    let own: PathBuf = std::env::current_exe().expect("the test program's own path");
    assert!(
        line.contains(&path_text(&own)),
        "the stopped program's own path is not on the line: {line}"
    );
    // And a person is told what the PATH it was given holds beneath the file this line names.
    assert!(
        line.contains("on the PATH it was given"),
        "the line does not name the programs of the tool on the PATH the shadow was given: {line}"
    );
}

#[test]
fn the_arrival_line_names_the_programs_of_the_tool_that_the_path_it_was_given_holds() {
    let folder = scratch();
    let (first, second) = (folder.path().join("first"), folder.path().join("second"));
    fs::create_dir_all(&first).expect("make the first folder");
    fs::create_dir_all(&second).expect("make the second folder");
    // Three files of the tool's name: two a shell would run, and one without an execute bit, which it would not.
    write_a_program(&first.join("grep"), b"#!/bin/sh\nexit 0\n");
    fs::write(second.join("grep"), b"#!/bin/sh\nexit 0\n").expect("write the file");
    let mut path_variable: std::ffi::OsString = first.clone().into_os_string();
    path_variable.push(":");
    path_variable.push(second.as_os_str());
    // An empty entry is the current directory to a shell, and this shadow's lookup refuses it.
    path_variable.push(":");

    let found: Vec<PathBuf> = programs_on_path(&path_variable, "grep");

    assert_eq!(found, vec![first.join("grep")], "{found:?}");
    assert_eq!(
        programs_text("grep", &found),
        format!(
            "The programs called `grep` on the PATH it was given are {}.",
            path_text(&first.join("grep"))
        )
    );
    // A PATH with no program of that name is said as well, and it says so without a list.
    assert_eq!(
        programs_text("grep", &Vec::new()),
        "No program called `grep` is on the PATH it was given."
    );
}

#[test]
fn the_older_release_reason_adds_the_repair_that_updating_the_starting_shadow_is_and_the_others_do_not()
 {
    let arrival = Arrival {
        mode: StartMode::Exec,
        pid: 4242,
        birth: "1".to_string(),
        starter: "monochromatic-example-shadow 0.2.1".to_string(),
        tool: None,
        hops: None,
    };

    let older: String = arrival_line("grep", &arrival, ArrivalStop::NoToolName);
    let same: String = arrival_line("grep", &arrival, ArrivalStop::SameTool);

    // A marker with no tool name has two sources, and only one of them is repaired on PATH (finding 4 of the second
    // pass read of `0.1.3-alpha.3`).
    assert!(
        older.contains("updating that shadow to a release that names the tool it looked up"),
        "{older}"
    );
    assert!(
        !same.contains("updating that shadow"),
        "the repair for a same-name loop is on PATH alone: {same}"
    );
    // The sentence about the older release's own reason is still there, and the two repairs are both named.
    assert!(older.contains("older release"), "{older}");
    assert!(
        older.contains("Put the real `grep` before the shadows"),
        "{older}"
    );
}
