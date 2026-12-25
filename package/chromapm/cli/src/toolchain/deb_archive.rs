//! What:
//! Reading one named program out of a Debian package (`.deb`):
//! the outer `ar` archive (`the_ar_members_of_a_deb`),
//! the check on every member of its `data.tar` (`the_members_of_a_data_tar`),
//! the compressed stream of that tar (`the_data_tar_stream_of_a_deb`),
//! the read of the one named program (`the_program_inside_a_data_tar`),
//! and the write of that program into the version directory (`unpacking_the_program_of_a_deb`).
//! Why:
//! A Debian package is an `ar` archive whose `data.tar` is a tar of the files to install.
//! The project decided nothing is installed into the system,
//! no `dpkg` is run and no package script is run,
//! so this module reads the `ar` headers itself and reads the tar stream through the catalog's `tar` crate,
//! refusing every member that could leave the version directory or carry a setuid bit or device.
//! No ar crate is in `rust-catalog.toml`,
//! and xz and zstd have no approved decoder crate
//! (`install_support/the_archive_an_installer_unpacks.rs` says the same for archives),
//! so gzip uses `flate2` and xz and zstd use the system programs of those names.
//! The work is one file per responsibility,
//! named for what it holds,
//! and a caller imports from this file and never from a part.
//! Files are listed in dependency order:
//! `the_ar_members_of_a_deb`,
//! `the_members_of_a_data_tar`,
//! `the_data_tar_stream_of_a_deb`,
//! `the_program_inside_a_data_tar`,
//! `unpacking_the_program_of_a_deb`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deb_archive.ts
//! export function unpackDeb(deb: string, into: string, program: string, binName: string): void; // throws
//! ```

/// The `ar` container of a Debian package:
/// its member headers,
/// and the one `data.tar` member a package must hold.
mod the_ar_members_of_a_deb;
/// The decompressed bytes of a package's `data.tar`,
/// read either through `flate2` or from `xz`'s standard output.
mod the_data_tar_stream_of_a_deb;
/// The check on the path a `data.tar` member names and the target of a link member.
mod the_members_of_a_data_tar;
/// The read of the tar stream that validates every member and returns the one named program.
mod the_program_inside_a_data_tar;
/// The write of the one named program into the version directory,
/// marked executable.
mod unpacking_the_program_of_a_deb;

/// Re-exports the reader of the one program out of a Debian package.
pub(crate) use self::unpacking_the_program_of_a_deb::unpack_deb;
