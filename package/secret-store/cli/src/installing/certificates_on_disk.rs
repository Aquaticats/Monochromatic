//! What:
//! The files with certificates that programs read.
//! Why:
//! Some programs add one certificate to their list,
//! and others can only be told a whole list.
//! The second file is for them and has to follow the list of the computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function renewCertificates(person: number): Promise<void>
//! ```

/// What:
/// Files.
/// Why:
/// The certificate of the authority is copied for everyone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The types for paths.
/// Why:
/// There are two files for each person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The encoding in which certificates are written as text.
/// Why:
/// The list of the computer comes as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: btoa.
/// ```
use base64::{
    Engine,
    prelude::BASE64_STANDARD,
};

/// What:
/// A certificate as bytes.
/// Why:
/// Each of them becomes a block of text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Uint8Array.
/// ```
use rustls::pki_types::CertificateDer;

/// What:
/// Replacing a file at once.
/// Why:
/// A program could read it at any moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeInOneStep } from '../keeping_secrets_in_files/writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    write_in_one_step,
};

/// What:
/// Where the files are.
/// Why:
/// The shell tells programs about the same places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { certificateOf /* ... */ } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::{
    CERTIFICATES,
    MADE_THE_FOLDER,
    all_certificates_of,
    certificate_of,
    state_files,
    state_of,
};

/// What:
/// Who may use these files.
/// Why:
/// Everyone may read them,
/// because there is no secret in a certificate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVERYONE_MAY_READ = { mode: 0o644 };
/// ```
const EVERYONE_MAY_READ: Access = Access {
    mode: 0o644,
    group: None,
};

/// What:
/// How long a line of such a text is.
/// Why:
/// Some programs refuse longer lines,
/// and this is the length that the standard sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE = 64;
/// ```
const LINE: usize = 64;

/// What:
/// Writes both files of a person,
/// if they are not up to date.
/// Why:
/// It runs at the installation and before each start of the service.
/// Most of the time there is nothing to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function renewCertificates(person: number): Promise<number>
/// ```
pub fn renew_certificates(person: u32) -> Result<i32, String> {
    let source: PathBuf = state_of(person).join(state_files::AUTHORITY_CERTIFICATE);
    let ours: String = match fs::read_to_string(&source) {
        Ok(ours) => ours,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", source.display())),
    };
    let found: rustls_native_certs::CertificateResult = rustls_native_certs::load_native_certs();
    if found.certs.is_empty() {
        return Err(String::from(
            "this computer has no list of certificate authorities",
        ));
    }
    let mut all: String = String::new();
    for certificate in &found.certs {
        all.push_str(&as_text(certificate));
    }
    all.push_str(&ours);
    write_if_different(&certificate_of(person), &ours)?;
    write_if_different(&all_certificates_of(person), &all)?;
    return Ok(0);
}

/// What:
/// A certificate as a block of text.
/// Why:
/// It is the form that every program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asText(certificate: Uint8Array): string
/// ```
fn as_text(certificate: &CertificateDer<'_>) -> String {
    let encoded: String = BASE64_STANDARD.encode(certificate);
    let mut text: String = String::from("-----BEGIN CERTIFICATE-----\n");
    let mut rest: &str = &encoded;
    while !rest.is_empty() {
        let (line, behind) = rest.split_at(rest.len().min(LINE));
        text.push_str(line);
        text.push('\n');
        rest = behind;
    }
    text.push_str("-----END CERTIFICATE-----\n");
    return text;
}

/// What:
/// Writes a file unless it has this text already.
/// Why:
/// Writing waits for the disk,
/// and the service would start later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIfDifferent(path: string, text: string): void
/// ```
fn write_if_different(
    path: &Path,
    text: &str,
) -> Result<(), String> {
    if let Ok(present) = fs::read_to_string(path)
        && present == text
    {
        return Ok(());
    }
    let folder: &Path = Path::new(CERTIFICATES);
    if !folder.exists() {
        let made: std::io::Result<()> =
            fs::create_dir_all(folder).and_then(|()| return fs::write(MADE_THE_FOLDER, ""));
        if let Err(problem) = made {
            return Err(format!("{} cannot be made: {problem}", folder.display()));
        }
    }
    let temporary: PathBuf = path.with_extension("new");
    let _left_over = fs::remove_file(&temporary);
    return match write_in_one_step(path, &temporary, text.as_bytes(), EVERYONE_MAY_READ) {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be written: {problem}", path.display())),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // certificates_on_disk.unit.test.ts
/// ```
#[cfg(test)]
#[path = "certificates_on_disk_tests.rs"]
mod tests;
