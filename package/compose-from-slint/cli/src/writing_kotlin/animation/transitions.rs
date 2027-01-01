//! Chooses the transition animation of a property changed by an element's states.
//!
//! What:
//! `transition_animations_for_property` collects matching named and catch-all transitions,
//! `transition_spec_expression` builds the selecting if-chain,
//! `state_machine_path` and `state_machine_state_path` name the state machine fields,
//! and `direction_condition` spells the in,
//! out and in-out condition of one entry.
//! Why:
//! Slint tests transitions in order and the first matching direction and state decides the animation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods and helper selecting transition animations
//! ```

/// What:
/// `use crate::checking_what_can_be_written::format_location;` formats a syntax span as `file:line`.
/// Why:
/// a transition that names an unknown state reports that state's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatLocation } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::format_location;

/// What:
/// `use i_slint_compiler::diagnostics::Spanned;` brings `to_source_location` for transition nodes.
/// Why:
/// a refusal for a transition naming an unknown state points at its written line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `use i_slint_compiler::object_tree::{ElementRc, TransitionDirection};` imports element cells and transition directions.
/// Why:
/// a transition entry is matched by its target element and its direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc, TransitionDirection } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::{
    ElementRc,
    TransitionDirection,
};

/// What:
/// `use std::collections::HashMap;` imports the hash map type.
/// Why:
/// transition state ids are looked up by their written state name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, keyed by state name.
/// ```
use std::collections::HashMap;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// transition conditions and specs resolve state machine and animation fields through the context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports element address lookup.
/// Why:
/// transition entries are matched to the element whose property changes by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// transition selection is a method on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../writer_state';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `impl Writer` here selects transition animations and names an element's state machine fields.
/// Why:
/// a property changed by states binds with the first transition whose state and direction match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting transition specs and state machine paths
/// ```
impl Writer {
    /// What:
    /// `fn transition_animations_for_property(element, name, base_animated)` collects transition entries.
    /// Why:
    /// a property changed by states animates with the first transition whose state and direction match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transitionAnimationsForProperty(element, name, baseAnimated): Array<[string, ElementRc]> | undefined { ... }
    /// ```
    pub(crate) fn transition_animations_for_property(
        &mut self,
        element: &ElementRc,
        name: &str,
        base_animated: bool,
    ) -> Option<Vec<(String, ElementRc)>> {
        let transitions = element.borrow().transitions.clone();
        if transitions.is_empty() {
            return None;
        }
        // Map each state name to its one-based number.
        let states = element.borrow().states.clone();
        let mut state_ids: HashMap<String, i32> = HashMap::new();
        for (index, state) in states.iter().enumerate() {
            state_ids.insert(state.id.to_string(), (index + 1) as i32);
        }
        // Named transition animations come first in source order.
        let mut entries: Vec<(i32, TransitionDirection, bool, ElementRc)> = Vec::new();
        for transition in &transitions {
            let state_id = match state_ids.get(&transition.state_id.to_string()) {
                Some(id) => *id,
                None => {
                    let location = format_location(&transition.node.to_source_location());
                    self.refusals.push(format!(
                        "{location}: transition names unknown state `{}`",
                        transition.state_id
                    ));
                    continue;
                }
            };
            for (reference, span, animation) in &transition.property_animations {
                if element_ptr(&reference.element()) != element_ptr(element)
                    || reference.name().as_str() != name
                {
                    continue;
                }
                let _ = span;
                entries.push((state_id, transition.direction, false, animation.clone()));
            }
        }
        // Catch-all transitions are appended after named transitions and skip already covered pairs.
        for transition in &transitions {
            let Some((_span, animation)) = &transition.catch_all_property_animation else {
                continue;
            };
            let state_id = match state_ids.get(&transition.state_id.to_string()) {
                Some(id) => *id,
                None => {
                    continue;
                }
            };
            // A catch-all only applies to properties changed by that state.
            let state_index = (state_id - 1) as usize;
            let changes_property = states.get(state_index).is_some_and(|state| {
                return state
                    .property_changes
                    .iter()
                    .any(|(reference, _expression, _node)| {
                        return element_ptr(&reference.element()) == element_ptr(element)
                            && reference.name().as_str() == name;
                    });
            });
            if !changes_property || base_animated {
                continue;
            }
            let covered =
                entries
                    .iter()
                    .any(|(entry_state, entry_direction, _catch_all, _animation)| {
                        return *entry_state == state_id
                            && (*entry_direction == transition.direction
                                || *entry_direction == TransitionDirection::InOut);
                    });
            if !covered {
                entries.push((state_id, transition.direction, true, animation.clone()));
            }
        }
        if entries.is_empty() {
            return None;
        }
        return Some(
            entries
                .into_iter()
                .map(|(state_id, direction, _catch_all, animation)| {
                    return (direction_condition(state_id, direction), animation);
                })
                .collect(),
        );
    }

    /// What:
    /// `fn transition_spec_expression(element, entries, ctx)` builds the if-chain selecting one spec.
    /// Why:
    /// Slint tests transitions in order and the first matching direction and state decides the animation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transitionSpecExpression(element, entries, ctx): string { ... }
    /// ```
    pub(crate) fn transition_spec_expression(
        &mut self,
        element: &ElementRc,
        entries: &[(String, ElementRc)],
        ctx: &ComponentCtx,
    ) -> String {
        // Read the state machine path once for all conditions.
        let machine = self.state_machine_path(element, ctx);
        let mut expression = "SlintAnimationSpec()".to_string();
        for (condition, animation) in entries.iter().rev() {
            let condition_text = condition.replace("{machine}", &machine);
            let spec = self.animation_spec_expression(animation, ctx);
            expression = format!("(if ({condition_text}) {spec} else {expression})");
        }
        return expression;
    }

    /// What:
    /// `pub(crate) fn state_machine_path(element, ctx)` writes the Kotlin path to an element's state machine.
    /// Why:
    /// transition specs read the current and previous state from the machine initialized on that element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateMachinePath(element, ctx): string { return `SlintStateMachineOf(${prefix}stateInfo)`; }
    /// ```
    pub(crate) fn state_machine_path(
        &mut self,
        element: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Resolve the element's field path in the current scope.
        match self.resolved_element_prefix(element, ctx) {
            Some((prefix, _is_root)) => {
                return format!("SlintStateMachineOf({prefix}stateInfo)");
            }
            None => {
                self.refuse(
                    "a state element outside this component can't be written as Compose yet"
                        .to_string(),
                );
                return "SlintStateMachine()".to_string();
            }
        }
    }

    /// What:
    /// `pub(crate) fn state_machine_state_path(element, ctx)` writes the raw `stateInfo` field path.
    /// Why:
    /// the state class init assigns the new machine to that field before bindings read it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateMachineStatePath(element, ctx): string { return `${prefix}stateInfo`; }
    /// ```
    pub(crate) fn state_machine_state_path(
        &mut self,
        element: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        match self.resolved_element_prefix(element, ctx) {
            Some((prefix, _is_root)) => return format!("{prefix}stateInfo"),
            None => return "stateInfo".to_string(),
        }
    }
}

/// What:
/// `fn direction_condition(state_id, direction)` builds the condition text for one transition entry.
/// Why:
/// an in transition matches the current state,
/// an out transition the previous one and in-out either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directionCondition(stateId: number, direction: TransitionDirection): string { ... }
/// ```
fn direction_condition(
    state_id: i32,
    direction: TransitionDirection,
) -> String {
    // The runtime state machine is substituted into `{machine}` when the chain is built.
    return match direction {
        TransitionDirection::In => format!("({{machine}}.currentState == {state_id})"),
        TransitionDirection::Out => format!("({{machine}}.previousState == {state_id})"),
        TransitionDirection::InOut => {
            format!(
                "(({{machine}}.currentState == {state_id}) || ({{machine}}.previousState == {state_id}))"
            )
        }
    };
}
