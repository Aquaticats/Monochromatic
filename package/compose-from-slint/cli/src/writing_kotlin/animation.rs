//! Writes Slint animations,
//! state selections and state transitions as Kotlin bindings.
//!
//! What:
//! it evaluates each `animate` block's duration,
//! delay,
//! easing,
//! iteration count,
//! direction and enabled expressions,
//! builds the state-selection expression from `states` conditions and chooses a transition's
//! animation by direction and selected state.
//! Why:
//! a property with an animation or state override still becomes one `Prop` binding,
//! and the runtime support receives the evaluated animation settings and the selected state at each change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer that emit animation specs and state-dependent bindings
//! ```

/// What:
/// `use crate::checking_what_can_be_written::{...};` imports refusal-location helpers.
/// Why:
/// every unsupported state or transition shape names the `.slint` file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatLocation, locationOfBinding, locationOfElement } from './checkingWhatCanBeWritten';
/// ```
use crate::checking_what_can_be_written::{
    format_location,
    location_of_binding,
    location_of_element,
};

/// What:
/// `use i_slint_compiler::diagnostics::Spanned;` brings `to_source_location` for syntax nodes.
/// Why:
/// a refusal for a transition or state change points at the written transition or property change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `use i_slint_compiler::element_type::PropertyLookupMode;` imports the lookup mode for internal property names.
/// Why:
/// a state-only property has no source binding,
/// so its default value comes from its declared or builtin type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PropertyLookupMode } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::PropertyLookupMode;

/// What:
/// `use i_slint_compiler::expression_tree::BindingExpression;` imports one written binding.
/// Why:
/// an animation block is stored on the binding it animates,
/// and its settings are bindings of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingExpression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::BindingExpression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's type enum.
/// Why:
/// the type decides a state-only property's default value and whether its animation can be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::{ElementRc, PropertyAnimation, TransitionDirection};`
/// imports element,
/// animation and transition records.
/// Why:
/// states and transitions are stored on the element that writes them,
/// and animation blocks on bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc, PropertyAnimation, TransitionDirection } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::{
    ElementRc,
    PropertyAnimation,
    TransitionDirection,
};

/// What:
/// `use std::collections::HashMap;` imports the map from state names to state numbers.
/// Why:
/// transitions name their state in source text while the runtime compares numeric state ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, hashed for state ids.
/// ```
use std::collections::HashMap;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for appending generated Kotlin lines.
/// Why:
/// one binding emits one line into the component state class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// animation and state expressions resolve property references with the same scope lookup as other bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::{Writer, element_ptr};` imports writer refusals and element address lookup.
/// Why:
/// state property changes are matched to the element they target by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, elementPtr } from './mod';
/// ```
use super::{
    Writer,
    element_ptr,
};

impl Writer {
    /// What:
    /// `pub(super) fn has_states_or_transitions(element)` says whether an element needs the state machinery.
    /// Why:
    /// only elements with `states` allocate a state machine or emit a selection binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasStatesOrTransitions(element: ElementRc): boolean { return element.states.length > 0 || element.transitions.length > 0; }
    /// ```
    pub(super) fn has_states_or_transitions(
        &self,
        element: &ElementRc,
    ) -> bool {
        // Read both lists under one borrow.
        let borrowed = element.borrow();
        return !borrowed.states.is_empty() || !borrowed.transitions.is_empty();
    }

    /// What:
    /// `pub(super) fn state_selection_expression(element, ctx)` writes the chosen state number.
    /// Why:
    /// Slint picks the first state whose `when` condition is true,
    /// numbering states from one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateSelectionExpression(element: ElementRc, ctx: ComponentCtx): string { ... }
    /// ```
    pub(super) fn state_selection_expression(
        &mut self,
        element: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Clone the states so expression rendering can borrow freely.
        let states = element.borrow().states.clone();
        // Walk states backwards so earlier states win with an if-chain.
        let mut expression = "0".to_string();
        for (index, state) in states.iter().enumerate().rev() {
            // A state without a `when` condition is never selected.
            let Some(condition) = state.condition.as_ref() else {
                continue;
            };
            // Render the condition in the current scope.
            let condition_text = self.ex(condition, ctx);
            // The state number is its declaration position starting at one.
            let state_id = index + 1;
            expression = format!("(if ({condition_text}) {state_id} else {expression})");
        }
        return expression;
    }

    /// What:
    /// `pub(super) fn refuse_foreign_state_changes(element)` reports state changes to another element.
    /// Why:
    /// this writer places a state override on the element that declares the state;
    /// a change to a child
    /// property would otherwise disappear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuseForeignStateChanges(element: ElementRc): void { ... }
    /// ```
    pub(super) fn refuse_foreign_state_changes(
        &mut self,
        element: &ElementRc,
    ) {
        // Read the states and their property change targets.
        let states = element.borrow().states.clone();
        for state in &states {
            for (reference, _expression, node) in &state.property_changes {
                // Same-element changes are written; anything else is refused at its written line.
                if element_ptr(&reference.element()) == element_ptr(element) {
                    continue;
                }
                let location = format_location(&node.to_source_location());
                self.refusals.push(format!(
                    "{location}: a state changing another element's property can't be written as Compose yet"
                ));
            }
        }
    }

    /// What:
    /// `pub(super) fn state_property_names(element)` lists properties the element's states override.
    /// Why:
    /// a state-only property needs a binding emitted even when the source wrote no base binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// statePropertyNames(element: ElementRc): string[] { ... }
    /// ```
    pub(super) fn state_property_names(
        &self,
        element: &ElementRc,
    ) -> Vec<String> {
        // Remember each changed property once, in first-seen order.
        let mut names: Vec<String> = Vec::new();
        let states = element.borrow().states.clone();
        for state in &states {
            for (reference, _expression, _node) in &state.property_changes {
                if element_ptr(&reference.element()) != element_ptr(element) {
                    continue;
                }
                let name = reference.name().to_string();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        return names;
    }

    /// What:
    /// `pub(super) fn emit_state_property_binding(...)` emits one binding that may have state overrides
    /// and an animation.
    /// Why:
    /// property overrides and animations combine into one `Prop.bind` or `Prop.bindAnimated` call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitStatePropertyBinding(out, indent, prefix, element, name, base, ctx, machinePath): void { ... }
    /// ```
    pub(super) fn emit_property_binding(
        &mut self,
        out: &mut String,
        indent: &str,
        prefix: &str,
        element: &ElementRc,
        name: &str,
        base_binding: Option<&BindingExpression>,
        ctx: &ComponentCtx,
    ) {
        // Set the refusal location to the base binding's line or the element's line.
        self.current_location = match base_binding {
            Some(binding) => location_of_binding(binding, &element.borrow()),
            None => location_of_element(&element.borrow()),
        };
        // An animation block without a written expression leaves an Invalid placeholder meaning "animate the property's
        // own default or live value", not a missing expression.
        let animation_only = base_binding.is_some_and(|binding| {
            return binding.animation.is_some()
                && matches!(
                    binding.value_expression(),
                    i_slint_compiler::expression_tree::Expression::Invalid
                );
        });
        // Build the Kotlin expression, wrapping it with state overrides when any state changes this property.
        let state_names = self.state_property_names(element);
        let value_expression = if state_names
            .iter()
            .any(|state_name| return state_name == name)
        {
            self.state_overridden_expression(element, name, base_binding, ctx)
        } else if animation_only {
            self.default_property_expression(element, name)
        } else {
            match base_binding {
                Some(binding) => self.ex(&binding.expression, ctx),
                None => self.default_property_expression(element, name),
            }
        };
        // A property type outside the runtime's interpolation set cannot be animated.
        let property_type = element
            .borrow()
            .lookup_property(name, PropertyLookupMode::InternalName)
            .property_type;
        let animatable = is_animatable_type(&property_type);
        // Static animation written on the base binding.
        let static_animation = match base_binding
            .and_then(|binding| return binding.animation.as_ref())
        {
            Some(PropertyAnimation::Static(animation)) => Some(animation.clone()),
            Some(PropertyAnimation::Transition {
                ..
            }) => {
                self.refuse(
                    "a transition stored on a binding can't be written as Compose yet".to_string(),
                );
                None
            }
            None => None,
        };
        // Transition animations selected by the selected and previous state.
        let transitions = self.transition_animations_for_property(
            element,
            name,
            base_binding.is_some_and(|binding| return binding.animation.is_some()),
        );
        // A percent width or height binds the cell's percent field instead of a fixed length.
        let is_percent =
            base_binding.is_some_and(|binding| return binding.expression.ty() == Type::Percent);
        let property_field = match name {
            "width" if is_percent => "widthPercent".to_string(),
            "height" if is_percent => "heightPercent".to_string(),
            _ => super::names::property_field(name),
        };
        let target = format!("{prefix}{property_field}");
        // A transition and a static animation on one property are refused by Slint too.
        if static_animation.is_some()
            && transitions
                .as_ref()
                .is_some_and(|entries| return !entries.is_empty())
        {
            self.refuse(format!(
                "property `{name}` cannot have both a transition and an animation"
            ));
        }
        // A Flickable's live offsets and sizes are not plain Prop fields, so their animation form differs.
        let live_flickable = is_live_flickable_property(element, name);
        // A ListView's live offsets are list projections, which this piece does not animate.
        let live_list_view = is_live_list_view_property(element, name);
        // Emit an animated binding when either animation source exists.
        if let Some(selected_transitions) = transitions.filter(|entries| return !entries.is_empty())
        {
            if live_flickable || live_list_view {
                self.refuse(format!(
                    "animating `{name}` of a Flickable or list by a state transition can't be written as Compose yet"
                ));
                return;
            }
            if !animatable {
                self.refuse(format!(
                    "animating `{name}` of type `{property_type}` can't be written as Compose yet"
                ));
            }
            let spec = self.transition_spec_expression(element, &selected_transitions, ctx);
            writeln!(
                out,
                "{indent}{target}.bindAnimated({{ {spec} }}) {{ {value_expression} }}"
            )
            .expect("writing into a String cannot fail");
            return;
        }
        if let Some(animation) = static_animation {
            if live_list_view {
                self.refuse(format!(
                    "animating `{name}` of a `ListView` can't be written as Compose yet"
                ));
                return;
            }
            if live_flickable {
                if !animation_only {
                    self.refuse(format!(
                        "animating a written `{name}` binding on `Flickable` can't be written as Compose yet"
                    ));
                    return;
                }
                if !animatable {
                    self.refuse(format!(
                        "animating `{name}` of type `{property_type}` can't be written as Compose yet"
                    ));
                }
                let spec = self.animation_spec_expression(&animation, ctx);
                writeln!(out, "{indent}{target}.animate {{ {spec} }}")
                    .expect("writing into a String cannot fail");
                return;
            }
            if !animatable {
                self.refuse(format!(
                    "animating `{name}` of type `{property_type}` can't be written as Compose yet"
                ));
            }
            let spec = self.animation_spec_expression(&animation, ctx);
            writeln!(
                out,
                "{indent}{target}.bindAnimated({{ {spec} }}) {{ {value_expression} }}"
            )
            .expect("writing into a String cannot fail");
            return;
        }
        writeln!(out, "{indent}{target}.bind {{ {value_expression} }}")
            .expect("writing into a String cannot fail");
    }

    /// What:
    /// `fn state_overridden_expression(element, name, base, ctx)` wraps a base expression with each
    /// state's condition and change.
    /// Why:
    /// only the one selected state applies;
    /// an earlier active state that does not change the property
    /// still blocks a later state's change and falls back to the base binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateOverriddenExpression(element, name, base, ctx): string { ... }
    /// ```
    fn state_overridden_expression(
        &mut self,
        element: &ElementRc,
        name: &str,
        base_binding: Option<&BindingExpression>,
        ctx: &ComponentCtx,
    ) -> String {
        // Compute the base Kotlin expression once.
        let base_text = match base_binding {
            Some(binding) => self.ex(&binding.expression, ctx),
            None => self.default_property_expression(element, name),
        };
        let states = element.borrow().states.clone();
        // Walk states backwards so earlier states take priority.
        let mut expression = base_text.clone();
        for state in states.iter().rev() {
            let Some(condition) = state.condition.as_ref() else {
                continue;
            };
            let condition_text = self.ex(condition, ctx);
            // The last change to this property in this state wins, as repeated assignments would.
            let change = state
                .property_changes
                .iter()
                .rev()
                .find(|(reference, _expression, _node)| {
                    return element_ptr(&reference.element()) == element_ptr(element)
                        && reference.name().as_str() == name;
                })
                .map(|(_reference, change_expression, _node)| return change_expression.clone());
            match change {
                Some(change_expression) => {
                    let change_text = self.ex(&change_expression, ctx);
                    expression = format!("(if ({condition_text}) {change_text} else {expression})");
                }
                None => {
                    expression = format!("(if ({condition_text}) {base_text} else {expression})");
                }
            }
        }
        return expression;
    }

    /// What:
    /// `fn default_property_expression(element, name)` writes the default value of a property with no binding.
    /// Why:
    /// a state-only property starts from its type's default when no state applies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// defaultPropertyExpression(element, name): string { const ty = element.lookupProperty(name).propertyType; return defaultValue(ty); }
    /// ```
    fn default_property_expression(
        &mut self,
        element: &ElementRc,
        name: &str,
    ) -> String {
        // Read the property's type and its Kotlin default.
        let property_type = element
            .borrow()
            .lookup_property(name, PropertyLookupMode::InternalName)
            .property_type;
        return self.default_value(&property_type);
    }

    /// What:
    /// `fn transition_animations_for_property(element, name, base_animated)` collects transition entries.
    /// Why:
    /// a property changed by states animates with the first transition whose state and direction match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transitionAnimationsForProperty(element, name, baseAnimated): Array<[string, ElementRc]> | undefined { ... }
    /// ```
    fn transition_animations_for_property(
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
    fn transition_spec_expression(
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
    /// `pub(super) fn state_machine_path(element, ctx)` writes the Kotlin path to an element's state machine.
    /// Why:
    /// transition specs read the current and previous state from the machine initialized on that element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateMachinePath(element, ctx): string { return `SlintStateMachineOf(${prefix}stateInfo)`; }
    /// ```
    pub(super) fn state_machine_path(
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
    /// `pub(super) fn state_machine_state_path(element, ctx)` writes the raw `stateInfo` field path.
    /// Why:
    /// the state class init assigns the new machine to that field before bindings read it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateMachineStatePath(element, ctx): string { return `${prefix}stateInfo`; }
    /// ```
    pub(super) fn state_machine_state_path(
        &mut self,
        element: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        match self.resolved_element_prefix(element, ctx) {
            Some((prefix, _is_root)) => return format!("{prefix}stateInfo"),
            None => return "stateInfo".to_string(),
        }
    }

    /// What:
    /// `fn animation_spec_expression(animation, ctx)` evaluates one `animate` block into a runtime spec.
    /// Why:
    /// Slint evaluates duration,
    /// delay,
    /// easing,
    /// direction and iteration count when the target changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// animationSpecExpression(animation: ElementRc, ctx: ComponentCtx): string { ... }
    /// ```
    pub(super) fn animation_spec_expression(
        &mut self,
        animation: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Read each animation property expression, falling back to Slint's default.
        let duration = self.animation_field(animation, "duration", "0f", ctx);
        let delay = self.animation_field(animation, "delay", "0f", ctx);
        let easing = self.animation_field(animation, "easing", "SlintEasing.Linear", ctx);
        let iteration_count = self.animation_field(animation, "iteration-count", "1f", ctx);
        let direction =
            self.animation_field(animation, "direction", "AnimationDirection.Normal", ctx);
        let enabled = self.animation_field(animation, "enabled", "true", ctx);
        return format!(
            "SlintAnimationSpec(duration = {duration}, delay = {delay}, easing = {easing}, iterationCount = {iteration_count}, direction = {direction}, enabled = ({enabled}) && !SlintMotionRuntime.reducedMotion)"
        );
    }

    /// What:
    /// `fn animation_field(animation, name, fallback, ctx)` renders one animation property.
    /// Why:
    /// every animation property is itself a Slint binding and may be omitted or an expression.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// animationField(animation, name, fallback, ctx): string { const b = animation.binding(name); return b ? ex(b.expression, ctx) : fallback; }
    /// ```
    fn animation_field(
        &mut self,
        animation: &ElementRc,
        name: &str,
        fallback: &str,
        ctx: &ComponentCtx,
    ) -> String {
        // Clone the binding expression so the element borrow ends before rendering.
        let expression = animation
            .borrow()
            .binding(name)
            .map(|binding| return binding.expression.clone());
        match expression {
            Some(binding_expression) => {
                // Angle interpolation is not part of this runtime; refuse only if a source sets it.
                return self.ex(&binding_expression, ctx);
            }
            None => return fallback.to_string(),
        }
    }
}

/// What:
/// `fn is_live_flickable_property(element, name)` says whether a property is one of a Flickable's live projections.
/// Why:
/// those fields are `FlickableLiveProperty`,
/// not `Prop`,
/// so an animation-only placeholder configures their writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLiveFlickableProperty(element: ElementRc, name: string): boolean { ... }
/// ```
fn is_live_flickable_property(
    element: &ElementRc,
    name: &str,
) -> bool {
    // Only the content and viewport aliases are live projections.
    if !matches!(
        name,
        "content-x"
            | "content-y"
            | "content-width"
            | "content-height"
            | "viewport-x"
            | "viewport-y"
            | "viewport-width"
            | "viewport-height"
    ) {
        return false;
    }
    // The Flickable builtin and the std-widget ScrollView over it own the live fields.
    return match &element.borrow().base_type {
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => {
            builtin.name == "Flickable"
        }
        i_slint_compiler::element_type::ElementType::Component(component) => {
            component.id == "ScrollView"
        }
        _ => false,
    };
}

/// What:
/// `fn is_live_list_view_property(element, name)` says whether a property is one of a ListView's live projections.
/// Why:
/// those fields are list projections without an animation method,
/// so animating them is refused by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLiveListViewProperty(element: ElementRc, name: string): boolean { ... }
/// ```
fn is_live_list_view_property(
    element: &ElementRc,
    name: &str,
) -> bool {
    // Only the list's content and viewport projections animate in Slint.
    if !matches!(
        name,
        "content-x"
            | "content-y"
            | "content-width"
            | "content-height"
            | "viewport-x"
            | "viewport-y"
            | "viewport-width"
            | "viewport-height"
    ) {
        return false;
    }
    // The element is a ListView when one of its children carries ListViewInfo.
    let borrowed = element.borrow();
    return crate::checking_what_can_be_written::list_view_delegate(&borrowed).is_some();
}

/// What:
/// `pub(super) fn component_has_animation(component)` says whether any binding or state in the component animates.
/// Why:
/// such a component reads element bounds inside Compose's layout phase so animation frames do not recompose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentHasAnimation(component: Component): boolean { ... }
/// ```
pub(super) fn component_has_animation(
    component: &i_slint_compiler::object_tree::Component
) -> bool {
    // A shared flag filled by the element walk.
    let found = std::cell::Cell::new(false);
    // Walk the whole tree and stop changing the flag once one animated element is found.
    i_slint_compiler::object_tree::recurse_elem(
        &component.root_element,
        &(),
        &mut |element_cell, _parent| {
            let element = element_cell.borrow();
            if !element.states.is_empty() || !element.transitions.is_empty() {
                found.set(true);
            }
            for (_name, cell) in element.real_bindings() {
                if cell.borrow().animation.is_some() {
                    found.set(true);
                }
            }
            return;
        },
    );
    return found.get();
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

/// What:
/// `fn is_animatable_type(property_type)` says whether the runtime can interpolate this type.
/// Why:
/// Slint animates floats,
/// lengths,
/// durations,
/// angles,
/// ints,
/// colours and brushes;
/// others are refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAnimatableType(type: Type): boolean { return type === 'float' || type === 'int' || ...; }
/// ```
fn is_animatable_type(property_type: &Type) -> bool {
    // Unit products such as lengths, percentages and angles are floats in Kotlin.
    if property_type.as_unit_product().is_some() {
        return true;
    }
    return matches!(
        property_type,
        Type::Float32
            | Type::Int32
            | Type::Color
            | Type::Brush
            | Type::Duration
            | Type::LogicalLength
            | Type::PhysicalLength
            | Type::Percent
            | Type::Angle
            | Type::Rem
    );
}
