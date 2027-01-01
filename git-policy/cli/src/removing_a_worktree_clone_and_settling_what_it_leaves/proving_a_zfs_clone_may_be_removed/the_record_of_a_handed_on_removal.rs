//! What:
//!  The small record one handed-on removal leaves under its slot's name,
//!  the two writes it takes,
//!  and the one line a command prints from it.
//! Why:
//!  A removal that goes on in a child of the command's own session removes the binding,
//!  and the plan the reader of a forced act's receipt starts from,
//!  so the report that child keeps,
//!  which round B5 files beside the act's own lines,
//!  reaches nobody
//!  (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`,
//!  round C7).
//!  The owner answered on 2026-12-01T08:32:17-05:00
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "Whether a later command says that a removal handed on to a new program finished"):
//!  "when the command hands the removal on it writes a small record keyed by the slot's name;
//!  when the new program finishes it adds whether its report names something a person has to act on",
//!  and the three commands that name the slot print one line when it does,
//!  with the add going on.
//!  So the record lives where a command already reads a slot's traces:
//!  the wrapper's own record home,
//!  in the `forced-acts` folder the receipt and the lines file stand in,
//!  under the slot's name and a suffix of its own,
//!  mode `0600` in a folder of mode `0700` (`forced_act_traces.rs`).
//!  One file stands per slot name:
//!  a later hand-over of the same name replaces it,
//!  and the add of that slot removes it,
//!  so the count is the slot names whose handed-on removal finished
//!  since that name was last added.
//!  Nothing here writes a line the report prints and nothing rewrites a report:
//!  the judgement is read from the report's own fields
//!  (`removal_report.rs`,
//!  `names_something_a_person_has_to_do`),
//!  and the line is one sentence a person reads at the three commands.
//!  A record a command cannot read is said to be so and stops nothing,
//!  in the words `removal_stop_sentences.rs` keeps for the sentences a person acts on for a removal:
//!  a file under a slot's name that is no record is a person's mistake or a damaged file,
//!  and a command that stayed silent about a record that might name work left
//!  would hide the one thing this record exists to say.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeTheHandedOnRecord({ commonDir, slot, cloneGuid });            // the hand-over
//! writeTheFinishedRecord({ commonDir, slot, cloneGuid, namesWork }); // the child
//! const line = theLineOfAHandedOnRemoval({ commonDir, slot, bindingHome }); // string | undefined
//! endTheRecord({ commonDir, slot });                                 // the add
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    slot_of,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the file one handed-on removal's record is written under,
/// after the slot's name.
pub(crate) const HANDED_ON_RECORD_SUFFIX: &str = ".handed-on-removal";

/// The word the record's first line carries,
/// which is the grammar's version and the whole of its identity.
pub(crate) const HANDED_ON_RECORD_GRAMMAR: &str = "handed-on-removal v1";

/// The most bytes of a record this reader takes,
/// which is four lines of a slot,
/// a GUID and two times at the widths the grammar allows.
/// Why:
///  A bound keeps a file a person or a broken writer left from being read into memory,
///  and a record of this grammar is under 300 bytes at the longest slot name a folder allows.
pub(crate) const HANDED_ON_RECORD_LIMIT: u64 = 4 * 1024;

/// The word the line names when the new program's report names something a person has to act on.
const NAMES_WORK: &str = "names-work";

/// The word the line names when it names nothing.
const NOTHING_TO_DO: &str = "nothing-to-do";

/// What:
///  One handed-on removal as its record holds it:
///  the slot it is keyed by,
///  the clone its removal destroyed,
///  and what the new program's report came to,
///  or nothing where the new program has not finished.
/// Why:
///  The three facts are the whole record:
///  the slot is the key a person types,
///  the clone is what tells this slot's record from one an earlier clone of the same name left,
///  and the finish is the one answer a command acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHandedOnRemoval = { slot: string; cloneGuid: DatasetGuid; finished: { time: string; namesWork: boolean } | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHandedOnRemoval {
    /// The slot name the record is keyed by,
    /// which the record itself repeats.
    pub(crate) slot: String,
    /// The clone whose removal went on in the new program.
    pub(crate) clone_guid: DatasetGuid,
    /// What the new program's report came to,
    /// and nothing while it has not said.
    pub(crate) finished: Option<AFinishedRemoval>,
}

/// What:
///  What a new program said about the report it kept,
///  and when it said it.
/// Why:
///  The finish is the one field a command acts on,
///  and the time is what lets a person tell a record this run wrote from one that stood there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFinishedRemoval = { time: string; namesWork: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AFinishedRemoval {
    /// The clock's own time of the write,
    /// as `now_iso` answers it.
    pub(crate) time: String,
    /// Whether the report the new program kept names something a person has to act on.
    pub(crate) names_work: bool,
}

/// What:
///  The file one slot's handed-on removal is recorded in,
///  under the repository's own record home.
/// Why:
///  One rule names the file for both writers and for every reader,
///  so a sentence that names it and the write that fills it cannot disagree,
///  and it stands beside the answer and the lines of the same removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = tracesFolder(commonDir) / `${slot}.handed-on-removal`;
/// ```
pub(crate) fn the_record_path(
    common_dir: &Path,
    slot: &str,
) -> PathBuf {
    return ForcedActTraces::home(common_dir)
        .folder()
        .join(format!("{slot}{HANDED_ON_RECORD_SUFFIX}"));
}

/// What:
///  Record that this slot's removal went on in a child of the command's own session.
/// Why:
///  The owner's answer names this write as the command's own,
///  before the new program says anything,
///  so the record stands while the child works and after a child that never finished.
///  It carries no finish,
///  and a command prints nothing from it until the child adds the answer.
///
/// # Errors
/// The folder cannot be made or the file cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTheHandedOnRecord({ commonDir, slot, cloneGuid });
/// ```
pub(crate) fn write_the_handed_on_record(
    common_dir: &Path,
    slot: &str,
    clone_guid: DatasetGuid,
) -> Result<(), String> {
    let record: AHandedOnRemoval = AHandedOnRemoval {
        slot: String::from(slot),
        clone_guid,
        finished: None,
    };
    return write_the_record(common_dir, &record);
}

/// What:
///  Add to the record of this slot's handed-on removal what its new program's report came to.
/// Why:
///  The new program keeps the report a removal that finished in the command would have printed,
///  and deleting the binding the receipt reader starts from is what makes the report unreachable,
///  so this write is the one place the answer reaches a person afterwards.
///  The record is written whole rather than read and rewritten:
///  the child may finish before the command's own write lands,
///  and a finish added to a record that does not stand would be lost.
///
/// # Errors
/// The folder cannot be made or the file cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTheFinishedRecord({ commonDir, slot, cloneGuid, namesWork });
/// ```
pub(crate) fn write_the_finished_record(
    common_dir: &Path,
    slot: &str,
    clone_guid: DatasetGuid,
    names_work: bool,
) -> Result<(), String> {
    let record: AHandedOnRemoval = AHandedOnRemoval {
        slot: String::from(slot),
        clone_guid,
        finished: Some(AFinishedRemoval {
            time: now_iso(),
            names_work,
        }),
    };
    return write_the_record(common_dir, &record);
}

/// What:
///  Take the record away,
///  because that slot was added again.
/// Why:
///  The owner's answer gives the record its end:
///  "one small file per handed-on removal until that slot is added again",
///  and the add of a slot is the command that makes the slot a new clone.
///  A name nothing stands at is the same removal,
///  so a second end costs nothing.
///
/// # Errors
/// The unlink failed for a reason other than the name being absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unlink(path);
/// ```
pub(crate) fn end_the_record(
    common_dir: &Path,
    slot: &str,
) -> Result<(), String> {
    // What: a slot that is no plain name has no record of this folder to end.
    // Why: a name with a separator would name a file of another folder,
    // and this command removes no file it did not write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isAPlainSlotName(slot)) return;
    // ```
    if !is_a_plain_slot_name(slot) {
        return Ok(());
    }
    let path: PathBuf = the_record_path(common_dir, slot);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the handed-on removal's record at {} could not be removed ({error})",
            path.display()
        )),
    };
}

/// What:
///  The one line a command prints about the handed-on removal of the slot its words name,
///  or nothing.
/// Why:
///  This is the sentence the owner's answer describes and the one place its words are written,
///  so the three commands that print it cannot spell it three ways.
///  Nothing is printed for a record that names nothing to do,
///  which is the answer's "a clean finish stays silent",
///  and for a slot whose removal has not finished.
///  A record naming another clone than the slot's own is another clone's work and is not this slot's:
///  the slot's clone is the binding's own `cloneGuid` where one stands,
///  and a slot with no binding is one whose removal took it,
///  so the record is the only trace that slot has.
///  A record a person left at the name,
///  or one cut short,
///  is said to be so rather than read as a removal that left nothing:
///  silence would hide the one thing this file exists to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theLineOfAHandedOnRemoval({ commonDir, slot });   // string | undefined
/// ```
pub(crate) fn the_line_of_a_handed_on_removal(
    common_dir: &Path,
    slot: &str,
) -> Option<String> {
    // What: a slot that is no plain name has no record under this folder,
    // and the command's own reading says why.
    // Why: the record's name is the slot's,
    // so a slot that is no plain name would name a file of another folder,
    // and a line about such a file would be a line about something no removal wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isAPlainSlotName(slot)) return undefined;
    // ```
    if !is_a_plain_slot_name(slot) {
        return None;
    }
    let read: Result<Option<AHandedOnRemoval>, String> = read_the_record(common_dir, slot);
    let record: AHandedOnRemoval = match read {
        // What: no record stands under this slot's name,
        // which is every slot whose removal never went to a child.
        // Why: a command that printed a line here would say something about nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case undefined: return undefined;
        // ```
        Ok(None) => return None,
        Ok(Some(record)) => record,
        Err(refusal) => {
            return Some(the_line_of_a_record_that_could_not_be_read(
                slot,
                the_record_path(common_dir, slot).as_path(),
                refusal.as_str(),
            ));
        }
    };
    // What: a record this slot's own,
    // or another clone's work that is not this slot's.
    // Why: a slot added again holds a new clone,
    // so the record an earlier clone's removal left is no news about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theSlotsClone(commonDir, slot)?.cloneGuid !== record.cloneGuid) return undefined;
    // ```
    if !is_this_slots_clone(common_dir, slot, record.clone_guid) {
        return None;
    }
    let finished: AFinishedRemoval = record.finished?;
    // What: the answer's own silence for a report that names nothing a person has to act on.
    // Why: a person who is owed nothing is told nothing,
    // which is the option the owner chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!finished.namesWork) return undefined;
    // ```
    if !finished.names_work {
        return None;
    }
    return Some(the_line_of_a_removal_that_left_work(
        slot,
        ForcedActTraces::home(common_dir)
            .lines_path(record.clone_guid)
            .as_path(),
    ));
}

/// What:
///  Whether the clone one record names is the clone the slot holds now,
///  or the slot holds no binding at all.
/// Why:
///  A slot whose binding stands holds a clone that is not the record's where the two GUIDs differ,
///  and a slot whose removal took its binding has no clone to hold anything,
///  so the record is the only trace that slot has and is read as its own.
///  A binding that stands and cannot be read proves neither,
///  so the record is read as this slot's:
///  the line names the report's file and says nothing a person would have to trust about a clone,
///  and silence would be the worse answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bound = readBinding(homeFolder(commonDir), slot);
/// return bound.kind === 'missing' || bound.kind === 'unreadable' || bound.cloneGuid === record.cloneGuid;
/// ```
fn is_this_slots_clone(
    common_dir: &Path,
    slot: &str,
    recorded_clone: DatasetGuid,
) -> bool {
    let read: Result<BindingRecord, RecordRefusalAtTheFile> =
        read_binding(home_folder(common_dir).as_path(), slot);
    return match read {
        Ok(bound) => bound.clone_guid == Some(recorded_clone),
        // What: a slot whose record home holds no binding,
        // and one whose binding stands and cannot be read.
        // Why: a slot whose removal took its binding has no clone to hold anything,
        // so the record is the only trace that slot has;
        // and a binding that stands and cannot be read proves neither clone,
        // so the record is read as this slot's rather than dropped,
        // because silence is the worse answer for a record that may name work a person has to do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'missing': case 'unreadable': return true;
        // ```
        Err(_refusal) => true,
    };
}

/// What:
///  Whether one word is a slot name this folder can file a record under.
/// Why:
///  A slot is the last component of a destination a person typed,
///  and the record's file name is that word,
///  so a word with a path separator or one that names a folder above would name a file of another folder.
///  The route's own rule reads a path as a key,
///  and this asks it the same question it asks of a destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plain = slotOf(Path.from(slot)) === slot;
/// ```
fn is_a_plain_slot_name(slot: &str) -> bool {
    let Ok(name) = slot_of(Path::new(slot)) else {
        return false;
    };
    return name == slot;
}

fn after_the_slot_word(line: &str) -> Option<&str> {
    return line.strip_prefix("slot ");
}

fn after_the_clone_word(line: &str) -> Option<&str> {
    return line.strip_prefix("clone ");
}

/// What:
///  The record's file read into the value both writers write and one reader reads,
///  or the refusal that says why it is not one.
/// Why:
///  One grammar read in one place is what lets the writers and the reader agree,
///  and every way a file is not this record names the line it stopped at.
///
/// # Errors
/// The read's own answer,
/// or the line of the grammar the file broke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = parseTheRecord(readPlainTextAt(path, LIMIT));
/// ```
fn read_the_record(
    common_dir: &Path,
    slot: &str,
) -> Result<Option<AHandedOnRemoval>, String> {
    let path: PathBuf = the_record_path(common_dir, slot);
    let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        path.as_path(),
        HANDED_ON_RECORD_LIMIT,
    ) {
        Ok(text) => text,
        // What: no file under this slot's name,
        // which is the ordinary answer of every slot no hand-over touched.
        // Why: that is told apart from a file that is there and refused,
        // because one is silence and one is a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case ENOENT: return undefined;
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!("it could not be read ({error})"));
        }
    };
    return parse_the_record(text.as_str(), slot).map(Some);
}

/// What:
///  One record's text read into its three fields.
/// Why:
///  The grammar is four lines in a fixed order,
///  and a file that is not one says which line it broke,
///  so a person who reads the line knows what the file is.
///
/// # Errors
/// The line of the grammar the text broke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = parseTheRecord(text, slot);   // throws the line that broke
/// ```
fn parse_the_record(
    text: &str,
    slot: &str,
) -> Result<AHandedOnRemoval, String> {
    let mut lines = text.lines();
    // What: the grammar's own first line,
    // which says what kind of file this is.
    // Why: a name under a record folder that holds another kind of file is no record of a hand-over,
    // and a version of its own lets a later grammar refuse this one rather than read it wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines[0] !== HANDED_ON_RECORD_GRAMMAR) throw new Error('the first line is not ...');
    // ```
    let grammar: Option<&str> = lines.next();
    if grammar != Some(HANDED_ON_RECORD_GRAMMAR) {
        return Err(format!(
            "its first line is not `{HANDED_ON_RECORD_GRAMMAR}`"
        ));
    }
    let Some(recorded_slot) = lines.next().and_then(after_the_slot_word) else {
        return Err(String::from("its second line names no slot"));
    };
    // What: the slot the record repeats,
    // which must be the name it is filed under.
    // Why: a record whose slot disagrees with its file name is a copied or renamed file,
    // and reading it as this slot's would say another slot's work is this one's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (recordedSlot !== slot) throw new Error('its slot is not the name it is filed under');
    // ```
    if recorded_slot != slot {
        return Err(format!(
            "its slot is `{recorded_slot}`, and the file is filed under `{slot}`"
        ));
    }
    let Some(clone) = lines.next().and_then(after_the_clone_word) else {
        return Err(String::from("its third line names no clone"));
    };
    let clone_guid: DatasetGuid = match DatasetGuid::parse(clone) {
        Ok(guid) => guid,
        Err(refusal) => return Err(format!("its clone is no GUID ({})", refusal.message())),
    };
    let finished: Option<AFinishedRemoval> = match lines.next() {
        None => None,
        Some(line) => Some(parse_the_finish(line)?),
    };
    // What: a fifth line,
    // which this grammar does not have.
    // Why: a file with more in it than this grammar is a file something else wrote,
    // and a reader that kept the four lines it knew and dropped the rest would act on half a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.next() !== undefined) throw new Error('it holds more lines than ...');
    // ```
    if lines.next().is_some() {
        return Err(format!(
            "it holds more lines than `{HANDED_ON_RECORD_GRAMMAR}` has"
        ));
    }
    return Ok(AHandedOnRemoval {
        slot: String::from(recorded_slot),
        clone_guid,
        finished,
    });
}

/// What:
///  The finish line read into what the new program said and when it said it.
/// Why:
///  The two words of the answer are the whole of what a command acts on,
///  so a line that holds neither is refused rather than read as one.
///
/// # Errors
/// The line is not a finish of this grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = parseTheFinish(line);   // throws when the line is not 'finished <time> <word>'
/// ```
fn parse_the_finish(line: &str) -> Result<AFinishedRemoval, String> {
    let Some(rest) = line.strip_prefix("finished ") else {
        return Err(format!("its fourth line is no finish (`{line}`)"));
    };
    let Some((time, word)) = rest.split_once(' ') else {
        return Err(String::from("its finish names no word"));
    };
    let names_work: bool = match word {
        NAMES_WORK => true,
        NOTHING_TO_DO => false,
        other => {
            return Err(format!(
                "its finish says `{other}`, and this grammar knows `{NAMES_WORK}` and `{NOTHING_TO_DO}`"
            ));
        }
    };
    return Ok(AFinishedRemoval {
        time: String::from(time),
        names_work,
    });
}

/// What:
///  One record's value as the text its file holds.
/// Why:
///  The writer and the reader share one grammar,
///  so the text is written once here rather than in each writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = record.text();
/// ```
impl AHandedOnRemoval {
    /// The file's whole text.
    fn text(&self) -> String {
        let mut text: String = format!(
            "{HANDED_ON_RECORD_GRAMMAR}\nslot {}\nclone {}\n",
            self.slot,
            self.clone_guid.file_name()
        );
        if let Some(finished) = &self.finished {
            text.push_str(
                format!(
                    "finished {} {}\n",
                    finished.time,
                    match finished.names_work {
                        true => NAMES_WORK,
                        false => NOTHING_TO_DO,
                    }
                )
                .as_str(),
            );
        }
        return text;
    }
}

/// What:
///  Publish one record whole at this slot's name,
///  mode `0600` in the account's own folder.
/// Why:
///  A record the next command reads must be one whole record or the one that stood there,
///  so the bytes are staged beside the name and published by one rename,
///  and the folder is made the way every folder of the wrapper's record home is.
///
/// # Errors
/// The folder cannot be made or the file cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(dirname(path), { recursive: true, mode: 0o700 });
/// replacePrivateFile({ path, bytes });
/// ```
fn write_the_record(
    common_dir: &Path,
    record: &AHandedOnRemoval,
) -> Result<(), String> {
    if !is_a_plain_slot_name(record.slot.as_str()) {
        return Err(format!(
            "`{}` is no plain slot name, so no record is filed under it",
            record.slot
        ));
    }
    let path: PathBuf = the_record_path(common_dir, record.slot.as_str());
    if let Some(folder) = path.parent()
        && !folder.as_os_str().is_empty()
    {
        match create_private_directory_all(folder) {
            Ok(()) => {}
            Err(error) => {
                return Err(format!(
                    "the folder at {} could not be made ({error})",
                    folder.display()
                ));
            }
        }
    }
    return match replace_private_file(path.as_path(), record.text().as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the file at {} could not be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  The one line a person reads when a handed-on removal finished,
///  and its report names something still to do.
/// Why:
///  The line is the answer's own shape
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the example shown with "Only when work is left"),
///  and it names the file a person opens rather than a path they derive.
///  It says nothing was written to say it,
///  which is the promise the receipt's sentence beside it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the removal of the slot \`${slot}\`, which went on in a new program, finished, and its report names something still to do: read ${lines}, the file that program kept the removal's report in. Nothing was written, moved or rewritten to say this line.`
/// ```
pub(crate) fn the_line_of_a_removal_that_left_work(
    slot: &str,
    lines: &Path,
) -> String {
    return format!(
        "the removal of the slot `{slot}`, which went on in a new program, finished, and its report names something still to do: read {}, the file that program kept the removal's report in. Nothing was written, moved or rewritten to say this line.",
        lines.display()
    );
}

/// What:
///  The one line a person reads when the record of a handed-on removal stands and cannot be read as one.
/// Why:
///  Such a record may be the only thing that says work is left,
///  so a command that stayed silent about it would hide exactly what this round exists to tell.
///  The line names the file and the reader's own reason,
///  and says that it stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the slot \`${slot}\` has a file where a handed-on removal's record is filed, at ${path}, and it cannot be read as one: ${refusal} This line stops nothing: ...`
/// ```
pub(crate) fn the_line_of_a_record_that_could_not_be_read(
    slot: &str,
    path: &Path,
    refusal: &str,
) -> String {
    return format!(
        "the slot `{slot}` has a file where a handed-on removal's record is filed, at {}, and it cannot be read as one: {refusal} This line stops nothing: the record is not the removal, and the commands of this slot go on. Nothing was written, moved or rewritten to say it.",
        path.display()
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_record_of_a_handed_on_removal_tests.rs"]
mod tests;
