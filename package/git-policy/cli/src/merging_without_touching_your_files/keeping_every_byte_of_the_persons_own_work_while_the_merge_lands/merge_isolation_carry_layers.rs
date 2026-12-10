//! What:
//!  What one layer of one path the merge changes ends as once the person's own work is carried
//!  onto the merge:
//!  the merge's side,
//!  the person's bytes,
//!  a word-level merge of the two,
//!  both sides between conflict markers,
//!  or one side kept whole with the reason it could not be merged.
//!  The three sides of a layer and the mode it ends with are `merge_isolation_carry_layer_sides.rs`.
//! Why:
//!  A person's unsaved and staged work are two layers of the same path,
//! and each is merged with the merge on its
//!  own so a staged edit stays staged and an unsaved one stays unsaved (`SPEC.md`,
//! "Merges and commits never fail",
//!  "Carry edits forward").
//! The text merge is the word-level pass the package already runs
//! (`merge_second_pass.rs`),
//!  reused rather than written again:
//! its answer decides whether a region merges,
//! and `word_merge::keep_both` gives the file the same
//!  merge with both sides kept where it does not.
//! A file the pass cannot take as text keeps the person's bytes whole:
//! a
//!  binary file has no markers to hold two sides in,
//! and half a picture is worse than the person's own copy beside the
//!  merge's version in the commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const end = decide(runner, path, { base, ours, theirs }); // { outcome: 'merges' | 'ours' | 'merged' | 'kept' | 'gone', mode }
//! ```

use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_layer_sides::Layer;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_layer_sides::Side;
/// The kind of entry a side holds,
/// and the mode one layer ends with.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_layer_sides::{
    Kind,
    end_mode,
    mode_of,
    the_kind_of,
    the_same_entry,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::second_pass;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::{
    Conflict,
    Stage,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::GitRunner;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_objects::write_blob;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::AttributeSource;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::unfit;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::{
    Left,
    Verdict,
};
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::MergedPart;
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::{
    WordMerge,
    keep_both,
    merge_by_word,
};

/// The labels the two sides carry between conflict markers.
///  A person reads them in their editor,
/// so each says whose version it is.
pub const OUR_LABEL: &str = "your changes";

/// The label of the merge's side between conflict markers.
pub const THEIR_LABEL: &str = "the merge";

/// The reason a path is named when the merge deletes it and the person changed it.
pub const MODIFY_DELETE: &str = "the merge deletes it";

/// The reason a path is named when nothing stood at it for the person and the merge changed it.
///  The capture is what says that,
/// so the words claim nothing about how the path came to be empty:
/// a file a
///  command set aside before the capture leaves the same state,
/// and the line about that copy names it
///  (`merge_isolation_kept_copies.rs`).
pub const DELETE_MODIFY: &str =
    "nothing stood there when the merge captured it, and the merge changes it";

/// The reason a path is named when both sides hold a kind of entry the text merge cannot take.
pub const NOT_TEXT: &str = "its changes cannot be merged as text";

/// What becomes of one layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'merges' } | { kind: 'ours' } | { kind: 'merged'; bytes: Uint8Array; conflict: boolean; parts: MergedPart[] } | { kind: 'kept'; why: string } | { kind: 'gone'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Nothing of the person's is in this layer for the merge to touch:
    /// the layer ends as the merge's side.
    Merges,
    /// The person's object ends the layer,
    /// byte for byte.
    Ours,
    /// New text ends the layer.
    Merged {
        /// The bytes in the object form Git records.
        bytes: Vec<u8>,
        /// Whether the bytes hold conflict markers.
        conflict: bool,
        /// The regions the word pass merged.
        parts: Vec<MergedPart>,
    },
    /// The person's object ends the layer,
    /// and the path is named with this reason.
    Kept(&'static str),
    /// Nothing stands at the path,
    /// and the path is named with this reason.
    Gone(&'static str),
}

/// How one layer ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decision = { outcome: Outcome; mode: string | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Decision {
    /// What the layer holds.
    pub outcome: Outcome,
    /// The mode it holds it with,
    /// or nothing when the path ends absent.
    pub mode: Option<String>,
}
/// What:
///  Whether the word pass can read both sides as two texts.
/// Why:
///   The pass reads a file's bytes as text;
/// a link's bytes are its target's text,
/// and a submodule's
///  object is a commit,
/// so a pass over either writes its answer where the entry cannot hold it:
/// measured,
///  two added
/// links were merged into conflict markers and the link's target became that marker text
/// (a cross-vendor
///  review,
/// round 133,
/// its fourth finding).
///  A side that is not a plain file keeps the person's entry whole and is
/// named instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readable = (ours, theirs) => kindOf(ours.mode) === 'file' && kindOf(theirs.mode) === 'file';
/// ```
fn the_pass_reads_both_sides(
    ours: &Side,
    theirs: &Side,
) -> bool {
    return the_kind_of(ours.mode.as_str()) == Kind::File
        && the_kind_of(theirs.mode.as_str()) == Kind::File;
}

/// What:
///  Read one object's bytes,
/// which a kept conflict needs to hold both of its sides.
/// Why:
///   The second pass reads the stages itself but keeps no bytes;
/// a region it cannot merge needs the three texts to write the
///  markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function bytes(runner, oid: string): Promise<Uint8Array>;
/// ```
async fn bytes_of(
    runner: &dyn GitRunner,
    oid: &str,
) -> Result<Vec<u8>, String> {
    let reply = runner.run(&["cat-file", "blob", oid], None, None).await?;
    if reply.code != Some(0) {
        return Err(format!(
            "git cat-file {oid} failed: {}",
            String::from_utf8_lossy(reply.stderr.as_slice()).trim()
        ));
    }
    return Ok(reply.stdout);
}

/// What:
///  The stage a side is,
/// as the second pass reads it.
/// Why:
///  A missing side is what tells the pass the path was added,
/// deleted or kept on one side only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stage = (side) => side === null ? null : { mode: parseInt(side.mode, 8), oid: side.oid };
/// ```
fn stage_of(found: &Side) -> Stage {
    return Stage {
        mode: u32::from_str_radix(found.mode.as_str(), 8).unwrap_or(0),
        oid: found.oid.clone(),
    };
}

/// What:
///  The stage a side is,
/// when the side holds an entry.
/// Why:
///   A side with no entry has no stage at all,
///  which is what tells the pass the path was added or deleted.
fn stage(side: &Option<Side>) -> Option<Stage> {
    return side.as_ref().map(stage_of);
}

/// What:
///  What one layer of one path ends as.
/// Why:
///   The three sides decide most layers with no object read at all:
/// a side that holds the base's own
///  entry is the merge's to take,
/// and a side the merge leaves alone is the person's.
/// Only two sides that are both
///  plain files reach the word pass,
/// whose gating (one mode,
/// text,
/// small,
/// no merge driver) decides whether a
///  region can be merged or both sides must stay between markers;
/// a link or a submodule on either side keeps
///  the person's entry whole and is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decide(runner, path, layer): Decision; // throws when Git cannot be read
/// ```
pub async fn decide(
    runner: &dyn GitRunner,
    path: &[u8],
    layer: &Layer,
) -> Result<Decision, String> {
    if the_same_entry(&layer.base, &layer.ours) {
        return Ok(Decision {
            outcome: Outcome::Merges,
            mode: end_mode(layer),
        });
    }
    if the_same_entry(&layer.ours, &layer.theirs) || the_same_entry(&layer.theirs, &layer.base) {
        return Ok(Decision {
            outcome: Outcome::Ours,
            mode: end_mode(layer),
        });
    }
    match (&layer.ours, &layer.theirs) {
        (Some(ours), None) => {
            return Ok(Decision {
                outcome: Outcome::Kept(MODIFY_DELETE),
                mode: Some(ours.mode.clone()),
            });
        }
        (None, Some(_)) => {
            return Ok(Decision {
                outcome: Outcome::Gone(DELETE_MODIFY),
                mode: None,
            });
        }
        (None, None) => {
            return Ok(Decision {
                outcome: Outcome::Merges,
                mode: None,
            });
        }
        // A link and a file, two links, and a submodule and a file are not two texts a word pass can merge: measured, a
        //  merge wrote the person's link target and the merge's lines between markers into a link whose target was that whole
        //  text, so the link they made was gone. Their entry is kept whole, with their own mode, and named with the merge's
        //  version in the merge commit.
        (Some(ours), Some(theirs)) => {
            if !the_pass_reads_both_sides(ours, theirs) {
                return Ok(Decision {
                    outcome: Outcome::Kept(NOT_TEXT),
                    mode: Some(ours.mode.clone()),
                });
            }
        }
    }
    if layer.base.is_none() {
        // Both sides added the path, so there is no ancestor to merge from: the two texts are the whole of it, and the word
        //  pass still settles the regions that agree.
        let (Some(ours), Some(theirs)) = (&layer.ours, &layer.theirs) else {
            return Err(String::from("a path both sides added holds two sides"));
        };
        let ours_bytes: Vec<u8> = bytes_of(runner, ours.oid.as_str()).await?;
        let theirs_bytes: Vec<u8> = bytes_of(runner, theirs.oid.as_str()).await?;
        if unfit(ours_bytes.as_slice()).is_some() || unfit(theirs_bytes.as_slice()).is_some() {
            return Ok(Decision {
                outcome: Outcome::Kept(NOT_TEXT),
                mode: Some(ours.mode.clone()),
            });
        }
        return match merge_by_word(b"", ours_bytes.as_slice(), theirs_bytes.as_slice()) {
            WordMerge::Resolved {
                merged,
                parts,
            } => Ok(Decision {
                outcome: Outcome::Merged {
                    bytes: merged,
                    conflict: false,
                    parts,
                },
                mode: end_mode(layer),
            }),
            WordMerge::Conflict {
                ..
            } => Ok(Decision {
                outcome: Outcome::Merged {
                    bytes: keep_both(
                        b"",
                        ours_bytes.as_slice(),
                        theirs_bytes.as_slice(),
                        (OUR_LABEL, THEIR_LABEL),
                    ),
                    conflict: true,
                    parts: Vec::new(),
                },
                mode: end_mode(layer),
            }),
        };
    }
    let conflict: Conflict = Conflict {
        path: path.to_vec(),
        base: stage(&layer.base),
        ours: stage(&layer.ours),
        theirs: stage(&layer.theirs),
    };
    let verdicts: Vec<Verdict> =
        second_pass(runner, &[conflict], AttributeSource::Invocation).await?;
    let Some(verdict) = verdicts.into_iter().next() else {
        return Err(String::from(
            "the second pass answered nothing for a path it was given",
        ));
    };
    match verdict {
        Verdict::Merged(file) => {
            return Ok(Decision {
                outcome: Outcome::Merged {
                    bytes: file.bytes,
                    conflict: false,
                    parts: file.parts,
                },
                mode: end_mode(layer),
            });
        }
        Verdict::Left {
            why,
            ..
        } => {
            if !matches!(why, Left::Overlap(_)) {
                return Ok(Decision {
                    outcome: Outcome::Kept(NOT_TEXT),
                    mode: mode_of(&layer.ours),
                });
            }
            let (Some(base), Some(ours), Some(theirs)) = (&layer.base, &layer.ours, &layer.theirs)
            else {
                return Err(String::from(
                    "a conflict the pass resolved as an overlap holds every stage",
                ));
            };
            let bytes: Vec<u8> = keep_both(
                bytes_of(runner, base.oid.as_str()).await?.as_slice(),
                bytes_of(runner, ours.oid.as_str()).await?.as_slice(),
                bytes_of(runner, theirs.oid.as_str()).await?.as_slice(),
                (OUR_LABEL, THEIR_LABEL),
            );
            return Ok(Decision {
                outcome: Outcome::Merged {
                    bytes,
                    conflict: true,
                    parts: Vec::new(),
                },
                mode: end_mode(layer),
            });
        }
    }
}

/// What:
///  What one layer ends as without the word pass,
/// for controls that need the verdict of the equality rules alone.
/// Why:
///   The first four rules decide every layer whose sides agree or hold a missing side,
/// and they cost no
///  object read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decideWithoutThePass(layer): Decision | null;
/// ```
pub fn decide_without_the_pass(layer: &Layer) -> Option<Decision> {
    if the_same_entry(&layer.base, &layer.ours) {
        return Some(Decision {
            outcome: Outcome::Merges,
            mode: end_mode(layer),
        });
    }
    if the_same_entry(&layer.ours, &layer.theirs) || the_same_entry(&layer.theirs, &layer.base) {
        return Some(Decision {
            outcome: Outcome::Ours,
            mode: end_mode(layer),
        });
    }
    match (&layer.ours, &layer.theirs) {
        (Some(ours), None) => {
            return Some(Decision {
                outcome: Outcome::Kept(MODIFY_DELETE),
                mode: Some(ours.mode.clone()),
            });
        }
        (None, Some(_)) => {
            return Some(Decision {
                outcome: Outcome::Gone(DELETE_MODIFY),
                mode: None,
            });
        }
        (None, None) => {
            return Some(Decision {
                outcome: Outcome::Merges,
                mode: None,
            });
        }
        (Some(ours), Some(theirs)) => {
            if the_pass_reads_both_sides(ours, theirs) {
                return None;
            }
            return Some(Decision {
                outcome: Outcome::Kept(NOT_TEXT),
                mode: Some(ours.mode.clone()),
            });
        }
    }
}

/// The object a merged layer's bytes are written as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeLayerBytes(runner, bytes): Promise<string>;
/// ```
pub async fn write_layer_bytes(
    runner: &dyn GitRunner,
    bytes: &[u8],
) -> Result<String, String> {
    return write_blob(runner, bytes).await;
}

/// The decisions of one layer of one path,
/// and the words each reason adds.
#[cfg(test)]
#[path = "merge_isolation_carry_layers_tests.rs"]
mod tests;
