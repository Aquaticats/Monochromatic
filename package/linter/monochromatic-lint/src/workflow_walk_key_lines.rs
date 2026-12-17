//! What:
//!  Handling one `key: value` line at its classified path in a workflow or composite action.
//! Why:
//!  The walk decides from the open keys whether a line starts a job,
//!  sets a runner or shell,
//!  carries a step's script,
//!  or only opens another block,
//!  and records anchors for the values it reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function onKey(index: number, entry: Entry): number;
//! ```

/// Import the anchor table's target records.
use crate::workflow_anchors::AnchorTarget;
/// Import the line reader's records and token readers.
use crate::workflow_lines::{
    Content,
    Entry,
    alias_token,
    anchor_property,
    without_comment,
};
/// Import the records the walk fills in.
use crate::workflow_model::{
    Job,
    WalkError,
};
/// Import the run and shell value readers.
use crate::workflow_run::{
    capture_run,
    capture_shell,
};
/// Import the key-path classification.
use crate::workflow_shape::{
    Shape,
    shape,
};
/// Import the open frame record and the walk state.
use crate::workflow_walk_frames::{
    Frame,
    Walker,
};
/// Import the refusal constructor at a workflow byte offset.
use crate::workflow_walk::refuse;

/// Key-line handling of one walk.
impl Walker<'_> {
    /// What:
    ///  Handle one `key: value` line at a classified path.
    /// Why:
    ///  The open keys decide which shape the value has,
    ///  and the shape decides whether the value is a script,
    ///  a shell,
    ///  a runner or only a block header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function onKey(index: number, entry: Entry): number;
    /// ```
    pub(crate) fn on_key(
        &mut self,
        index: usize,
        entry: &Entry<'_>,
    ) -> Result<usize, WalkError> {
        let Content::Key {
            name,
            column,
            value,
            value_offset,
        } = &entry.content
        else {
            return Ok(index + 1);
        };
        let line_start: usize = self.lines[index].text_start();
        self.close_from(*column);
        self.frames.push(Frame {
            indent: *column,
            name: String::from(*name),
        });
        let kind: Shape = shape(&self.path());
        let mut adjusted_offset: usize = *value_offset;
        let mut remainder: &str = value;
        let mut anchor_name: Option<&str> = None;
        if let Some((found_name, rest, taken)) = anchor_property(value) {
            anchor_name = Some(found_name);
            adjusted_offset += taken;
            remainder = rest;
        }
        let visible: &str = without_comment(remainder);
        let value_at: usize = line_start + adjusted_offset;
        if let Some(found_alias) = alias_token(visible) {
            return self.on_alias(index, found_alias, value_at, kind, *column, name);
        }
        match kind {
            Shape::Structure | Shape::Job => {
                if !visible.is_empty() {
                    return Err(refuse(
                        value_at,
                        "this key must be written as a block with its content on the following lines",
                    ));
                }
                if matches!(kind, Shape::Job) {
                    self.found.jobs.push(Job::default());
                    if let Some(found_name) = anchor_name {
                        let job_index: usize = self.found.jobs.len().saturating_sub(1);
                        self.anchors.record(
                            found_name,
                            AnchorTarget::Job {
                                index: job_index,
                            },
                        );
                    }
                } else if let Some(found_name) = anchor_name {
                    self.anchors.record(
                        found_name,
                        AnchorTarget::Block {
                            line: index,
                            column: *column,
                        },
                    );
                }
                return Ok(index + 1);
            }
            Shape::RunsOn => {
                let job: usize = self.found.jobs.len().saturating_sub(1);
                if let Some(found_name) = anchor_name {
                    if visible.is_empty() {
                        self.anchors.record(
                            found_name,
                            AnchorTarget::Block {
                                line: index,
                                column: *column,
                            },
                        );
                    } else {
                        self.anchors.record(
                            found_name,
                            AnchorTarget::Scalar {
                                text: String::from(visible),
                                offset: value_at,
                            },
                        );
                    }
                }
                self.found.jobs[job].runs_on = visible.to_ascii_lowercase();
                self.runs_on = Some((job, *column));
                return Ok(index + 1);
            }
            Shape::DefaultShell => {
                let shell = capture_shell(&self.lines[index], remainder, adjusted_offset)?;
                if let Some(found_name) = anchor_name {
                    self.anchors
                        .record(found_name, AnchorTarget::Shell(shell.clone()));
                }
                match self.frames.len() {
                    3 => self.found.shell = Some(shell),
                    _ => {
                        let job: usize = self.found.jobs.len().saturating_sub(1);
                        self.found.jobs[job].shell = Some(shell);
                    }
                }
                return Ok(index + 1);
            }
            Shape::StepKey if *name == "run" => {
                let (body, next) =
                    capture_run(&self.lines, index, *column, remainder, adjusted_offset)?;
                if let Some(found_name) = anchor_name {
                    self.anchors
                        .record(found_name, AnchorTarget::Run(body.clone()));
                }
                if let Some(step) = self.found.steps.last_mut() {
                    step.body = Some(body);
                }
                return Ok(next);
            }
            Shape::StepKey if *name == "shell" => {
                let shell = capture_shell(&self.lines[index], remainder, adjusted_offset)?;
                if let Some(found_name) = anchor_name {
                    self.anchors
                        .record(found_name, AnchorTarget::Shell(shell.clone()));
                }
                if let Some(step) = self.found.steps.last_mut() {
                    step.shell = Some(shell);
                }
                return Ok(index + 1);
            }
            Shape::StepKey | Shape::Other => {
                if let Some(found_name) = anchor_name {
                    if visible.is_empty() {
                        self.anchors.record(
                            found_name,
                            AnchorTarget::Block {
                                line: index,
                                column: *column,
                            },
                        );
                        return Ok(index + 1);
                    }
                    self.anchors.record(
                        found_name,
                        AnchorTarget::Scalar {
                            text: String::from(visible),
                            offset: value_at,
                        },
                    );
                }
                return Ok(self.skip_value(index, *column, value));
            }
        }
    }
}
