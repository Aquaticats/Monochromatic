//! Spells one Slint easing curve as a runtime value.
//!
//! What:
//! `easing_text` maps named curves to support curve constants and keeps a cubic bezier's four controls.
//! Why:
//! animation specs and transition specs share one easing spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer spelling easing curves
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state that records a spring easing refusal.
/// Why:
/// a spring easing is outside the written subset and must be refused by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `impl Writer` here spells one Slint easing curve as a Kotlin runtime value.
/// Why:
/// named curves map to runtime constants and a cubic bezier keeps its four controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer spelling easing curves
/// ```
impl Writer {
    /// What:
    /// `easing_text(curve)` spells one Slint easing curve as a runtime value.
    /// Why:
    /// named curves map to the runtime's curve constants and a cubic-bezier call keeps its four controls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// easingText(curve: EasingCurve): string { ... }
    /// ```
    pub(in crate::writing_kotlin) fn easing_text(
        &mut self,
        curve: &i_slint_compiler::expression_types::EasingCurve,
    ) -> String {
        // Match each Slint curve variant to its runtime constructor.
        match curve {
            i_slint_compiler::expression_types::EasingCurve::Linear => {
                return "SlintEasing.Linear".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::CubicBezier(a, b, c, d) => {
                return format!("SlintEasing.cubicBezier({a}f, {b}f, {c}f, {d}f)");
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInElastic => {
                return "SlintEasing.EaseInElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseOutElastic => {
                return "SlintEasing.EaseOutElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInOutElastic => {
                return "SlintEasing.EaseInOutElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInBounce => {
                return "SlintEasing.EaseInBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseOutBounce => {
                return "SlintEasing.EaseOutBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInOutBounce => {
                return "SlintEasing.EaseInOutBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::Spring(_) => {
                self.refuse("a spring easing can't be written as Compose yet".to_string());
                return "SlintEasing.Linear".to_string();
            }
        }
    }
}
