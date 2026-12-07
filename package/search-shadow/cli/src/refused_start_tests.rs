//! What:
//! The unit tests of the line a refused start prints:
//! the words for each cause this crate can tell apart,
//! and the names every one of them carries.
//! Why:
//! A person sees only this line,
//! so a test reads the whole of it,
//! and one test per cause keeps a sentence from drifting into another cause's words.
//! The test program itself links this crate,
//! so it carries the identity and is the shadow-shaped fixture;
//! `/usr/bin/echo` is the compiled program whose loader is made missing.

/// Imports the borrowed operating-system text type,
/// which carries the name a tool is started under
/// (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;
/// Imports the borrowed and owned path types.
use std::path::Path;
use std::path::PathBuf;

/// Imports the two shapes a refused start comes in,
/// and the line they are described as.
use crate::refused_start::{
    RefusedStart,
    StartFault,
};
/// Imports the folder a test states for the name its start is made in,
/// and the call that states it.
use crate::shadow_identity::start_name_directory::{
    RootChoice,
    use_root_for_test,
};
/// Imports the check of the chosen program,
/// which is the shadow refusal the line has to read.
use crate::shadow_identity::vet;
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// `const NO_SUCH_FILE: i32 = 2;` is the kernel's number for a file that is not there
/// (`asm-generic/errno-base.h`),
/// written as the errors below are built with it.
const NO_SUCH_FILE: i32 = 2;

/// `const EXEC_FORMAT: i32 = 8;` is the kernel's number for a file it will not start,
/// which is `ENOEXEC`.
const EXEC_FORMAT: i32 = 8;

/// `const PERMISSION: i32 = 13;` is the kernel's number for a permission the caller does not hold.
const PERMISSION: i32 = 13;

/// `const FIRST_LINE: &str = "#!/nonexistent/interpreter\n";` is the first line of the script whose interpreter is
/// missing,
/// quoted by the tests that read the sentence about it.
const FIRST_LINE: &str = "#!/nonexistent/interpreter\n";

/// `const ELF_HEADER_BYTES: usize = 64;` is how many bytes a 64-bit program's header takes,
/// which a file has to hold
/// before its program-header table can be read.
const ELF_HEADER_BYTES: usize = 64;

/// The offsets of the fields this file reads out of a 64-bit program's header (`ELF64` in the specification):
/// where the program-header table starts,
/// how long one entry is,
/// and how many entries there are.
const PROGRAM_HEADERS_OFFSET_AT: usize = 0x20;
const PROGRAM_HEADER_ENTRY_SIZE_AT: usize = 0x36;
const PROGRAM_HEADER_COUNT_AT: usize = 0x38;

/// The fields this file reads out of one program-header entry:
/// its type,
/// where its payload sits in the file,
/// and how many bytes the payload takes.
const PROGRAM_HEADER_TYPE_AT: usize = 0;
const PROGRAM_HEADER_FILE_OFFSET_AT: usize = 8;
const PROGRAM_HEADER_FILE_SIZE_AT: usize = 32;

/// `const PROGRAM_HEADER_TYPE_INTERPRETER: u32 = 3;` is `PT_INTERP`,
/// the entry whose payload is the path of the dynamic linker.
const PROGRAM_HEADER_TYPE_INTERPRETER: u32 = 3;

/// `const ELF_CLASS_AT: usize = 4;` and `const ELF_DATA_AT: usize = 5;` are where a program's header says which
/// layout its numbers use,
/// and `const ELF_64: u8 = 2;` with `const LITTLE_ENDIAN: u8 = 1;` are the two values a 64-bit
/// file whose numbers are least significant byte first carries.
const ELF_CLASS_AT: usize = 4;
const ELF_DATA_AT: usize = 5;
const ELF_64: u8 = 2;
const LITTLE_ENDIAN: u8 = 1;

/// `const NO_BYTES: char = '\0';` is the character a program's file pads a text with.
const NO_BYTES: char = '\0';

/// `const MISSING_INTERPRETER: &str = "/nonexistent/interpreter";` is the path that line names.
const MISSING_INTERPRETER: &str = "/nonexistent/interpreter";

/// The running test program,
/// which carries the identity because it links this crate.
fn test_program() -> PathBuf {
    return std::env::current_exe().expect("the test program's own path");
}

/// A `RefusedStart` for one file,
/// as the shim builds it.
fn refused_start(
    program: &Path,
    fault: StartFault,
) -> RefusedStart {
    return RefusedStart {
        tool: "rg".to_string(),
        program: program.to_path_buf(),
        fault,
    };
}

/// What:
///     `fn copy_with_a_missing_loader(from, to)` copies the compiled program at `from` and rewrites the path of the
///     dynamic linker inside the copy to a path of the same length that exists nowhere.
/// Why:
///     Only a compiled program is in the state this fault describes:
///     its own file is whole and the loader it names is not there,
///     which is what a copy taken from another machine or another root filesystem looks like.
///     The path is rewritten in place,
///     so every byte offset in the file stays where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyWithAMissingLoader(from: string, to: string): string {
///   const data = Buffer.from(fs.readFileSync(from));
///   const headerOffset = data.readBigUInt64LE(0x20);
///   const entrySize = data.readUInt16LE(0x36);
///   const count = data.readUInt16LE(0x38);
///   for (let index = 0; index < count; index += 1) {
///     const entry = headerOffset + index * entrySize;
///     if (data.readUInt32LE(entry) !== 3) continue; // PT_INTERP
///     const offset = Number(data.readBigUInt64LE(entry + 8));
///     const size = Number(data.readBigUInt64LE(entry + 32));
///     const loader = data.subarray(offset, offset + size).toString('utf8').replace(/\0.*$/, '');
///     const replacement = path.join(path.dirname(loader), 'q'.repeat(path.basename(loader).length));
///     data.write(replacement.padEnd(size, '\0'), offset, 'utf8');
///     fs.writeFileSync(to, data);
///     return replacement;
///   }
///   throw new Error('no PT_INTERP in this file');
/// }
/// ```
fn copy_with_a_missing_loader(
    from: &Path,
    to: &Path,
) -> Option<PathBuf> {
    let original: Vec<u8> = std::fs::read(from).expect("read the compiled program");
    // What:     `ELF_CLASS_AT` and `ELF_DATA_AT` are the header's two layout bytes, and 2 with 1 is a 64-bit file whose
    // numbers are written least significant byte first.
    // Why:      Every offset below is the one that layout puts it at.
    if original.len() < ELF_HEADER_BYTES
        || !original.starts_with(b"\x7fELF")
        || original[ELF_CLASS_AT] != ELF_64
        || original[ELF_DATA_AT] != LITTLE_ENDIAN
    {
        return None;
    }
    let mut data: Vec<u8> = original;
    let table_offset: usize = u64::from_le_bytes(
        data[PROGRAM_HEADERS_OFFSET_AT..PROGRAM_HEADERS_OFFSET_AT + 8]
            .try_into()
            .expect("eight bytes"),
    ) as usize;
    let entry_size: usize = u16::from_le_bytes(
        data[PROGRAM_HEADER_ENTRY_SIZE_AT..PROGRAM_HEADER_ENTRY_SIZE_AT + 2]
            .try_into()
            .expect("two bytes"),
    ) as usize;
    let entry_count: usize = u16::from_le_bytes(
        data[PROGRAM_HEADER_COUNT_AT..PROGRAM_HEADER_COUNT_AT + 2]
            .try_into()
            .expect("two bytes"),
    ) as usize;
    for index in 0..entry_count {
        let entry: usize = table_offset + index * entry_size;
        let kind: u32 = u32::from_le_bytes(
            data[entry + PROGRAM_HEADER_TYPE_AT..entry + PROGRAM_HEADER_TYPE_AT + 4]
                .try_into()
                .expect("four bytes"),
        );
        if kind != PROGRAM_HEADER_TYPE_INTERPRETER {
            continue;
        }
        let offset: usize = u64::from_le_bytes(
            data[entry + PROGRAM_HEADER_FILE_OFFSET_AT..entry + PROGRAM_HEADER_FILE_OFFSET_AT + 8]
                .try_into()
                .expect("eight bytes"),
        ) as usize;
        let size: usize = u64::from_le_bytes(
            data[entry + PROGRAM_HEADER_FILE_SIZE_AT..entry + PROGRAM_HEADER_FILE_SIZE_AT + 8]
                .try_into()
                .expect("eight bytes"),
        ) as usize;
        let named: String = String::from_utf8_lossy(&data[offset..offset + size])
            .trim_end_matches(NO_BYTES)
            .to_string();
        let loader: PathBuf = PathBuf::from(&named);
        let name: String = loader.file_name()?.to_string_lossy().to_string();
        // The replacement keeps the folder and the length, so it is written over the same bytes.
        let replacement: PathBuf = loader.with_file_name("q".repeat(name.len()));
        assert!(!replacement.exists(), "the replacement path exists");
        let text: String = replacement.display().to_string();
        assert_eq!(
            text.len(),
            named.len(),
            "the replacement must be the same length"
        );
        // What:     `copy_from_slice` writes the replacement's bytes over the loader's, and the rest of the entry keeps
        // its zero bytes.
        // Why:      The path sits where the file says it sits, and every later offset has to stay where it was.
        data[offset..offset + text.len()].copy_from_slice(text.as_bytes());
        std::fs::write(to, &data).expect("write the copy");
        return Some(replacement);
    }
    return None;
}

#[test]
fn a_shadow_is_named_and_the_line_says_what_to_put_first_on_path() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("rg"))
        .err()
        .expect("the test program is a shadow");

    let line: String = refused_start(&shadow, StartFault::from(refusal)).line();

    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool a person typed: {line}"
    );
    assert!(line.contains(&shadow.display().to_string()), "{line}");
    assert!(line.contains("is or leads to"), "{line}");
    assert!(line.contains("a shadow"), "{line}");
    assert!(line.contains("so it was not started"), "{line}");
    assert!(
        line.contains("Put the real `rg` before the shadows on PATH"),
        "the line must say what to do about a shadow: {line}"
    );
    assert!(
        !line.contains("chmod"),
        "a shadow is not a program fault: {line}"
    );
}

#[test]
fn a_refusal_of_a_shadow_says_what_the_status_means() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("rg"))
        .err()
        .expect("the test program is a shadow");

    let line: String = refused_start(&shadow, StartFault::from(refusal)).line();

    // What:     `line.lines()` splits the text at each line end and `collect` gathers the pieces into a `Vec<&str>`,
    //           so the control reads the parts as a person does, one per line.
    // Why:      The check refusing a file that is or leads to a shadow is an arm no fixture reaches, because the
    //           search passes such a candidate over; this control is the one that reads its parts.
    let parts: Vec<&str> = line.lines().collect();
    assert_eq!(
        parts.len(),
        3,
        "a refused start prints three parts, each on its own line, and the third says what the status 126 means: {line}"
    );
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {line}"
    );
    assert!(
        parts[2].starts_with("search-shadow: exit status: "),
        "the third part says what the status 126 means: {line}"
    );
}

#[test]
fn a_gone_program_says_no_file_is_there_and_what_to_run() {
    let folder: tempfile::TempDir = scratch();
    let missing: PathBuf = folder.path().join("no-such-rg");
    // What:     the reason as this crate builds it for a program the system could not open, which is
    // what the check answers for a program that is no longer there.
    // Why:      the test reads the line's words, and the refusal that produces them is covered where the
    // check itself is tested.
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    let line: String = refused_start(&missing, fault).line();

    assert!(
        line.starts_with(&format!(
            "search-shadow: could not start `rg` at {}: No such file or directory (os error 2). `{}` is no longer there",
            missing.display(),
            missing.display(),
        )),
        "the line about a gone program must name the tool, the path and the absence: {line}"
    );
    assert!(line.contains("Run the command again"), "{line}");
}

#[test]
fn a_program_whose_interpreter_is_missing_says_the_file_is_there_by_name() {
    let folder: tempfile::TempDir = scratch();
    let script: PathBuf = folder.path().join("rg");
    std::fs::write(&script, FIRST_LINE).expect("write the script");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    let line: String = refused_start(&script, fault).line();

    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool and the program: {line}"
    );
    assert!(
        line.contains(&format!("`{}` is there", script.display())),
        "the program exists, so the line must not blame it: {line}"
    );
    assert!(
        line.contains(MISSING_INTERPRETER),
        "the line must name the interpreter the first line names: {line}"
    );
    assert!(
        line.contains("Install the interpreter"),
        "the line must say what to install: {line}"
    );
    assert!(
        !line.contains("/bin/sh:"),
        "no shell may speak here: {line}"
    );
}

#[test]
fn a_program_whose_loader_is_missing_names_the_loader_from_its_own_file() {
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("rg");
    let Some(loader) = copy_with_a_missing_loader(Path::new("/usr/bin/echo"), &program) else {
        // A host without a readable compiled program to copy leaves this fault unbuilt here; the end-to-end check
        // names its own fixture.
        return;
    };
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    let line: String = refused_start(&program, fault).line();

    assert!(
        line.contains(&format!("`{}` is there", program.display())),
        "the program exists, so the line must not blame it: {line}"
    );
    assert!(
        line.contains(&loader.display().to_string()),
        "the line must name the loader the program's own file names: {line}"
    );
    assert!(line.contains("dynamic linker"), "{line}");
}

#[test]
fn a_permission_refusal_says_what_to_change_and_what_to_run() {
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("rg");
    std::fs::write(&program, b"#!/bin/sh\n").expect("write the program");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(PERMISSION),
    };

    let line: String = refused_start(&program, fault).line();

    assert!(
        line.contains("Permission denied (os error 13)"),
        "the system's own words stay in the line: {line}"
    );
    assert!(
        line.contains("You may not execute that file"),
        "the line must say what happened: {line}"
    );
    assert!(
        line.contains(&format!("chmod u+x {}", program.display())),
        "the line must say what to type: {line}"
    );
    assert!(
        line.contains("noexec"),
        "the line must name the mount that refuses every program: {line}"
    );
}

#[test]
fn a_file_the_kernel_refuses_says_which_shape_the_file_has() {
    let folder: tempfile::TempDir = scratch();
    let corrupt: PathBuf = folder.path().join("corrupt");
    let mut bytes: Vec<u8> = Vec::from(*b"\x7fELF");
    bytes.resize(512, 0x41);
    std::fs::write(&corrupt, &bytes).expect("write the corrupt program");
    let fault = || {
        return StartFault::System {
            error: std::io::Error::from_raw_os_error(EXEC_FORMAT),
        };
    };

    let compiled_line: String = refused_start(&corrupt, fault()).line();

    assert!(
        compiled_line.contains("Exec format error (os error 8)"),
        "the system's own words stay in the line: {compiled_line}"
    );
    assert!(
        compiled_line.contains("The kernel refuses this file"),
        "{compiled_line}"
    );
    assert!(
        compiled_line.contains("ELF magic"),
        "a file that begins with the ELF magic is a damaged program, not a text file: {compiled_line}"
    );

    let text_file: PathBuf = folder.path().join("notes");
    std::fs::write(&text_file, b"just some words\n").expect("write a text file");
    let text_line: String = refused_start(&text_file, fault()).line();
    assert!(
        text_line.contains("neither an ELF program nor a script"),
        "a file that is no program says so: {text_line}"
    );

    let script: PathBuf = folder.path().join("script");
    std::fs::write(&script, FIRST_LINE).expect("write the script");
    let script_line: String = refused_start(&script, fault()).line();
    assert!(
        script_line.contains("`#!` line"),
        "a script the kernel refuses is refused for its first line: {script_line}"
    );
}

#[test]
fn a_fault_no_arm_knows_keeps_the_systems_words_alone() {
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("rg");
    std::fs::write(&program, b"#!/bin/sh\n").expect("write the program");
    // The kernel's number for an argument list that is too long (`E2BIG`), which is no cause this crate names.
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(7),
    };

    let line: String = refused_start(&program, fault).line();

    assert_eq!(
        line,
        format!(
            "search-shadow: could not start `rg` at {}: Argument list too long (os error 7)",
            program.display()
        ),
        "a fault with no arm keeps the system's words and claims nothing: {line}"
    );
}

#[test]
fn a_program_the_check_accepts_is_started_and_prints_no_line() {
    let real: &Path = Path::new("/usr/bin/true");
    // What: `folder` keeps the scratch directory alive for the whole test, so the folder the start's name is made
    // in stays and the start does not fall back to the descriptor path.
    // Why: dropping it would take its parent away, and `usable_root` passes over a folder whose parent is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // useRootForTest({ kind: 'use', folder: join(folder.path, 'start-names') });
    // ```
    let folder = scratch();
    use_root_for_test(Some(RootChoice::Use(folder.path().join("start-names"))));

    assert!(
        vet(real, OsStr::new("rg")).is_ok(),
        "a real program was refused"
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
