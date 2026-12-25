//! What:
//! The write of the one program a Debian package carries into the version directory:
//! reading the package's `data.tar`,
//! parsing it,
//! and writing the program under its installed name with the execute bit.
//! Why:
//! Only the named program is written,
//! every other member is validated and discarded,
//! no `dpkg` and no package script runs,
//! and a refusal writes nothing because the program is written only after the whole archive was read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function unpackDeb(deb: string, into: string, program: string, binName: string): void
//! ```

/// Imports `fs` from `std`,
/// the module that writes the extracted program.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `make_executable` from `super::super::install_support`,
/// the one place a file gets its execute bit.
use super::super::install_support::make_executable;
/// Imports `ArMember` and `the_data_member` from `super::the_ar_members_of_a_deb`,
/// the one `data.tar` member to read and its extent in the package file.
use super::the_ar_members_of_a_deb::{
    ArMember,
    the_data_member,
};
/// Imports `parse_data_tar` from `super::the_program_inside_a_data_tar`,
/// the read that returns the named program's bytes.
use super::the_program_inside_a_data_tar::parse_data_tar;
/// Imports `DataStream` and `open_data_stream` from `super::the_data_tar_stream_of_a_deb`,
/// the readable stream of the `data.tar` member.
use super::the_data_tar_stream_of_a_deb::{
    DataStream,
    open_data_stream,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Reads the one program `program` out of the Debian package at `deb`,
/// writes it into `into` under `bin_name` and marks it executable.
/// Why:
/// Only the named program is written;
/// every other member is validated and discarded,
/// no `dpkg` and no package script runs,
/// and a refusal writes nothing because the program is written only after the whole archive was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function unpackDeb(deb: string, into: string, program: string, binName: string): void
/// ```
pub(crate) fn unpack_deb(
    deb: &Path,
    into: &Path,
    program: &str,
    bin_name: &str,
) -> Result<(), ToolchainError> {
    let member: ArMember = the_data_member(deb)?;
    let mut stream: DataStream = open_data_stream(deb, &member, into)?;
    let parsed = parse_data_tar(&mut stream, program);
    let finished = stream.finish();
    let bytes: Vec<u8> = parsed?;
    finished?;
    let target: PathBuf = into.join(bin_name);
    if let Err(error) = fs::write(&target, &bytes) {
        return Err(ToolchainError::failure(format!(
            "cannot write {}: {error}",
            shown_in_a_sentence(&target)
        )));
    }
    make_executable(&target)?;
    return Ok(());
}
