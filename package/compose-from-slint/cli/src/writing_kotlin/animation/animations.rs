//! Evaluates `animate` blocks into runtime specs and detects animated components and live targets.
//!
//! What:
//! `animation_spec_expression` and `animation_field` build a `SlintAnimationSpec`,
//! `is_live_flickable_property` and `is_live_list_view_property` name the live projections,
//! `component_has_animation` detects layout-phase places,
//! and `is_animatable_type` says which types the runtime interpolates.
//! Why:
//! static transitions and state transitions share one animation spec and one set of refusal rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods and helpers building SlintAnimationSpec values
//! ```

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// only types the runtime can interpolate are accepted by `is_animatable_type`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// an animation block and a component tree are read from element records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// animation property expressions resolve names through the current component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer builds animation values.
/// Why:
/// animation duration,
/// delay and easing are ordinary Slint expressions evaluated in context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `impl Writer` here evaluates one `animate` element's properties into a runtime animation spec.
/// Why:
/// the transition writer and the binding writer ask one method for the same Slint animation fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer evaluating animate blocks into SlintAnimationSpec
/// ```
impl Writer {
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
    pub(crate) fn animation_spec_expression(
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
pub(crate) fn is_live_flickable_property(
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
pub(crate) fn is_live_list_view_property(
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
/// `pub(crate) fn component_has_animation(component)` says whether any binding or state in the component animates.
/// Why:
/// such a component reads element bounds inside Compose's layout phase so animation frames do not recompose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function componentHasAnimation(component: Component): boolean { ... }
/// ```
pub(crate) fn component_has_animation(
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
pub(crate) fn is_animatable_type(property_type: &Type) -> bool {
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
