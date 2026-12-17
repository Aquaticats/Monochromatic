//! What:
//!  The structural walk that finds every step's `run:` and `shell:` in a workflow or composite action.
//! Why:
//!  A regular expression on `run:` would also hit `defaults.run` and an action input named `run`,
//!  so the walk tracks the key path by indentation and reads a `run:` only where a step's key sits.
//!  Forms it cannot place are refused,
//!  so the rules never pass a step they could not read.
//!  The keys and sequence items that stay open between lines are kept in `workflow_walk_frames`,
//!  which this file asks instead of moving that stack itself.
//!  Anchors and aliases are resolved through `workflow_anchors`,
//!  because GitHub reads them in workflow and action files and refuses a merge key or an alias with no earlier anchor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function walk(text: string): Workflow; // throws WalkError
//! ```

/// Import the anchor table, its targets and its refusals.
use crate::workflow_anchors::{
    AnchorTarget,
    Anchors,
    block_byte_range,
    block_text,
    merge_key,
};
/// Import the line reader and its node-property token readers.
use crate::workflow_lines::{
    Content,
    Entry,
    Line,
    alias_token,
    anchor_property,
    parse_entry,
    read_lines,
    without_comment,
};
/// Import the records the walk fills in.
use crate::workflow_model::{
    Job,
    RunBody,
    Step,
    WalkError,
    Workflow,
};
/// Import the value readers.
use crate::workflow_run::{
    capture_run,
    capture_shell,
    shell_from_text,
};
/// Import the key-path classification.
use crate::workflow_shape::{
    Shape,
    shape,
};
/// Import the open keys and the state that one walk keeps.
use crate::workflow_walk_frames::{
    Frame,
    Walker,
};

/// Build a refusal at a workflow byte offset.
fn refuse(
    offset: usize,
    message: &str,
) -> WalkError {
    return WalkError {
        offset,
        message: String::from(message),
    };
}

/// Reading one line.
impl Walker<'_> {
    /// Skip the lines a value continues over,
    ///  and return the index of the next line to read.
    fn skip_value(
        &self,
        index: usize,
        column: usize,
        value: &str,
    ) -> usize {
        let visible: &str = without_comment(value);
        let mut next: usize = index + 1;
        if visible.is_empty() {
            return next;
        }
        let first: u8 = visible.as_bytes()[0];
        if first == b'[' || first == b'{' {
            let mut depth: i64 = 0;
            let mut cursor: usize = index;
            let mut text: &str = visible;
            loop {
                for byte in text.bytes() {
                    if byte == b'[' || byte == b'{' {
                        depth += 1;
                    } else if byte == b']' || byte == b'}' {
                        depth -= 1;
                    }
                }
                if depth <= 0 || cursor + 1 >= self.lines.len() {
                    break;
                }
                cursor += 1;
                text = self.lines[cursor].text;
            }
            return cursor + 1;
        }
        // Block scalars, multi-line plain scalars and multi-line quoted scalars all continue
        // over lines indented deeper than the key.
        while next < self.lines.len() {
            let line: &Line<'_> = &self.lines[next];
            if !line.is_skippable() && line.indent <= column {
                break;
            }
            next += 1;
        }
        return next;
    }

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
    fn on_alias(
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
                    ["jobs", _, "steps"] => {
                        Some(Some(self.found.jobs.len().saturating_sub(1)))
                    }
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
                let clones: Vec<Step> = self
                    .found
                    .steps
                    .iter()
                    .filter(|step| return step.job == Some(source_index))
                    .map(|step| {
                        return Step {
                            anchor: step.anchor,
                            job: Some(new_index),
                            body: step.body.clone(),
                            shell: step.shell.clone(),
                        };
                    })
                    .collect::<Vec<Step>>();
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

    /// Handle one `key: value` line at a classified path.
    fn on_key(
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

    /// Read the line at `index` and return the index of the next line to read.
    fn step(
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
                let target: AnchorTarget = self
                    .anchors
                    .resolve(name, start + offset)?
                    .clone();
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

    /// Whether the open keys end in a `steps` sequence item.
    fn in_steps_list(&self) -> bool {
        return matches!(
            self.path().as_slice(),
            ["jobs", _, "steps", "#"] | ["runs", "steps", "#"]
        );
    }
}

/// What:
///  Walk a workflow or composite action and collect its steps.
/// Why:
///  One pass over the lines;
///  the result lists every step with its script,
///  its own shell and the default shells above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(text: string): Workflow; // throws WalkError
/// ```
pub(crate) fn walk(text: &str) -> Result<Workflow, WalkError> {
    let mut walker: Walker<'_> = Walker {
        lines: read_lines(text)?,
        frames: Vec::new(),
        found: Workflow::default(),
        runs_on: None,
        content_seen: false,
        anchors: Anchors::new(),
    };
    let mut index: usize = 0;
    while index < walker.lines.len() {
        index = walker.step(index)?;
    }
    return Ok(walker.found);
}

/// Structure walk controls stay outside release artifacts.
#[cfg(test)]
#[path = "workflow_walk_tests.rs"]
mod tests;
