//! Marks the element states that record their place in the window.
//!
//! What:
//! `emit_absolute_position_readers` writes the mark into a state class's init.
//! Why:
//! recording a place costs work at every layout pass,
//! so only an element whose place is read does it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer emitting one flag per element that is read
//! ```

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// the marks are written for the fields of one scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports the element cell address helper.
/// Why:
/// the elements whose place is read are kept by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// it holds the set of elements whose place is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../writer_state';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use std::fmt::Write;` lets `writeln!` append to a `String`.
/// Why:
/// the Kotlin text is collected in one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string grows with `+=`, so there is nothing to import.
/// ```
use std::fmt::Write;

/// The mark for the states that record their window place.
impl Writer {
    /// What:
    /// `emit_absolute_position_readers(ctx, scope_index, out, indent)` marks the states that record their window place.
    /// Why:
    /// only an element whose written code reads or watches `absolute-position` needs its place on every layout pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitAbsolutePositionReaders(ctx, scopeIndex, out, indent): void { ... }
    /// ```
    pub(crate) fn emit_absolute_position_readers(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        for field in &ctx.scopes[scope_index].fields {
            // Leave elements no written expression reads at their default zero place.
            if !self
                .absolute_position_readers
                .contains(&element_ptr(&field.element))
            {
                continue;
            }
            // The state path whose flag the layout modifier reads.
            let prefix = if field.is_root {
                String::new()
            } else {
                format!("{}.", field.field)
            };
            writeln!(out, "{indent}{prefix}tracksAbsolutePosition = true")
                .expect("writing into a String cannot fail");
        }
    }
}
