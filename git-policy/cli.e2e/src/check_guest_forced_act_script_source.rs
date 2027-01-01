//! Source readers holding the forced-act arm scripts to the pushed binary facts.
//!
//! What:
//!  Reads the libtest helper's declared paths and each arm script's source,
//!  and refuses an arm that compiles in the guest,
//!  drops the SKIPPED refusal
//!  or misses a marker grep.
//! Why:
//!  The two arm scripts must start the pushed binary with libtest's own filter,
//!  unpack the helper's archive into the helper's folder,
//!  and keep the refusals that make a returning arm fail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! scriptOf({ scripts, opens, closes });
//! declaredPathOf({ helper, name });
//! ```

/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence;
///     `plain` builds a plain `Error`.
/// Why:
///     The script source guards refuse a script that compiles in the guest,
///     drops its `SKIPPED` refusal or misses a marker grep with a plain-error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the forced act\'s scripts no longer unpack the helper\'s archive into the helper\'s folder');
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;

/// The compile word neither arm may run.
const THE_COMPILE_WORD: &str = "cargo nextest run";
/// The nextest filter option libtest's own filter replaces.
const THE_NEXTEST_FILTERSET: &str = "--filterset";
/// The binary path constant name the helper declares.
const THE_BINARY_DECLARES: &str = "LIBTEST_BINARY_IN_THE_GUEST";
/// The guest folder constant name the helper declares.
const THE_FOLDER_DECLARES: &str = "LIBTEST_FOLDER_IN_THE_GUEST";
/// The archive path constant name the helper declares.
const THE_ARCHIVE_DECLARES: &str = "LIBTEST_ARCHIVE_IN_THE_GUEST";
/// The shared folder every pushed archive lands in.
const THE_GUEST_SHARED_FOLDER: &str = "/mnt/shared/";
/// The libtest words a directly started binary takes.
const THE_LIBTEST_WORDS: &str = "--include-ignored --nocapture";
/// The SKIPPED refusal both scripts keep.
const THE_SKIPPED_REFUSAL: &str = "grep --quiet '^SKIPPED'";
/// The marker grep both scripts keep.
const THE_MARKER_GREP: &str = "grep --quiet --fixed-strings";
/// The unpack word both scripts keep.
const THE_UNPACK_WORD: &str = "tar --extract --gzip --file";

/// What:
///  One declared path pair read from the helper source.
/// Why:
///  The script assertions compare the two paths and the archive's prefix in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HelperPaths = { folder: string; binary: string; archive: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HelperPaths {
    /// The guest folder the archive unpacks into.
    pub folder: String,
    /// The guest path of the pushed binary.
    pub binary: String,
    /// The guest path of the pushed archive.
    pub archive: String,
}

/// Read one helper constant's path from its declaration line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredPathOf({ helper, name }): string
/// ```
pub fn declared_path_of(
    helper: &str,
    name: &str,
) -> String {
    let needle: String = format!("pub const {name}");
    let Some(opens_at) = helper.find(needle.as_str()) else {
        return String::new();
    };
    let line: &str = helper[opens_at..].split('\n').next().unwrap_or("");
    let Some(assigned_at) = line.find('=') else {
        return String::new();
    };
    let Some(first_quote) = line[assigned_at..].find('"') else {
        return String::new();
    };
    let first_at: usize = assigned_at + first_quote;
    let Some(last_at) = line.rfind('"') else {
        return String::new();
    };
    if last_at <= first_at {
        return String::new();
    }
    return line[first_at + 1..last_at].to_owned();
}

/// Read the three libtest guest paths from the helper source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = { folder: declaredPathOf(...), binary: ..., archive: ... };
/// ```
pub fn helper_paths_of(helper: &str) -> HelperPaths {
    return HelperPaths {
        folder: declared_path_of(helper, THE_FOLDER_DECLARES),
        binary: declared_path_of(helper, THE_BINARY_DECLARES),
        archive: declared_path_of(helper, THE_ARCHIVE_DECLARES),
    };
}

/// Refuse helper paths that leave the guest's own folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(THE_GUEST_FOLDER.startsWith('/root/')).toBe(true);
/// ```
pub fn check_helper_paths(helper: &str) -> Result<(), CheckGuestForcedActError> {
    let paths: HelperPaths = helper_paths_of(helper);
    if !paths.folder.starts_with("/root/")
        || !paths.binary.starts_with("/root/")
        || !paths
            .binary
            .starts_with(format!("{}/", paths.folder).as_str())
        || !paths.archive.starts_with(THE_GUEST_SHARED_FOLDER)
    {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the libtest helper declares a guest path outside its folder or shared folder",
        )));
    }
    return Ok(());
}

/// Read one script function's own text from the scripts module source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptOf({ scripts, opens, closes }): string
/// ```
pub fn script_of(
    scripts: &str,
    opens: &str,
    closes: &str,
) -> Result<String, CheckGuestForcedActError> {
    let Some(opens_at) = scripts.find(opens) else {
        return Err(CheckGuestForcedActError::plain(format!(
            "the forced act's scripts no longer declare {opens}, so this guard reads no arm"
        )));
    };
    if closes.is_empty() {
        return Ok(scripts[opens_at..].to_owned());
    }
    let Some(relative_close) = scripts[opens_at..].find(closes) else {
        return Err(CheckGuestForcedActError::plain(format!(
            "the forced act's scripts no longer declare {closes}, so this guard cannot tell the arms apart"
        )));
    };
    if relative_close == 0 {
        return Err(CheckGuestForcedActError::plain(format!(
            "the forced act's scripts no longer declare {closes}, so this guard cannot tell the arms apart"
        )));
    }
    return Ok(scripts[opens_at..opens_at + relative_close].to_owned());
}

/// Refuse one arm source that lacks the required launch or refusal lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).not.toContain('cargo nextest run');
/// expect(script).toContain(`\${${THE_BINARY_DECLARES}} ${filter} ${THE_LIBTEST_WORDS}`);
/// ```
pub fn check_arm_script_source(
    scripts: &str,
    opens: &str,
    closes: &str,
    filter: &str,
    log_constant: &str,
) -> Result<(), CheckGuestForcedActError> {
    let script: String = script_of(scripts, opens, closes)?;
    if script.contains(THE_COMPILE_WORD) || script.contains(THE_NEXTEST_FILTERSET) {
        return Err(CheckGuestForcedActError::plain(format!(
            "{filter} source runs the compile word or nextest filterset"
        )));
    }
    let binary_call: String = format!("{{{THE_BINARY_DECLARES}}} {filter} {THE_LIBTEST_WORDS}");
    if !script.contains(binary_call.as_str()) {
        return Err(CheckGuestForcedActError::plain(format!(
            "{filter} source does not start the helper's binary with libtest's filter"
        )));
    }
    if !scripts.contains(THE_UNPACK_WORD)
        || !scripts.contains(format!("{{{THE_ARCHIVE_DECLARES}}}").as_str())
        || !scripts.contains(format!("{{{THE_FOLDER_DECLARES}}}").as_str())
    {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the forced act's scripts no longer unpack the helper's archive into the helper's folder",
        )));
    }
    let log_reference: String = format!("{{{log_constant}}}");
    if !script.contains(THE_SKIPPED_REFUSAL)
        || !scripts.contains(THE_MARKER_GREP)
        || !script.contains(log_reference.as_str())
    {
        return Err(CheckGuestForcedActError::plain(format!(
            "{filter} source lacks the SKIPPED refusal, the marker grep or its log name"
        )));
    }
    return Ok(());
}
