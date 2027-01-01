//! Writes animations,
//! state selections and state-overridden property bindings.
//!
//! What:
//! this folder's top file emits state selections and property bindings,
//! `animations.rs` evaluates one `animate` block into a runtime spec and detects animated components,
//! and `transitions.rs` chooses transition animations for properties changed by states.
//! Why:
//! state overrides and animation specs stay together and away from the plain binding loop.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `animations.rs`
//! - `transitions.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './animations';
//! export * from './transitions';
//! ```

/// What:
/// `mod animations;` declares the sibling file that evaluates `animate` blocks and checks animated components.
/// Why:
/// transition and static animations share one runtime spec builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './animations';
/// ```
mod animations;

/// What:
/// `pub(crate) use self::animations::component_has_animation;` exposes the animated-component check.
/// Why:
/// a component sets `deferred_places` through this check before emitting its composable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { componentHasAnimation } from './animations';
/// ```
pub(crate) use self::animations::component_has_animation;

/// What:
/// `mod transitions;` declares the sibling file that selects transition animations for state-changed properties.
/// Why:
/// a state transition chooses its spec from the selected and previous state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './transitions';
/// ```
mod transitions;

/// What:
/// `use crate::checking_what_can_be_written::{format_location, location_of_binding, location_of_element};`
/// imports refusal-location helpers.
/// Why:
/// a state change or animation refusal names the line of the transition,
/// binding or element that caused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatLocation, locationOfBinding, locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    format_location,
    location_of_binding,
    location_of_element,
};

/// What:
/// `use i_slint_compiler::diagnostics::Spanned;` brings `to_source_location` for syntax nodes.
/// Why:
/// a refusal for a foreign state change points at the written property change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Spanned { toSourceLocation(): SourceLocation }
/// ```
use i_slint_compiler::diagnostics::Spanned;

/// What:
/// `use i_slint_compiler::element_type::PropertyLookupMode;` selects how a property is looked up on an element.
/// Why:
/// a binding's property type decides whether the runtime can animate it and its default value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PropertyLookupMode } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::PropertyLookupMode;

/// What:
/// `use i_slint_compiler::expression_tree::BindingExpression;` imports one written binding record.
/// Why:
/// a property binding carries its expression,
/// animation block and source line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingExpression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::BindingExpression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a percent width or height binding selects the cell's percent field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::{ElementRc, PropertyAnimation};` imports element cells and animation records.
/// Why:
/// state properties are read from an element and its static animation is evaluated from the binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc, PropertyAnimation } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::{
    ElementRc,
    PropertyAnimation,
};

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building generated Kotlin lines in a String.
/// Why:
/// the property binding writer appends one Kotlin binding call into the state class init.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// state conditions and animation expressions resolve element fields through the context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::element_sizes_and_addresses::element_ptr;` imports element address lookup.
/// Why:
/// state property changes are matched to the element they target by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from './element_sizes_and_addresses';
/// ```
use super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// state selection and property binding are methods on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use super::writer_state::Writer;

/// What:
/// `use self::animations::{is_animatable_type, is_live_flickable_property, is_live_list_view_property};`
/// imports the animation target checks.
/// Why:
/// a property binding must refuse non-animatable or live list and flickable targets by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAnimatableType, isLiveFlickableProperty, isLiveListViewProperty } from './animations';
/// ```
use self::animations::{
    is_animatable_type,
    is_live_flickable_property,
    is_live_list_view_property,
};

/// What:
/// `impl Writer` here chooses states and writes state-overridden or animated property bindings.
/// Why:
/// one selected state and one animation source decide each property's Kotlin binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting state selections and property bindings
/// ```
impl Writer {
    /// What:
    /// `pub(crate) fn has_states_or_transitions(element)` says whether an element needs the state machinery.
    /// Why:
    /// only elements with `states` allocate a state machine or emit a selection binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasStatesOrTransitions(element: ElementRc): boolean { return element.states.length > 0 || element.transitions.length > 0; }
    /// ```
    pub(crate) fn has_states_or_transitions(
        &self,
        element: &ElementRc,
    ) -> bool {
        // Read both lists under one borrow.
        let borrowed = element.borrow();
        return !borrowed.states.is_empty() || !borrowed.transitions.is_empty();
    }

    /// What:
    /// `pub(crate) fn state_selection_expression(element, ctx)` writes the chosen state number.
    /// Why:
    /// Slint picks the first state whose `when` condition is true,
    /// numbering states from one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateSelectionExpression(element: ElementRc, ctx: ComponentCtx): string { ... }
    /// ```
    pub(crate) fn state_selection_expression(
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
    /// `pub(crate) fn refuse_foreign_state_changes(element)` reports state changes to another element.
    /// Why:
    /// this writer places a state override on the element that declares the state;
    /// a change to a child
    /// property would otherwise disappear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuseForeignStateChanges(element: ElementRc): void { ... }
    /// ```
    pub(crate) fn refuse_foreign_state_changes(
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
    /// `pub(crate) fn state_property_names(element)` lists properties the element's states override.
    /// Why:
    /// a state-only property needs a binding emitted even when the source wrote no base binding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// statePropertyNames(element: ElementRc): string[] { ... }
    /// ```
    pub(crate) fn state_property_names(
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
    /// `pub(crate) fn emit_state_property_binding(...)` emits one binding that may have state overrides
    /// and an animation.
    /// Why:
    /// property overrides and animations combine into one `Prop.bind` or `Prop.bindAnimated` call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitStatePropertyBinding(out, indent, prefix, element, name, base, ctx, machinePath): void { ... }
    /// ```
    pub(crate) fn emit_property_binding(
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
        let state_overridden = state_names
            .iter()
            .any(|state_name| return state_name == name);
        let value_expression = if state_overridden {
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
        // A written constant is a stored value in Slint, not a binding that recomputes on every read.
        let constant_value = !state_overridden
            && !animation_only
            && base_binding.is_some_and(|binding| expression_is_constant(&binding.expression));
        let non_prop_target =
            live_flickable || live_list_view || mapped_scroll_field_is_not_prop(element, name);
        if constant_value && !non_prop_target {
            writeln!(out, "{indent}{target}.init({value_expression})")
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
}

/// What:
/// `mapped_scroll_field_is_not_prop(element, name)` says whether a Flickable,
/// ScrollView or ListView field is not a plain Prop.
/// Why:
/// those fields are live scroll projections or FlickableProperty values with `bind` alone,
/// so a constant keeps its binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mappedScrollFieldIsNotProp(element: ElementRc, name: string): boolean { ... }
/// ```
fn mapped_scroll_field_is_not_prop(
    element: &ElementRc,
    name: &str,
) -> bool {
    use i_slint_compiler::element_type::ElementType;
    let base = element.borrow().base_type.clone();
    return match &base {
        // A Flickable's pan switches and live offsets are not plain props.
        ElementType::Builtin(builtin) if builtin.name == "Flickable" => matches!(
            name,
            "interactive"
                | "mouse-drag-pan-enabled"
                | "content-x"
                | "content-y"
                | "content-width"
                | "content-height"
                | "viewport-x"
                | "viewport-y"
                | "viewport-width"
                | "viewport-height"
        ),
        // A ScrollView adds enabled, bar policies and its visible size over the same live fields.
        ElementType::Component(component) if component.id == "ScrollView" => matches!(
            name,
            "enabled"
                | "vertical-scrollbar-policy"
                | "horizontal-scrollbar-policy"
                | "visible-width"
                | "visible-height"
                | "interactive"
                | "mouse-drag-pan-enabled"
                | "content-x"
                | "content-y"
                | "content-width"
                | "content-height"
                | "viewport-x"
                | "viewport-y"
                | "viewport-width"
                | "viewport-height"
        ),
        // A ListView's offsets and visible size are live list projections.
        _ if crate::checking_what_can_be_written::list_view_delegate(&element.borrow())
            .is_some() =>
        {
            matches!(
                name,
                "content-x"
                    | "content-y"
                    | "content-width"
                    | "content-height"
                    | "viewport-x"
                    | "viewport-y"
                    | "viewport-width"
                    | "viewport-height"
                    | "visible-width"
                    | "visible-height"
            )
        }
        // Every other element's fields are plain props.
        _ => false,
    };
}

/// What:
/// `expression_is_constant(expression)` says whether an expression depends on no property,
/// local or call.
/// Why:
/// Slint keeps such a value stored,
/// so the generated Kotlin installs it with `init` instead of recomputing a binding on every read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionIsConstant(expression: Expression): boolean { ... }
/// ```
fn expression_is_constant(expression: &i_slint_compiler::expression_tree::Expression) -> bool {
    use i_slint_compiler::expression_tree::Expression;
    return match expression {
        // Literals and enum constants stand alone.
        Expression::StringLiteral(_)
        | Expression::NumberLiteral(_, _)
        | Expression::BoolLiteral(_)
        | Expression::EnumerationValue(_) => true,
        // Unary and cast wrappers keep a constant when their inner expression is constant.
        Expression::UnaryOp {
            sub,
            ..
        }
        | Expression::Cast {
            from: sub,
            ..
        } => expression_is_constant(sub),
        // Binary, condition and min/max expressions keep a constant when every operand is constant.
        Expression::BinaryExpression {
            lhs,
            rhs,
            ..
        }
        | Expression::MinMax {
            lhs,
            rhs,
            ..
        } => expression_is_constant(lhs) && expression_is_constant(rhs),
        Expression::Condition {
            condition,
            true_expr,
            false_expr,
            ..
        } => {
            expression_is_constant(condition)
                && expression_is_constant(true_expr)
                && expression_is_constant(false_expr)
        }
        // Array and struct literals hold constants when each member does.
        Expression::Array {
            values,
            ..
        } => values.iter().all(expression_is_constant),
        Expression::Struct {
            values,
            ..
        } => values.values().all(expression_is_constant),
        // Anything that reads state or calls a function is not constant.
        _ => false,
    };
}
