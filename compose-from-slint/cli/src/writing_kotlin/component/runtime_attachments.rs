//! Writes the list and scroll runtime attachment lines of one scope.
//!
//! What:
//! `scope_attachments` joins the ListView and Flickable runtime lines,
//! `list_view_attachments` writes `rememberSlintListViewState` and attach calls,
//! and `flickable_attachments` writes the remembered scroll state and attach calls.
//! Why:
//! a ListView,
//! Flickable or ScrollView needs its live Compose state before any binding reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting runtime attachments
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose attachments are emitted per scope.
/// Why:
/// runtime attachment lines become part of the generated composable body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// attachment lines are written for the elements owned by one scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// each attachment's local variable name uses the PascalCase of its field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `impl Writer` here emits the remembered list and scroll runtime attachment lines of one scope.
/// Why:
/// every ListView and Flickable in a scope shares one remembered runtime attached before bindings read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting list and flickable attachments
/// ```
impl Writer {
    /// What:
    /// `scope_attachments(ctx, scope_index)` writes the list and scroll runtime lines of one scope.
    /// Why:
    /// a ListView,
    /// Flickable or ScrollView needs its live Compose state before any binding in the scope reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    ///   return [listViewAttachments(ctx, scopeIndex), flickableAttachments(ctx, scopeIndex)].filter(Boolean).join('\n');
    /// }
    /// ```
    pub(crate) fn scope_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // Both runtimes are remembered once, and an empty set contributes no line.
        let mut lines: Vec<String> = Vec::new();
        let list_lines = self.list_view_attachments(ctx, scope_index);
        if !list_lines.is_empty() {
            lines.push(list_lines);
        }
        let flickable_lines = self.flickable_attachments(ctx, scope_index);
        if !flickable_lines.is_empty() {
            lines.push(flickable_lines);
        }
        return lines.join("\n");
    }

    /// What:
    /// `list_view_attachments(ctx, scope_index)` writes the `rememberSlintListViewState` and `attach` lines of one scope.
    /// Why:
    /// a listed element needs its live Compose list state before any binding in the scope reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listViewAttachments(ctx: ComponentCtx, scopeIndex: number): string {
    ///   return ctx.scopes[scopeIndex].fields.filter(isListView).map(f => `val s = rememberSlintListViewState()\nstate.${f.field}.attach(s)`).join('\n');
    /// }
    /// ```
    pub(crate) fn list_view_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // One pair of lines per ListView element owned by this scope.
        let mut lines: Vec<String> = Vec::new();
        for field in &ctx.scopes[scope_index].fields {
            if crate::checking_what_can_be_written::list_view_delegate(&field.element.borrow())
                .is_none()
            {
                continue;
            }
            // The local variable and state path of a named field or the scope's root element.
            let (variable, target) = if field.field.is_empty() {
                ("listStateRoot".to_string(), "state".to_string())
            } else {
                (
                    format!("listState{}", names::pascal(&field.field)),
                    format!("state.{}", field.field),
                )
            };
            lines.push(format!("val {variable} = rememberSlintListViewState()"));
            lines.push(format!("{target}.attach({variable})"));
        }
        return lines.join("\n");
    }

    /// What:
    /// `flickable_attachments(ctx, scope_index)` writes the remembered scroll runtime and attach lines of one scope.
    /// Why:
    /// a Flickable or ScrollView element needs its live Compose scroll state before any binding or child reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flickableAttachments(ctx, scopeIndex): string {
    ///   return ctx.scopes[scopeIndex].fields.filter(isFlickable).map(f => `val s = rememberSlintFlickableState()\nstate.${f.field}.attach(s)`).join('\n');
    /// }
    /// ```
    pub(crate) fn flickable_attachments(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
    ) -> String {
        // One pair of lines per Flickable or ScrollView element owned by this scope.
        let mut lines: Vec<String> = Vec::new();
        for field in &ctx.scopes[scope_index].fields {
            // Only the scroll element states need a remembered runtime.
            if field.state_class != "FlickableElementState"
                && field.state_class != "ScrollViewElementState"
            {
                continue;
            }
            // The local variable and state path of a named field or the scope's root element.
            let (variable, target) = if field.field.is_empty() {
                ("flickableStateRoot".to_string(), "state".to_string())
            } else {
                (
                    format!("flickableState{}", names::pascal(&field.field)),
                    format!("state.{}", field.field),
                )
            };
            lines.push(format!("val {variable} = rememberSlintFlickableState()"));
            lines.push(format!("{target}.attach({variable})"));
        }
        return lines.join("\n");
    }
}
