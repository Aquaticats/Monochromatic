//! What:
//!  Whether one re-export statement's path stays inside the inline module bodies
//!  of the file that writes it,
//!  from the entries the file's `use` tree writes and the shape of its code.
//! Why:
//!  Such a path names no other file and cannot be moved out without changing
//!  what a build for another platform publishes,
//!  so round 6 counts it only when the walk is not certain at every step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts
//! ```

/// Import the existing use-tree reader for one re-export statement.
use crate::crate_loop_use_declaration::use_tree_at;
/// Import the module shape record and its declarations.
use crate::split_module_exports_inline_modules_in_a_text::ModuleShape;

/// One entry's path asked against the inline bodies of one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StaysInsideInput = { segments: readonly string[]; glob: boolean; enclosing: number; shape: ModuleShape };
/// ```
pub struct InlineBodyPath<'a> {
    /// The entry's segments,
    /// with an optional leading `self` already dropped.
    pub segments: &'a [String],
    /// Whether the entry is a glob of the module its segments name.
    pub glob: bool,
    /// The bracket the statement stands in,
    /// or -1 at the file's top level.
    pub enclosing: isize,
    /// The declarations and macro bodies of the file's code.
    pub shape: &'a ModuleShape,
}

/// One re-export statement read from a file that has comments and literals
/// already blanked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReExportPathInput = { code: string; at: number; enclosing: number; shape: ModuleShape };
/// ```
pub struct ReExportPath<'a> {
    /// The file's blanked code.
    pub code: &'a str,
    /// The place just after the statement's `use`,
    /// where its use tree begins.
    pub at: usize,
    /// The bracket the statement stands in,
    /// or -1 at the file's top level.
    pub enclosing: isize,
    /// The declarations and macro bodies of the file's code.
    pub shape: &'a ModuleShape,
}

// The one body a name declares in one body,
// when the name declares exactly one body and no file module.
fn the_one_body_of(
    name: &str,
    body: isize,
    shape: &ModuleShape,
) -> Option<isize> {
    let mut matching: usize = 0;
    let mut opened: isize = -1;
    for declaration in &shape.declarations {
        if declaration.enclosing != body || declaration.name != name {
            continue;
        }
        if declaration.names_a_file {
            return None;
        }
        matching += 1;
        opened = declaration.body;
    }
    if matching != 1 {
        return None;
    }
    if opened < 0 {
        return None;
    }
    return Some(opened);
}

// Whether one body holds a `macro_rules!` body whose text is unknown here.
fn holds_a_macro(
    body: isize,
    shape: &ModuleShape,
) -> bool {
    return shape.macro_held_by.contains(&body);
}

/// Whether one entry's path is certain to stay inside the inline module
/// bodies of the file it is written in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// staysInsideAnInlineBody({ segments, glob, enclosing, shape });
/// ```
pub fn stays_inside_an_inline_body(input: InlineBodyPath<'_>) -> bool {
    let segments: &[String] = input.segments;
    if segments.is_empty() {
        return false;
    }
    let body_names: &[String] = if input.glob {
        segments
    } else {
        &segments[..segments.len() - 1]
    };
    let mut walked_body: isize = input.enclosing;
    for name in body_names {
        let Some(next_body) = the_one_body_of(name, walked_body, input.shape) else {
            return false;
        };
        walked_body = next_body;
    }
    if input.glob {
        let declares_no_file: bool = !input.shape.declarations.iter().any(|declaration| {
            return declaration.enclosing == walked_body && declaration.names_a_file;
        });
        let publishes_no_import: bool =
            !input.shape.published_imports_held_by.contains(&walked_body);
        let holds_no_macro: bool = !holds_a_macro(walked_body, input.shape);
        if !declares_no_file {
            return false;
        }
        if !publishes_no_import {
            return false;
        }
        return holds_no_macro;
    }
    let Some(last) = segments.last() else {
        return false;
    };
    let mut items_of_the_name: usize = 0;
    for item in &input.shape.items {
        if item.enclosing == walked_body && item.name == *last {
            items_of_the_name += 1;
        }
    }
    let mut modules_of_the_name: usize = 0;
    let mut names_a_file: bool = false;
    for declaration in &input.shape.declarations {
        if declaration.enclosing != walked_body || declaration.name != *last {
            continue;
        }
        modules_of_the_name += 1;
        if declaration.names_a_file {
            names_a_file = true;
        }
    }
    if items_of_the_name + modules_of_the_name != 1 {
        return false;
    }
    if names_a_file {
        return false;
    }
    let publishes_no_import: bool = !input.shape.published_imports_held_by.contains(&walked_body);
    let holds_no_macro: bool = !holds_a_macro(walked_body, input.shape);
    if !publishes_no_import {
        return false;
    }
    return holds_no_macro;
}

/// Whether one re-export statement's path stays inside the inline module
/// bodies of the file that writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reExportsANameOfAnInlineModule({ code, at, enclosing, shape });
/// ```
pub fn re_exports_a_name_of_an_inline_module(input: ReExportPath<'_>) -> bool {
    let tree = use_tree_at(input.code, input.at, &[], 0);
    if tree.entries.is_empty() {
        return false;
    }
    for entry in &tree.entries {
        let first = entry.segments.first();
        let names_crate_or_super: bool =
            first.is_some_and(|segment| return segment == "crate" || segment == "super");
        if names_crate_or_super {
            return false;
        }
        let names_self: bool = first.is_some_and(|segment| return segment == "self");
        let segments: &[String] = if names_self {
            &entry.segments[1..]
        } else {
            &entry.segments
        };
        let stays: bool = stays_inside_an_inline_body(InlineBodyPath {
            segments,
            glob: entry.glob,
            enclosing: input.enclosing,
            shape: input.shape,
        });
        if !stays {
            return false;
        }
    }
    return true;
}
