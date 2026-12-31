//! What:
//! Whether a file is a program this machine can start:
//! a compiled program whose own header names this system and this machine
//! (an ELF file on Linux,
//! a 64-bit Mach-O arm64 file on macOS),
//! or a script whose first line names an interpreter that is there and executable.
//! Why:
//! `chromapm use` must refuse a file that is no program for this machine with one line and no change,
//! before it copies anything:
//! a text file,
//! an object file,
//! or a compiled program for another processor or another system
//! would otherwise switch the tool's program link to a file the kernel refuses to start.
//! The answer is a sentence a person reads,
//! not an error code,
//! so every refusal names what the file's own bytes said.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-program-this-machine-can-start.ts
//! export function a_program_this_machine_can_start(path: string): string | undefined
//! ```

/// Imports `fs` for the file's metadata and its first bytes.
use std::fs;
/// Imports `File` and `Read`,
/// so only the start of a large program is read.
use std::io::Read;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the owned path type an interpreter's spelling becomes.
use std::path::PathBuf;

/// Imports the check that an interpreter is an executable regular file.
use super::super::layout::is_executable;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The four bytes every compiled program for Linux and other ELF systems begins with.
const ELF_MAGIC: [u8; 4] = *b"\x7fELF";
/// The two bytes a script's first line begins with.
const SHEBANG_MAGIC: [u8; 2] = *b"#!";
/// The four bytes a 64-bit little-endian Mach-O program begins with.
const MACHO_64_LE: [u8; 4] = [0xcf, 0xfa, 0xed, 0xfe];
/// The four bytes a 64-bit big-endian Mach-O program begins with.
const MACHO_64_BE: [u8; 4] = [0xfe, 0xed, 0xfa, 0xcf];
/// How many bytes of the file are read:
/// the ELF header through its machine field and one script's first line.
const FIRST_BYTES_READ: usize = 512;
/// How many bytes an ELF header must hold to name its class,
/// byte order and machine.
const ELF_IDENTITY_SIZE: usize = 20;
/// Where the ELF header's machine field starts.
const ELF_MACHINE_OFFSET: usize = 18;

/// What:
/// The ELF machine number of a processor this build runs on,
/// on the two platforms this repository builds for.
/// Why:
/// A compiled program for another processor starts nowhere on this machine,
/// and the machine field of its header is the only place that says which processor it needs.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const MACHINE_THIS_SYSTEM_RUNS: u16 = 62;

/// The ELF machine number of arm64 Linux.
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const MACHINE_THIS_SYSTEM_RUNS: u16 = 183;

/// What:
/// The reason `path` is no program this machine can start,
/// or `Ok(())` when it is one.
/// Why:
/// The caller turns `Err` into the command's one refusal line,
/// after checking it before any copy or link write,
/// so a refusal leaves the store as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function a_program_this_machine_can_start(path: string): string | undefined
/// ```
pub(super) fn a_program_this_machine_can_start(path: &Path) -> Result<(), String> {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot read it: {error}")),
    };
    if !metadata.is_file() {
        return Err(String::from("it is not a regular file"));
    }
    let mut file = match fs::File::open(path) {
        Ok(opened) => opened,
        Err(error) => return Err(format!("cannot open it: {error}")),
    };
    let mut header: [u8; FIRST_BYTES_READ] = [0; FIRST_BYTES_READ];
    let filled: usize = match file.read(&mut header) {
        Ok(read) => read,
        Err(error) => return Err(format!("cannot read its first bytes: {error}")),
    };
    let bytes: &[u8] = &header[..filled];
    if bytes.starts_with(&ELF_MAGIC) {
        return check_an_elf_program(bytes);
    }
    if bytes.starts_with(&SHEBANG_MAGIC) {
        return check_a_script(bytes);
    }
    if bytes.starts_with(&MACHO_64_LE) || bytes.starts_with(&MACHO_64_BE) {
        return check_a_macho_program(bytes);
    }
    return Err(String::from(
        "its first bytes are neither a compiled program for this machine nor a script whose first line names an \
         interpreter",
    ));
}

/// What:
/// Checks an ELF file's class,
/// byte order and processor against this machine.
/// Why:
/// The magic bytes alone would accept a program built for another processor,
/// which the kernel refuses to start on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAnElfProgram(bytes: Uint8Array): string | undefined
/// ```
fn check_an_elf_program(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < ELF_IDENTITY_SIZE {
        return Err(String::from("it is a truncated ELF file"));
    }
    if bytes[4] != 2 {
        return Err(String::from(
            "it is a 32-bit ELF program, and this machine starts 64-bit ELF programs",
        ));
    }
    let little_endian: bool = match bytes[5] {
        1 => true,
        2 => false,
        _ => {
            return Err(String::from(
                "its ELF header names no byte order this machine reads",
            ));
        }
    };
    let machine: u16 = if little_endian {
        u16::from_le_bytes([bytes[ELF_MACHINE_OFFSET], bytes[ELF_MACHINE_OFFSET + 1]])
    } else {
        u16::from_be_bytes([bytes[ELF_MACHINE_OFFSET], bytes[ELF_MACHINE_OFFSET + 1]])
    };
    return check_the_elf_machine(machine);
}

/// What:
/// Refuses an ELF machine number this system cannot start,
/// on the Linux targets this repository builds.
/// Why:
/// A macOS build starts no ELF program at all,
/// and a Linux build starts ELF programs of its own processor only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheElfMachine(machine: number): string | undefined
/// ```
fn check_the_elf_machine(machine: u16) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            if machine != MACHINE_THIS_SYSTEM_RUNS {
                return Err(format!(
                    "it is a compiled program for another processor (ELF machine {machine}; this machine starts \
                     {MACHINE_THIS_SYSTEM_RUNS})"
                ));
            }
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let _ = machine;
        }
        return Ok(());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = machine;
        return Err(String::from(
            "it is an ELF program, and this system starts no ELF program",
        ));
    }
}

/// What:
/// Checks a Mach-O file as a 64-bit arm64 program on macOS,
/// and refuses it on every other system.
/// Why:
/// A Mach-O file is a macOS program,
/// and Apple targets of this repository are arm64 only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAMachoProgram(bytes: Uint8Array): string | undefined
/// ```
fn check_a_macho_program(bytes: &[u8]) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        // What: the Mach-O CPU type of a 64-bit arm64 program and the bytes its header needs.
        // Why:  the check runs only on macOS, so both constants live beside it.
        const MACHO_ARM64: u32 = 0x0100_000c;
        const MACHO_IDENTITY_SIZE: usize = 8;
        if bytes.len() < MACHO_IDENTITY_SIZE {
            return Err(String::from("it is a truncated Mach-O file"));
        }
        let cpu: u32 = if bytes.starts_with(&MACHO_64_LE) {
            u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])
        } else {
            u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])
        };
        if cpu != MACHO_ARM64 {
            return Err(format!(
                "it is a compiled program for another processor (Mach-O cpu type {cpu:#x}; this machine starts \
                 arm64)"
            ));
        }
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = bytes;
        return Err(String::from(
            "it is a Mach-O program, which is a program for macOS systems and not this one",
        ));
    }
}

/// Whether `byte` ends a script's first line.
/// Why:
/// The check of a script's first line finds that line with `position`,
/// and a named function keeps the search from a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isALineEnd(byte: number): boolean { return byte === 0x0a }
/// ```
fn is_a_line_end(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
/// Checks that a script's first line names an interpreter that is there and executable.
/// Why:
/// A script whose interpreter is missing fails at its start exactly as a program of another system does,
/// so the check reads the interpreter's path and asks the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAScript(bytes: Uint8Array): string | undefined
/// ```
fn check_a_script(bytes: &[u8]) -> Result<(), String> {
    let first_line: &[u8] = match bytes.iter().position(is_a_line_end) {
        Some(at) => &bytes[..at],
        None => bytes,
    };
    let text: &str = match std::str::from_utf8(first_line) {
        Ok(read) => read,
        Err(_) => return Err(String::from("its first line is not text")),
    };
    let after_shebang: &str = match text.strip_prefix("#!") {
        Some(rest) => rest.trim_start_matches([' ', '\t']),
        None => return Err(String::from("its first line does not begin with `#!`")),
    };
    let interpreter_text: &str = match after_shebang.split_whitespace().next() {
        Some(word) => word,
        None => {
            return Err(String::from(
                "its first line names no interpreter after `#!`",
            ));
        }
    };
    let interpreter: PathBuf = PathBuf::from(interpreter_text);
    if !is_executable(&interpreter) {
        return Err(format!(
            "its first line names the interpreter {}, which is not there or cannot be started",
            shown_in_a_sentence(&interpreter)
        ));
    }
    return Ok(());
}
