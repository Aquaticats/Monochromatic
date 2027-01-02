//! What:
//! The unit tests of the parts a refused start prints:
//! the words for each cause this crate can tell apart,
//! and the names every one of them carries.
//! Why:
//! A person sees only these parts,
//! so a test reads the whole of them,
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

/// Imports the status every refused start ends with,
/// which the last part's own words are checked against.
use crate::constants::EXEC_FAILED_EXIT_CODE;
/// Imports the two shapes a refused start comes in,
/// the parts they are described as,
/// and the sentence the last part carries.
use crate::refused_start::{
    RefusedStart,
    StartFault,
    exit_status_part,
};
/// Imports the fixture that makes both of the check's opens fail,
/// and the guard that gives the folder its search bit back.
/// Why:
/// A folder that denies the search is the only state in which the open by path only is denied as well,
/// so the part about a file this account may not open is read from a real refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AFileNothingMayOpen, aFileNothingMayOpen } from './shadow_identity_tests';
/// ```
use crate::shadow_identity::a_file_nothing_may_open::{
    AFileNothingMayOpen,
    a_file_nothing_may_open,
};
/// Imports the folder a test states for the name its start is made in,
/// and the call that states it.
use crate::shadow_identity::start_name_directory::{
    RootChoice,
    use_root_for_test,
};
/// Imports the check of the chosen program,
/// which is the shadow refusal the parts have to read,
/// and the two shapes that refusal comes in.
use crate::shadow_identity::{
    VetRefusal,
    vet,
};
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
///     `fn the_status_part_holds_its_own_words(part, tool)` checks that one printed part is the sentence about the
///     status,
///     by what that part itself holds:
///     the label `search-shadow: exit status:`,
///     the status number,
///     and the tool's name.
/// Why:
///     A control that only compares a part with `exit_status_part` says the print and the builder agree,
///     and says nothing about the words:
///     a builder that answered an empty string would keep such a control green,
///     and a person would read a blank line where the status is explained.
///     The label is typed here rather than read from the builder for that reason;
///     the number comes from the constant the builder fills in,
///     because the crate's own status is declared once and pinned against a literal status elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatusPartHoldsItsOwnWords(part: string, tool: string): void {
///   assert(part.startsWith('search-shadow: exit status: '));
///   assert(part.includes(`exits with ${EXEC_FAILED_EXIT_CODE}`));
///   assert(part.includes(`\`${tool}\``));
/// }
/// ```
fn the_status_part_holds_its_own_words(
    part: &str,
    tool: &str,
) {
    assert!(
        part.starts_with("search-shadow: exit status: "),
        "the status part must carry the label a person reads it by: {part}"
    );
    assert!(
        part.contains(&format!("exits with {EXEC_FAILED_EXIT_CODE}")),
        "the status part must name the status number {EXEC_FAILED_EXIT_CODE}: {part}"
    );
    assert!(
        part.contains(&format!("`{tool}`")),
        "the status part must name the tool whose status it is not: {part}"
    );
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
fn a_shadow_is_named_and_the_first_part_says_what_to_put_first_on_path() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("rg"))
        .err()
        .expect("the test program is a shadow");

    // What:     `parts` is the whole of what this start prints, `Vec<String>` being a growable list of owned texts
    //           (siblings: `&[String]`, which a caller cannot extend, and `[String; 3]`, which cannot hold two parts).
    // Why:      The cause, the repair and the status each stand in their own part, so each is read on its own.
    let parts: Vec<String> = refused_start(&shadow, StartFault::from(refusal)).parts();
    // What:     `printed` puts the parts back into one text with a line end between them, for the assertions that a
    //           word must appear in no part at all.
    // Why:      A word about a program fault must not stand anywhere in a shadow's refusal.
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a shadow's refusal prints three parts, each on its own line: {printed}"
    );
    assert!(
        parts[0].starts_with("search-shadow: could not start `rg` at "),
        "the first part must name the tool a person typed: {printed}"
    );
    assert!(
        parts[0].contains(&shadow.display().to_string()),
        "{printed}"
    );
    assert!(parts[0].contains("is or leads to"), "{printed}");
    assert!(parts[0].contains("a shadow"), "{printed}");
    assert!(parts[0].contains("so it was not started"), "{printed}");
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {printed}"
    );
    assert!(
        parts[1].contains("Put the real `rg` before the shadows on PATH"),
        "the second part must say what to do about a shadow: {printed}"
    );
    assert!(
        !printed.contains("chmod"),
        "a shadow is not a program fault: {printed}"
    );
    // What:     `the_status_part_holds_its_own_words(&parts[2], "rg")` reads the third part's own words, which this
    //           control used to leave unread.
    // Why:      A shadow's refusal ends with the sentence about the status like every other refusal.
    the_status_part_holds_its_own_words(&parts[2], "rg");
}

#[test]
fn a_refusal_of_a_shadow_says_what_the_status_means() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("rg"))
        .err()
        .expect("the test program is a shadow");

    // What:     `parts` is the whole of what this refusal prints, one text per line.
    // Why:      The parts are read from where they are built, so no sentence is typed twice.
    let parts: Vec<String> = refused_start(&shadow, StartFault::from(refusal)).parts();
    assert_eq!(
        parts.len(),
        3,
        "a refused start prints three parts, each on its own line, and the third says what the status 126 means: {}",
        parts.join("\n")
    );
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {}",
        parts[1]
    );
    // What:     `the_status_part_holds_its_own_words(&parts[2], "rg")` reads the printed part's own words: the label,
    //           the number and the tool's name.
    // Why:      The equality below says the print and the builder agree; this says what the part a person reads holds.
    the_status_part_holds_its_own_words(&parts[2], "rg");
    assert_eq!(
        parts[2],
        exit_status_part("rg"),
        "the third part says what the status 126 means, in the words the crate builds: {}",
        parts[2]
    );
}

#[test]
fn a_gone_program_says_no_file_is_there_and_what_to_run() {
    let folder: tempfile::TempDir = scratch();
    let missing: PathBuf = folder.path().join("no-such-rg");
    // What:     the reason as this crate builds it for a program the system could not open, which is
    // what the check answers for a program that is no longer there.
    // Why:      the test reads the parts' words, and the refusal that produces them is covered where the
    // check itself is tested.
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    // What:     `parts` is the whole of what this start prints, and `printed` joins it with line ends for the
    //           messages below.
    // Why:      The absence belongs in the first part and the request to run the command again in the second.
    let parts: Vec<String> = refused_start(&missing, fault).parts();
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a gone program's refusal prints three parts, each on its own line: {printed}"
    );
    assert_eq!(
        parts[0],
        format!(
            "search-shadow: could not start `rg` at {}: No such file or directory (os error 2)",
            missing.display(),
        ),
        "the first part about a gone program must name the tool, the path and the system's own words: {printed}"
    );
    assert!(
        parts[1].contains(&format!("`{}` is no longer there", missing.display())),
        "the second part must say what the absence is: {printed}"
    );
    assert!(
        parts[1].contains("Run the command again"),
        "the second part must say what to run: {printed}"
    );
}

#[test]
fn a_program_whose_interpreter_is_missing_says_the_file_is_there_by_name() {
    let folder: tempfile::TempDir = scratch();
    let script: PathBuf = folder.path().join("rg");
    std::fs::write(&script, FIRST_LINE).expect("write the script");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    // What:     `parts` is the whole of what this start prints, and `printed` joins it with line ends.
    // Why:      A missing interpreter is the program's own file being there, so the second part says so by name.
    let parts: Vec<String> = refused_start(&script, fault).parts();
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a missing interpreter's refusal prints three parts, each on its own line: {printed}"
    );
    assert!(
        parts[0].starts_with("search-shadow: could not start `rg` at "),
        "the first part must name the tool and the program: {printed}"
    );
    assert!(
        parts[1].contains(&format!("`{}` is there", script.display())),
        "the program exists, so the second part must not blame it: {printed}"
    );
    assert!(
        parts[1].contains(MISSING_INTERPRETER),
        "the second part must name the interpreter the first line names: {printed}"
    );
    assert!(
        parts[1].contains("Install the interpreter"),
        "the second part must say what to install: {printed}"
    );
    assert!(
        !printed.contains("/bin/sh:"),
        "no shell may speak here: {printed}"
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

    // What:     `parts` is the whole of what this start prints, and `printed` joins it with line ends.
    // Why:      A compiled program whose loader is gone is still a file that is there, and the second part names the
    //           loader its own file points at.
    let parts: Vec<String> = refused_start(&program, fault).parts();
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a missing loader's refusal prints three parts, each on its own line: {printed}"
    );
    assert!(
        parts[1].contains(&format!("`{}` is there", program.display())),
        "the program exists, so the second part must not blame it: {printed}"
    );
    assert!(
        parts[1].contains(&loader.display().to_string()),
        "the second part must name the loader the program's own file names: {printed}"
    );
    assert!(parts[1].contains("dynamic linker"), "{printed}");
}

#[test]
fn a_permission_refusal_says_what_to_change_and_what_to_run() {
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("rg");
    std::fs::write(&program, b"#!/bin/sh\n").expect("write the program");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(PERMISSION),
    };

    // What:     `parts` is the whole of what this start prints, and `printed` joins it with line ends.
    // Why:      The system's own words stay in the first part and every repair stands in the second.
    let parts: Vec<String> = refused_start(&program, fault).parts();
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a permission refusal prints three parts, each on its own line: {printed}"
    );
    assert!(
        parts[0].contains("Permission denied (os error 13)"),
        "the system's own words stay in the first part: {printed}"
    );
    assert!(
        parts[1].contains("You may not execute that file"),
        "the second part must say what happened: {printed}"
    );
    assert!(
        parts[1].contains(&format!("chmod u+x {}", program.display())),
        "the second part must say what to type: {printed}"
    );
    assert!(
        parts[1].contains("noexec"),
        "the second part must name the mount that refuses every program: {printed}"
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

    // What:     `compiled_parts` is the whole of what the corrupt program's refusal prints, and `compiled` joins it
    //           with line ends.
    // Why:      The system's own words and the shape its bytes show stand in two different parts.
    let compiled_parts: Vec<String> = refused_start(&corrupt, fault()).parts();
    let compiled: String = compiled_parts.join("\n");

    assert_eq!(
        compiled_parts.len(),
        3,
        "a file the kernel refuses prints three parts, each on its own line: {compiled}"
    );
    assert!(
        compiled_parts[0].contains("Exec format error (os error 8)"),
        "the system's own words stay in the first part: {compiled}"
    );
    assert!(
        compiled_parts[1].contains("The kernel refuses this file"),
        "{compiled}"
    );
    assert!(
        compiled_parts[1].contains("ELF magic"),
        "a file that begins with the ELF magic is a damaged program, not a text file: {compiled}"
    );

    let text_file: PathBuf = folder.path().join("notes");
    std::fs::write(&text_file, b"just some words\n").expect("write a text file");
    let text_parts: Vec<String> = refused_start(&text_file, fault()).parts();
    assert!(
        text_parts[1].contains("neither an ELF program nor a script"),
        "a file that is no program says so: {}",
        text_parts[1]
    );

    let script: PathBuf = folder.path().join("script");
    std::fs::write(&script, FIRST_LINE).expect("write the script");
    let script_parts: Vec<String> = refused_start(&script, fault()).parts();
    assert!(
        script_parts[1].contains("`#!` line"),
        "a script the kernel refuses is refused for its first line: {}",
        script_parts[1]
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

    // What:     `parts` is the whole of what this start prints.
    // Why:      A fault no sentence knows keeps the system's own words in the first part, prints no repair part, and
    //           still ends with the part that says what the status means.
    let parts: Vec<String> = refused_start(&program, fault).parts();

    assert_eq!(
        parts.len(),
        2,
        "a fault with no sentence prints the cause and the status, and no repair: {}",
        parts.join("\n")
    );
    assert_eq!(
        parts[0],
        format!(
            "search-shadow: could not start `rg` at {}: Argument list too long (os error 7)",
            program.display()
        ),
        "a fault with no arm keeps the system's words and claims nothing: {}",
        parts[0]
    );
    // What:     `the_status_part_holds_its_own_words(&parts[1], "rg")` reads the printed part's own words, which here
    //           stands second because no repair sentence is known.
    // Why:      A two-part refusal still ends with the part that says what the status means.
    the_status_part_holds_its_own_words(&parts[1], "rg");
    assert_eq!(
        parts[1],
        exit_status_part("rg"),
        "the last part says what the status 126 means, in the words the crate builds: {}",
        parts[1]
    );
}

#[test]
fn a_program_path_that_holds_a_line_break_keeps_it_on_one_line() {
    let folder: tempfile::TempDir = scratch();
    // What:     `program` is a path holding a line break, which no name this crate picks can rule out.
    // Why:      Printed as it is, that break would end the part's line and the rest of the path would read as a line
    //           of the refused start that nobody wrote.
    let program: PathBuf = folder.path().join("rg\nand a second line");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    // What:     `parts` is the whole of what this start prints, one text per line.
    // Why:      Each part must hold no line break at all, while the break of the path stays shown as two characters.
    let parts: Vec<String> = refused_start(&program, fault).parts();

    assert_eq!(
        parts.len(),
        3,
        "a path's line break must not add a part: {}",
        parts.join("\n")
    );
    assert!(
        !parts[0].contains('\n'),
        "the first part must hold no line break of its own: {}",
        parts[0]
    );
    assert!(
        parts[0].contains("rg\\nand a second line"),
        "the path's line break must stay shown as two characters: {}",
        parts[0]
    );
    assert!(
        !parts[1].contains('\n'),
        "the repair part names the same path, so it holds no line break either: {}",
        parts[1]
    );
}

#[test]
fn a_program_path_that_holds_a_carriage_return_keeps_it_on_one_line() {
    let folder: tempfile::TempDir = scratch();
    // What:     `program` is a path holding a carriage return, which a terminal repaints the line with.
    // Why:      That escape is the one arm of `shown_on_one_line` a path holding a line break never reaches, so
    //           removing the arm left every other control green.
    let program: PathBuf = folder.path().join("rg\rand a second line");
    let fault: StartFault = StartFault::System {
        error: std::io::Error::from_raw_os_error(NO_SUCH_FILE),
    };

    // What:     `parts` is the whole of what this start prints, one text per line.
    // Why:      Each part must hold no carriage return at all, while its path's own stays shown as two characters.
    let parts: Vec<String> = refused_start(&program, fault).parts();

    assert_eq!(
        parts.len(),
        3,
        "a path's carriage return must not add a part: {}",
        parts.join("\n")
    );
    assert!(
        !parts[0].contains('\r'),
        "the first part must hold no carriage return of its own: {}",
        parts[0]
    );
    assert!(
        parts[0].contains("rg\\rand a second line"),
        "the path's carriage return must stay shown as two characters: {}",
        parts[0]
    );
    assert!(
        !parts[1].contains('\r'),
        "the repair part names the same path, so it holds no carriage return either: {}",
        parts[1]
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

/// What:
/// `a_file_this_account_may_not_open_names_the_program_once_in_the_first_part` reads the parts a start prints for a file
/// both of the check's opens were denied on.
/// Why:
/// The first part is the one line a person reads about the refusal,
/// and it prints the program the lookup chose in front of the check's own words:
/// a path inside those words would say the same file twice (issue 6764).
/// The fixture is the only state that reaches the arm,
/// so the control reads the words the check itself builds rather than a text written here.
#[test]
fn a_file_this_account_may_not_open_names_the_program_once_in_the_first_part() {
    let folder: tempfile::TempDir = scratch();
    let made: Option<AFileNothingMayOpen> = a_file_nothing_may_open(folder.path());
    let fixture: AFileNothingMayOpen = match made {
        Some(present) => present,
        None => {
            eprintln!(
                "a file this account may not open: not run, this account reads a file through a folder that denies the search"
            );
            return;
        }
    };
    let program: &Path = &fixture.program;

    // What: `vet(program, OsStr::new("rg"))` is the check the start makes, and `.err().expect(..)` takes the refusal it
    // answers out of the `Result` and ends the control if the check accepted the program.
    // Why: the part under test is built from that refusal, so nothing about its words is written out here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal: VetRefusal = expectError(vet(program, 'rg'));
    // ```
    let refusal: VetRefusal = vet(program, OsStr::new("rg"))
        .err()
        .expect("both of the check's opens are refused");
    // What: `StartFault::from(refusal)` turns the check's refusal into the reason this module describes, and
    // `refused_start(program, fault)` is the value the start paths print.
    // Why: the parts are built from that value, which is the state a person meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = refusedStart(program, StartFault.from(refusal)).parts();
    // ```
    let fault: StartFault = StartFault::from(refusal);
    let parts: Vec<String> = refused_start(program, fault).parts();
    let printed: String = parts.join("\n");

    assert_eq!(
        parts.len(),
        3,
        "a denied file prints the cause, the repair and the status, each on its own line: {printed}"
    );
    // What: `.matches(spelled.as_str()).count()` counts the program's own path in the first part, which has to be one.
    // Why: the part is `could not start <tool> at <program>: <cause>`, so a second path here would be the cause naming
    // the file the prefix already named (issue 6764).
    let spelled: String = program.display().to_string();
    assert_eq!(
        parts[0].matches(spelled.as_str()).count(),
        1,
        "the first part names the program once: {printed}"
    );
    // What: `.matches("Permission denied").count()` counts the system's words in the first part, and the two opens
    // answer them once each.
    // Why: both answers are what a person repairs, so a part that kept one would lose half the evidence.
    assert_eq!(
        parts[0].matches("Permission denied").count(),
        2,
        "the first part keeps the answer of the open as a file and the answer of the open by path only: {printed}"
    );
    assert!(
        parts[0].starts_with("search-shadow: could not start `rg` at "),
        "the first part names the tool and the program the lookup chose: {printed}"
    );
}
