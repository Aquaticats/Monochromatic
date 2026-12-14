//! What:
//! What stands at each of the three names one pair an earlier release of this program wrote,
//! judged before anything is removed:
//! nothing at all,
//! this tool's own writing,
//! or somebody else's file.
//! Why:
//! Only a name that holds exactly what that earlier release's own writer made of it may be removed,
//! and a file a person edited,
//! a link into their dotfiles folder and a folder standing at the name are all somebody else's.
//! The texts compared against are the ones that release wrote,
//! not this build's:
//! its comments named `mpm-shadow service-install` and its command line read `prune --toolchain`,
//! so a comparison with today's comments would read every earlier file as a person's and keep it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-an-earlier-release-wrote-at-a-name.ts
//! export function whatAnEarlierReleaseWroteAtThePathUnit(file: string): AName
//! export function whatAnEarlierReleaseWroteAtTheServiceUnit(file: string): AName
//! export function whatAnEarlierReleaseWroteAtTheEnableLink(file: string): AName
//! ```

/// Imports `fs` from `std`,
/// the file-system module whose calls read a name and its text.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// the closed set of the system's own reasons a call failed,
/// beside the `std::io::Error` that carries one of them and the system's words.
use std::io::ErrorKind;
/// Imports the two path types:
/// `Path` is the borrowed shape every call here takes,
/// and `PathBuf` is the owned one a name and a store are kept in.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::super::error`,
/// the failure a name this run cannot read refuses with.
use super::super::super::error::ToolchainError;
/// Imports the reader that turns a path a unit setting wrote back into the path it names.
use super::super::super::the_unit_grammar_a_path_goes_into::the_path_a_single_value_spells;
/// Imports the line a successful pass appends,
/// and the two writers whose text a name is judged against:
/// the texts the earlier release of this program made,
/// which are the ones that stand on a person's disk at those names.
use super::super::super::the_units_that_start_the_pass::{
    THE_LINE_A_SUCCESSFUL_PASS_APPENDS,
    path_unit_text_an_earlier_release_wrote,
    service_unit_text_an_earlier_release_wrote,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What stands at one of the three names one pair an earlier release wrote.
/// Why:
/// The retirement answers three things per name,
/// and all three are told before anything is removed,
/// so that the enable link and the pair can be judged together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AName =
///   | { kind: 'nothing-there' }
///   | { kind: 'ours'; watched?: string }
///   | { kind: 'somebody-elses'; why: string }
/// ```
pub(super) enum AName {
    /// Nothing stands at this name,
    /// which is the state of an account that ran no earlier release.
    NothingThere,
    /// The name holds exactly what that release's own writer makes of it,
    /// which is the text it wrote at every install that made this pair.
    Ours {
        /// The store the earlier path unit watched,
        /// when this name is that path unit.
        /// `Some(store)` is the sibling of `None` here:
        /// of the three names only the path unit records a store,
        /// in its `PathExists=` line.
        watched: Option<PathBuf>,
    },
    /// The name holds something else,
    /// which stays where it is,
    /// with the reason the install's report gives for leaving it.
    SomebodyElses {
        /// Why this install left the name where it is,
        /// as the report's line says.
        why: String,
    },
}

/// What:
/// What a name holds as far as reading its text goes:
/// nothing,
/// something that is not this tool's writing,
/// or the text of a plain file this tool could have written.
/// Why:
/// The three judgements below open with the same three answers,
/// so the walk to them stands once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTextOfAName = { kind: 'nothing-there' } | { kind: 'somebody-elses'; why: string } | { kind: 'text'; text: string }
/// ```
pub(super) enum TheTextOfAName {
    /// Nothing stands at the name.
    NothingThere,
    /// Something that is not a file this tool wrote stands there,
    /// with the reason the report gives.
    SomebodyElses {
        /// Why this name is not this tool's writing,
        /// as the report's line says.
        why: String,
    },
    /// A plain file's text stands there,
    /// for the caller's comparison with this build's own writer.
    Text {
        /// The file's whole text,
        /// which the caller compares with the text its own writer makes.
        text: String,
    },
}

/// What:
/// `fn what_is_at(file: &Path) -> Result<Option<fs::Metadata>, ToolchainError>` asks the file system what stands at
/// `file` without following a link there.
/// Why:
/// A link and a folder are told apart from the file an earlier release wrote before anything is read;
/// a name that is not there is no failure;
/// and a system that cannot answer is a state this install has to refuse rather than read as "nothing there".
/// `fs::Metadata` is the type the answer's own file type comes from,
/// and `Option` is the sibling of a bare `Metadata`:
/// `None` is the answer for a name that is not there,
/// which is not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsAt(file: string): Stats | undefined
/// ```
fn what_is_at(file: &Path) -> Result<Option<fs::Metadata>, ToolchainError> {
    // What: `fs::symlink_metadata(...)` asks for the entry itself rather than what a link points at.
    // Why: `fs::metadata` would answer for a link's target and hide the link,
    // which is exactly the case a person's file is in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = lstatSync(file)
    // ```
    let answer = fs::symlink_metadata(file);
    return match answer {
        // What: the entry is there,
        // so the caller reads its type.
        // Why: this is the only state in which anything can be judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stats
        // ```
        Ok(metadata) => Ok(Some(metadata)),
        // What: the name is not there,
        // which is the account that ran no earlier release.
        // Why: nothing stands at that name,
        // so there is nothing to remove and nothing to say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined
        // ```
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        // What: the system would not say what stands there,
        // so the whole install refuses and ends 1.
        // Why: a name this run cannot read is no evidence that it holds this tool's file,
        // and removing it would be the removal a person's file never gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('cannot read what stands at ' + file + ': ' + error)
        // ```
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot read what stands at {}, so this install cannot tell an earlier release's file from a person's: \
             {error}",
            shown_in_a_sentence(file)
        ))),
    };
}

/// What:
/// `fn the_one_setting_in<'a>(setting: &str, text: &'a str) -> Option<&'a str>` answers the value of the one line of
/// `text` that starts with `setting`,
/// or nothing when no line or more than one line starts with it.
/// Why:
/// A unit file carries a setting once,
/// so a second line with the same name is one an earlier release never wrote,
/// and a text with two of them is no file this tool may remove.
/// `&'a str` borrows the value out of the text the caller still owns,
/// and its owning sibling `String` would copy a text that is read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOneSettingIn(setting: string, text: string): string | undefined
/// ```
fn the_one_setting_in<'a>(
    setting: &str,
    text: &'a str,
) -> Option<&'a str> {
    // What: the value this call has found so far,
    // which stays `None` until one line carries the setting.
    // Why: a second line with the same setting has to answer "no single value" rather than the first or the last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: string | undefined
    // ```
    let mut found: Option<&str> = None;
    for line in text.lines() {
        // What: the line's value without the setting's own name,
        // when the line carries that name.
        // Why: a line that does not start with the setting is no line of it and is skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = line.startsWith(setting) ? line.slice(setting.length) : undefined
        // ```
        let Some(value) = line.strip_prefix(setting) else {
            continue;
        };
        if found.is_some() {
            return None;
        }
        found = Some(value);
    }
    // What: the one value,
    // or nothing when no line carried the setting.
    // Why: the caller compares a text built from this value,
    // so a text with none cannot be that text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found
    // ```
    return found;
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_path_unit(file: &Path) -> Result<AName, ToolchainError>` judges the name
/// an earlier release wrote its path unit at,
/// and answers the store that unit watched when the file is exactly that release's writing.
/// Why:
/// The `PathExists=` line is the whole of what the earlier pair recorded about the store it served,
/// so a file whose bytes are the text this build's writer makes of that line's own value is that release's,
/// and anything else standing at the name is somebody else's and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtThePathUnit(file: string): AName
/// ```
pub(super) fn what_an_earlier_release_wrote_at_the_path_unit(
    file: &Path
) -> Result<AName, ToolchainError> {
    // What: the file's text,
    // when a plain file of this tool's kind stands at the name.
    // Why: the ways a name can hold something that is not this tool's writing are answered once,
    // in the call below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = theTextOfAFileThisToolWrote(file)
    // ```
    let text: String = match the_text_of_a_file_this_tool_wrote(file)? {
        TheTextOfAName::NothingThere => return Ok(AName::NothingThere),
        TheTextOfAName::SomebodyElses {
            why,
        } => {
            return Ok(AName::SomebodyElses {
                why,
            });
        }
        TheTextOfAName::Text {
            text,
        } => text,
    };
    // What: the one `PathExists=` value the file spells,
    // or the reason its lines are not an earlier release's.
    // Why: the path unit's whole subject is that one setting,
    // so a file with none or with two is no path unit this tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = theOneSettingIn('PathExists=', text)
    // ```
    let Some(written_marker) = the_one_setting_in("PathExists=", &text) else {
        return Ok(AName::SomebodyElses {
            why: String::from("it does not carry exactly one `PathExists=` line"),
        });
    };
    // What: whether the file's bytes are the text that release made of that value.
    // Why: a line a person added,
    // removed or changed makes the two differ,
    // and that difference is the whole test of whose file this is;
    // the text compared against is that release's own,
    // whose comment named `mpm-shadow service-install` and `mpm-shadow prune --toolchain`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pathUnitTextAnEarlierReleaseWrote(marker) !== text) return { kind: 'somebody-elses', why: 'its lines are not the ones an earlier release wrote at that name' }
    // ```
    if path_unit_text_an_earlier_release_wrote(written_marker) != text {
        return Ok(AName::SomebodyElses {
            why: String::from("its lines are not the ones an earlier release wrote at that name"),
        });
    }
    // What: the marker's path as the setting spells it,
    // read back through the writer's own escaping.
    // Why: the store is that path's folder,
    // and a path holding a percent sign is spelled with two of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = thePathASingleValueSpells(writtenMarker)
    // ```
    let marker: PathBuf = PathBuf::from(the_path_a_single_value_spells(written_marker));
    // What: the folder the marker sits in,
    // which is the store the earlier path unit watched.
    // Why: the install's line says which store lost the pair,
    // and the marker's folder is that store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const store = dirname(marker)
    // ```
    let Some(store) = marker.parent() else {
        return Ok(AName::SomebodyElses {
            why: String::from("its `PathExists=` names no folder"),
        });
    };
    // What: this tool's own path unit,
    // beside the store it watched.
    // Why: `Some(store)` is the value the report needs,
    // and no other name of the three has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'ours', watched: store }
    // ```
    return Ok(AName::Ours {
        watched: Some(store.to_path_buf()),
    });
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_service_unit(file: &Path, a_line_a_successful_pass_appends_may_stand:
/// bool) -> Result<AName, ToolchainError>` judges the
/// name an earlier release wrote its one-shot service at.
/// Why:
/// The service's `ExecStart=` line and its optional `WorkingDirectory=` line are the two values the earlier pair's
/// store and command were written into,
/// so a file whose bytes are the text that release made of them is that release's.
/// That release wrote its store-suffixed service both with and without the line a successful pass appends,
/// and its earlier unsuffixed service only without it,
/// which the caller states:
/// a judgement that read either shape as somebody else's kept every file of the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtTheServiceUnit(file: string, aLineMayStand: boolean): AName
/// ```
pub(super) fn what_an_earlier_release_wrote_at_the_service_unit(
    file: &Path,
    a_line_a_successful_pass_appends_may_stand: bool,
) -> Result<AName, ToolchainError> {
    // What: the file's text,
    // when a plain file of this tool's kind stands at the name.
    // Why: the same two answers the path unit's judgement gives come first here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = theTextOfAFileThisToolWrote(file)
    // ```
    let text: String = match the_text_of_a_file_this_tool_wrote(file)? {
        TheTextOfAName::NothingThere => return Ok(AName::NothingThere),
        TheTextOfAName::SomebodyElses {
            why,
        } => {
            return Ok(AName::SomebodyElses {
                why,
            });
        }
        TheTextOfAName::Text {
            text,
        } => text,
    };
    // What: the one `ExecStart=` value the file spells,
    // or the reason its lines are not an earlier release's.
    // Why: a service with no command line starts nothing,
    // so a file with none or with two is no service this tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = theOneSettingIn('ExecStart=', text)
    // ```
    let Some(written_command_line) = the_one_setting_in("ExecStart=", &text) else {
        return Ok(AName::SomebodyElses {
            why: String::from("it does not carry exactly one `ExecStart=` line"),
        });
    };
    // What: the folder a checkout's pair starts its pass in,
    // which a machine-wide pair does not spell.
    // Why: the writer puts that line in one of the two shapes,
    // so its absence is a value and not a missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = theOneSettingIn('WorkingDirectory=', text)
    // ```
    let written_working_directory: Option<&str> = the_one_setting_in("WorkingDirectory=", &text);
    // What: that release's text for these two values,
    // and the same text with the line a successful pass appends.
    // Why: that release wrote both shapes at a name this build retires,
    // so a judgement that knew one of them kept every file of the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asWritten = serviceUnitTextAnEarlierReleaseWrote(directory, command)
    // const withTheAppendedLine = asWritten + THE_LINE_A_SUCCESSFUL_PASS_APPENDS
    // ```
    let as_that_release_wrote_it: String =
        service_unit_text_an_earlier_release_wrote(written_working_directory, written_command_line);
    let with_the_line_a_successful_pass_appends: String =
        format!("{as_that_release_wrote_it}{THE_LINE_A_SUCCESSFUL_PASS_APPENDS}");
    // What: whether the file's bytes are one of the two texts that release made of those two values.
    // Why: a line a person added,
    // removed or changed makes every candidate differ,
    // and that difference is the whole test of whose file this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const matches = text === asWritten || (aLineMayStand && text === withTheAppendedLine)
    // ```
    let matches_a_text_that_release_wrote: bool = text == as_that_release_wrote_it
        || (a_line_a_successful_pass_appends_may_stand
            && text == with_the_line_a_successful_pass_appends);
    if !matches_a_text_that_release_wrote {
        return Ok(AName::SomebodyElses {
            why: String::from("its lines are not the ones an earlier release wrote at that name"),
        });
    }
    // What: this tool's own service unit,
    // which records no store of its own.
    // Why: `None` is the sibling of the path unit's `Some(store)`,
    // and the command line names the store's pass rather than the store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'ours' }
    // ```
    return Ok(AName::Ours {
        watched: None,
    });
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_enable_link(file: &Path, path_unit_name: &str) -> Result<AName,
/// ToolchainError>` judges the name
/// `systemctl --user enable` links an earlier release's path unit under.
/// Why:
/// The one link this tool may remove is the one a manager made into the same folder's path unit of that pair,
/// and a link pointing anywhere else is a person's arrangement of their own files.
/// The path unit's name is a parameter because two generations' names stand on a person's disk at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtTheEnableLink(file: string, pathUnitName: string): AName
/// ```
pub(super) fn what_an_earlier_release_wrote_at_the_enable_link(
    file: &Path,
    path_unit_name: &str,
) -> Result<AName, ToolchainError> {
    // What: what stands at the link's name,
    // without following it.
    // Why: a link is told apart from a file and a folder here,
    // and only a link has a target to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = whatIsAt(file)
    // ```
    let Some(metadata) = what_is_at(file)? else {
        return Ok(AName::NothingThere);
    };
    // What: whether the entry is a symbolic link,
    // which is the one shape a manager's link has.
    // Why: a folder or a plain file at that name is a person's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isSymbolicLink()) return { kind: 'somebody-elses', why: 'it is not the link `enable` makes' }
    // ```
    if !metadata.file_type().is_symlink() {
        return Ok(AName::SomebodyElses {
            why: String::from("it is not the link `enable` makes, which is a symbolic link"),
        });
    }
    // What: the text the link holds,
    // read without following it.
    // Why: where the link points is what tells a manager's link from a person's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = readlinkSync(file)
    // ```
    let target: PathBuf = match fs::read_link(file) {
        Ok(target) => target,
        Err(error) => {
            return Ok(AName::SomebodyElses {
                why: format!("its target could not be read: {error}"),
            });
        }
    };
    // What: the one target `enable` writes,
    // which leaves the wants folder for the path unit beside it.
    // Why: a unit in the same folder is linked as `../<name>` and never as a path somewhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beside = join('..', pathUnitName)
    // ```
    let beside_it: PathBuf = Path::new("..").join(path_unit_name);
    // What: the two other spellings the same target may carry:
    // the name alone and the path unit's whole path.
    // Why: `enable` writes the relative form,
    // a person's shell may have written either,
    // and both name the same file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byItsName = pathUnitName; const byItsWholePath = join(dirname(dirname(file)), pathUnitName)
    // ```
    let by_its_name: PathBuf = PathBuf::from(path_unit_name);
    let Some(units) = file.parent().and_then(|wants| return wants.parent()) else {
        return Ok(AName::SomebodyElses {
            why: String::from("it stands in no folder"),
        });
    };
    let by_its_whole_path: PathBuf = units.join(path_unit_name);
    if target == beside_it || target == by_its_name || target == by_its_whole_path {
        // What: this tool's own link,
        // which records no store of its own.
        // Why: `None` is the path unit's `Some(store)`'s sibling,
        // and the link names the unit rather than a store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'ours' }
        // ```
        return Ok(AName::Ours {
            watched: None,
        });
    }
    // What: a link that points somewhere else,
    // which is a person's own.
    // Why: removing it would take away a name they chose to make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'somebody-elses', why: 'it points somewhere other than the earlier path unit in this folder' }
    // ```
    return Ok(AName::SomebodyElses {
        why: String::from("it points somewhere other than the earlier path unit in this folder"),
    });
}

/// What:
/// `fn the_text_of_a_file_this_tool_wrote(file: &Path) -> Result<TheTextOfAName, ToolchainError>` answers a name's text
/// when a plain file this tool could have written stands there.
/// Why:
/// Every judgement here needs the same three answers first,
/// and a link,
/// a folder and a file whose bytes are not text are all somebody else's:
/// `fs::write` makes a plain file,
/// so a link at one of these names was never that release's writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTextOfAFileThisToolWrote(file: string): TheTextOfAName
/// ```
fn the_text_of_a_file_this_tool_wrote(file: &Path) -> Result<TheTextOfAName, ToolchainError> {
    // What: what stands at the name,
    // without following a link there.
    // Why: the three shapes a name can hold are told apart before anything is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = whatIsAt(file)
    // ```
    let Some(metadata) = what_is_at(file)? else {
        return Ok(TheTextOfAName::NothingThere);
    };
    // What: whether a plain file stands there rather than a link or a folder.
    // Why: a link into a dotfiles folder is the state a person keeps their own units in,
    // not a file this tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile()) return { kind: 'somebody-elses', why: 'it is a link or a folder' }
    // ```
    if !metadata.file_type().is_file() {
        return Ok(TheTextOfAName::SomebodyElses {
            why: String::from(
                "it is a link or a folder rather than the file an earlier release wrote at that name",
            ),
        });
    }
    // What: the file's bytes read as text,
    // or the reason they are not text this tool writes.
    // Why: a unit file is text,
    // so bytes that are not text are not a unit file this tool could have written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(file, 'utf8')
    // ```
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            return Ok(TheTextOfAName::SomebodyElses {
                why: format!("it could not be read as text: {error}"),
            });
        }
    };
    // What: the text,
    // for the caller's comparison with this build's own writer.
    // Why: the judgement is that comparison,
    // so nothing else is answered here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'text', text }
    // ```
    return Ok(TheTextOfAName::Text {
        text,
    });
}
