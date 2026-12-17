//! What:
//!  Reading an alias where a key's value stands and copying what its anchor holds.
//! Why:
//!  An alias stands for what an earlier anchor labels,
//!  so the walk must resolve it to the same block,
//!  job,
//!  shell,
//!  script or runner,
//!  and refuse an alias whose anchor is missing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function onAlias(index: number, alias: string, at: number, kind: Shape, column: number, name: string): number;
//! ```

/// Import the anchor table's target records,
///  block extent readers and text readers.
use crate::workflow_anchors::{
    AnchorTarget,
    block_byte_range,
    block_text,
};
/// Import the records the walk fills in.
use crate::workflow_model::{
    Job,
    RunBody,
    Step,
    WalkError,
};
/// Import the shell text reader for an anchored scalar.
use crate::workflow_run::shell_from_text;
/// Import the key-path classification.
use crate::workflow_shape::Shape;
/// Import the walk state whose line is being read.
use crate::workflow_walk_frames::Walker;
/// Import the refusal constructor at a workflow byte offset.
use crate::workflow_walk::refuse;

/// Alias handling of one walk.
impl Walker<'_> {
    /// What:
    ///  Read an alias in place of a key's value.
    /// Why:
    ///  An alias stands for what its anchor holds,
    ///  and an alias with no earlier anchor is refused in words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function onAlias(index: number, alias: string, at: number, kind: Shape, column: number, name: string): number;
    /// ```
    pub(crate) fn on_alias(
        &mut self,
        index: usize,
        name: &str,
        value_at: usize,
        kind: Shape,
        column: usize,
        key: &str,
    ) -> Result<usize, WalkError> {
        let target: AnchorTarget = self.anchors.resolve(name, value_at)?.clone();
        match kind {
            Shape::Structure => {
                let owner: Option<Option<usize>> = match self.path().as_slice() {
                    ["jobs", _, "steps"] => Some(Some(self.found.jobs.len().saturating_sub(1))),
                    ["runs", "steps"] => Some(None),
                    _ => None,
                };
                let AnchorTarget::Block {
                    line,
                    column: anchor_column,
                } = target
                else {
                    return Err(refuse(
                        value_at,
                        "this key must be written as a block with its content on the following lines",
                    ));
                };
                if let Some(job) = owner {
                    let (start, stop): (usize, usize) =
                        block_byte_range(&self.lines, line, anchor_column);
                    let mut seen: Vec<usize> = Vec::new();
                    let mut clones: Vec<Step> = Vec::new();
                    for step in &self.found.steps {
                        if step.anchor < start || step.anchor >= stop || seen.contains(&step.anchor)
                        {
                            continue;
                        }
                        seen.push(step.anchor);
                        clones.push(Step {
                            anchor: step.anchor,
                            job,
                            body: step.body.clone(),
                            shell: step.shell.clone(),
                        });
                    }
                    self.found.steps.extend(clones);
                }
                return Ok(index + 1);
            }
            Shape::Job => {
                let AnchorTarget::Job {
                    index: source_index,
                } = target
                else {
                    self.found.jobs.push(Job::default());
                    return Ok(index + 1);
                };
                let source: Job = self.found.jobs[source_index].clone();
                self.found.jobs.push(source);
                let new_index: usize = self.found.jobs.len().saturating_sub(1);
                let mut clones: Vec<Step> = Vec::new();
                for step in &self.found.steps {
                    if step.job != Some(source_index) {
                        continue;
                    }
                    clones.push(Step {
                        anchor: step.anchor,
                        job: Some(new_index),
                        body: step.body.clone(),
                        shell: step.shell.clone(),
                    });
                }
                self.found.steps.extend(clones);
                return Ok(index + 1);
            }
            Shape::RunsOn => {
                let job: usize = self.found.jobs.len().saturating_sub(1);
                let text: String = match target {
                    AnchorTarget::Scalar {
                        text,
                        ..
                    } => text.to_ascii_lowercase(),
                    AnchorTarget::Block {
                        line,
                        column: anchor_column,
                    } => block_text(&self.lines, line, anchor_column),
                    _ => {
                        return Err(refuse(
                            value_at,
                            "this runs-on value is a YAML form the reader cannot place",
                        ));
                    }
                };
                self.found.jobs[job].runs_on = text;
                self.runs_on = Some((job, column));
                return Ok(index + 1);
            }
            Shape::DefaultShell => {
                let shell = match target {
                    AnchorTarget::Shell(shell) => shell,
                    AnchorTarget::Scalar {
                        text,
                        offset,
                    } => shell_from_text(text.as_str(), offset)?,
                    _ => {
                        return Err(refuse(
                            value_at,
                            "this shell value is empty or a block, anchor, alias, tag or flow form; write the shell on the key's line",
                        ));
                    }
                };
                match self.frames.len() {
                    3 => self.found.shell = Some(shell),
                    _ => {
                        let job: usize = self.found.jobs.len().saturating_sub(1);
                        self.found.jobs[job].shell = Some(shell);
                    }
                }
                return Ok(index + 1);
            }
            Shape::StepKey if key == "run" => {
                let body: RunBody = match target {
                    AnchorTarget::Run(body) => body,
                    AnchorTarget::Scalar {
                        text,
                        offset,
                    } => {
                        let first: u8 = text.as_bytes().first().copied().unwrap_or(b' ');
                        if text.is_empty() || b">\"'&*![{%@`".contains(&first) {
                            return Err(refuse(
                                value_at,
                                "this run value is a folded, quoted, anchored, aliased, tagged or flow form; write `run: |` or an unquoted `run: command`",
                            ));
                        }
                        RunBody::Plain {
                            start: offset,
                            end: offset + text.len(),
                        }
                    }
                    _ => {
                        return Err(refuse(
                            value_at,
                            "this run value does not start on the key's line; write `run: |` or `run: command`",
                        ));
                    }
                };
                if let Some(step) = self.found.steps.last_mut() {
                    step.body = Some(body);
                }
                return Ok(index + 1);
            }
            Shape::StepKey if key == "shell" => {
                let shell = match target {
                    AnchorTarget::Shell(shell) => shell,
                    AnchorTarget::Scalar {
                        text,
                        offset,
                    } => shell_from_text(text.as_str(), offset)?,
                    _ => {
                        return Err(refuse(
                            value_at,
                            "this shell value is empty or a block, anchor, alias, tag or flow form; write the shell on the key's line",
                        ));
                    }
                };
                if let Some(step) = self.found.steps.last_mut() {
                    step.shell = Some(shell);
                }
                return Ok(index + 1);
            }
            Shape::StepKey | Shape::Other => return Ok(index + 1),
        }
    }
}
