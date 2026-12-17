//! What:
//!  Reading one physical line of a workflow or composite action and advancing the walk.
//! Why:
//!  The walk must skip comments and blanks,
//!  refuse a second document or tab indentation,
//!  track a multi-line `runs-on` value,
//!  open the sequence items a line's dashes stand for,
//!  and route each line's content to keys,
//!  aliases or a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function step(index: number): number;
//! function inStepsList(): boolean;
//! ```

/// Import the anchor table's targets and merge-key refusal.
use crate::workflow_anchors::{
    AnchorTarget,
    merge_key,
};
/// Import the line record and the entry reader.
use crate::workflow_lines::{
    Content,
    Entry,
    Line,
    parse_entry,
};
/// Import the records the walk fills in.
use crate::workflow_model::{
    Step,
    WalkError,
};
/// Import the refusal constructor at a workflow byte offset.
use crate::workflow_walk::refuse;
/// Import the walk state and its frame bookkeeping.
use crate::workflow_walk_frames::Walker;

/// Line-step handling of one walk.
impl Walker<'_> {
    /// What:
    ///  Read the line at `index` and return the index of the next line to read.
    /// Why:
    ///  Every line either advances one line,
    ///  advances past a block body,
    ///  or is refused at the byte where its unsupported form starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function step(index: number): number;
    /// ```
    pub(crate) fn step(
        &mut self,
        index: usize,
    ) -> Result<usize, WalkError> {
        let (skippable, start, indent, text): (bool, usize, usize, String) = {
            let line: &Line<'_> = &self.lines[index];
            (
                line.is_skippable(),
                line.text_start(),
                line.indent,
                String::from(line.text),
            )
        };
        if skippable {
            return Ok(index + 1);
        }
        if text == "..." {
            return Err(refuse(
                start,
                "a document end marker; a workflow is one document",
            ));
        }
        if text == "---" || text.starts_with("--- ") {
            if self.content_seen {
                return Err(refuse(
                    start,
                    "a second YAML document; a workflow is one document",
                ));
            }
            return Ok(index + 1);
        }
        if text.starts_with('%') && indent == 0 && !self.content_seen {
            return Ok(index + 1);
        }
        self.content_seen = true;
        if let Some((_, column)) = self.runs_on
            && indent <= column
        {
            self.runs_on = None;
        }
        if let Some((job, _)) = self.runs_on {
            self.found.jobs[job].runs_on.push(' ');
            self.found.jobs[job]
                .runs_on
                .push_str(&text.to_ascii_lowercase());
        }
        let line_start: usize = self.lines[index].start;
        let entry: Entry<'_> = parse_entry(&self.lines[index]);
        let steps_before: usize = self.found.steps.len();
        self.open_dashes(&entry.dashes, line_start);
        if let Some(anchor_name) = entry.anchor {
            if self.found.steps.len() > steps_before {
                self.anchors.record(
                    anchor_name,
                    AnchorTarget::Step {
                        index: steps_before,
                    },
                );
            } else {
                self.anchors.record(
                    anchor_name,
                    AnchorTarget::Block {
                        line: index,
                        column: entry.dashes.first().copied().unwrap_or(indent),
                    },
                );
            }
        }
        match &entry.content {
            Content::Key {
                ..
            } => return self.on_key(index, &entry),
            Content::OddKey {
                column,
            } if self.odd_key_matters(*column) => {
                return Err(refuse(
                    start,
                    "a quoted, anchored, aliased or tagged key; write a plain key",
                ));
            }
            Content::MergeKey {
                column,
                offset,
            } if self.odd_key_matters(*column) => {
                return Err(merge_key(start + offset));
            }
            Content::Alias {
                name,
                offset,
                ..
            } => {
                let target: AnchorTarget = self.anchors.resolve(name, start + offset)?.clone();
                if self.found.steps.len() > steps_before {
                    let current: usize = self.found.steps.len().saturating_sub(1);
                    let job: Option<usize> = self.found.steps[current].job;
                    match target {
                        AnchorTarget::Step {
                            index: source,
                        } => {
                            let source_step: Step = self.found.steps[source].clone();
                            self.found.steps[current] = Step {
                                anchor: source_step.anchor,
                                job,
                                body: source_step.body,
                                shell: source_step.shell,
                            };
                        }
                        AnchorTarget::Block {
                            ..
                        } => {}
                        _ => {
                            return Err(refuse(
                                start + offset,
                                "a step written as something other than a block mapping",
                            ));
                        }
                    }
                }
                return Ok(index + 1);
            }
            Content::Scalar if !entry.dashes.is_empty() && self.in_steps_list() => {
                return Err(refuse(
                    start,
                    "a step written as something other than a block mapping",
                ));
            }
            _ => return Ok(index + 1),
        }
    }

    /// What:
    ///  Whether the open keys end in a `steps` sequence item.
    /// Why:
    ///  Only a scalar inside that list is refused as a step that is not a block mapping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function inStepsList(): boolean;
    /// ```
    pub(crate) fn in_steps_list(&self) -> bool {
        return matches!(
            self.path().as_slice(),
            ["jobs", _, "steps", "#"] | ["runs", "steps", "#"]
        );
    }
}
