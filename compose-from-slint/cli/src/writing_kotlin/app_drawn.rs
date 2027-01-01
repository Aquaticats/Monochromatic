//! Generates and shares the Kotlin names and state parameters for app-drawn components.
//!
//! What:
//! `app_interface_name`,
//! `app_interface_file` and `app_param_name` name each app-drawn component's interface,
//! file and state parameter,
//! `app_drawn_uses_of` finds every app-drawn component a component's state reaches,
//! and the Writer methods build state constructor parameters and call arguments for them.
//! Why:
//! a screen that reaches an app-drawn component takes its interface in its state constructor,
//! so the app cannot forget to supply the part it draws.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // helpers and Writer methods for app-drawn components
//! ```

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// interface and parameter names come from written component ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use super::writer_state::Writer;` imports the writer state these methods extend.
/// Why:
/// each generated state class passes its current app-drawn interfaces through the Writer record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use super::writer_state::Writer;

/// What:
/// `use i_slint_compiler::object_tree::{Component, ElementRc};` imports component and element records.
/// Why:
/// reachability walks each component's element tree and state calls read each child element's base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component, ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::{
    Component,
    ElementRc,
};

/// What:
/// `use std::collections::BTreeMap;` imports the sorted map type.
/// Why:
/// component uses and memo answers are held under written component ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, sorted for stable output.
/// ```
use std::collections::BTreeMap;

/// What:
/// `use std::rc::Rc;` imports the shared pointer compiler components live in.
/// Why:
/// selected components are passed around as `Rc<Component>` in reachability walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `app_interface_name(component_id)` is the Kotlin name of an app-drawn component's interface.
/// Why:
/// the app implements one interface per component it draws and the generated state calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appInterfaceName(componentId: string): string { return `${typeName(componentId)}App`; }
/// ```
pub(crate) fn app_interface_name(component_id: &str) -> String {
    // The component's Kotlin type name plus the App suffix.
    return format!("{}App", names::type_name(component_id));
}

/// What:
/// `app_interface_file(component_id)` is the generated file name of an app-drawn component's interface.
/// Why:
/// each app-drawn component gets one file the app implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appInterfaceFile(componentId: string): string { return `${appInterfaceName(componentId)}.kt`; }
/// ```
pub(crate) fn app_interface_file(component_id: &str) -> String {
    // The interface's class name plus the Kotlin file extension.
    return format!("{}.kt", app_interface_name(component_id));
}

/// What:
/// `app_param_name(component_id)` is the Kotlin parameter and property name of an app-drawn interface.
/// Why:
/// state constructors take one `drawnPaneApp` parameter and pass the same name down to nested state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appParamName(componentId: string): string { return lowerFirst(camel(componentId)) + 'App'; }
/// ```
pub(crate) fn app_param_name(component_id: &str) -> String {
    // Lower the first letter so DrawnPane becomes drawnPaneApp.
    let camel = names::camel(component_id);
    let mut characters = camel.chars();
    let mut out = String::new();
    if let Some(first) = characters.next() {
        out.push(first.to_lowercase().next().unwrap_or(first));
        out.push_str(characters.as_str());
    }
    out.push_str("App");
    return out;
}

/// What:
/// `app_drawn_uses_of(component, ...)` returns the app-drawn component names one component's state needs.
/// Why:
/// a written window takes the interface of every app-drawn component its tree reaches so it can pass it down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appDrawnUsesOf(component: Component): Set<string> { if (appDrawnIds.has(component.id)) return new Set([component.id]); ... }
/// ```
pub(crate) fn app_drawn_uses_of(
    component: &Rc<Component>,
    app_drawn_ids: &std::collections::BTreeSet<String>,
    components_by_id: &BTreeMap<String, Rc<Component>>,
    memo: &mut BTreeMap<String, std::collections::BTreeSet<String>>,
    visiting: &mut std::collections::BTreeSet<String>,
) -> std::collections::BTreeSet<String> {
    // An app-drawn component's body is not written, so only its own interface is needed.
    if app_drawn_ids.contains(component.id.as_str()) {
        return std::collections::BTreeSet::from([component.id.to_string()]);
    }
    // A component already computed answers from the memo.
    if let Some(found) = memo.get(component.id.as_str()) {
        return found.clone();
    }
    // A cycle in inheritance contributes nothing twice.
    if !visiting.insert(component.id.to_string()) {
        return std::collections::BTreeSet::new();
    }
    // Collect the app-drawn names of this component's children and inherited base.
    let mut uses: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let base_type = component.root_element.borrow().base_type.clone();
    if let i_slint_compiler::element_type::ElementType::Component(parent) = base_type {
        let parent_uses =
            app_drawn_uses_of(&parent, app_drawn_ids, components_by_id, memo, visiting);
        uses.extend(parent_uses);
    }
    // Walk the root element and every written child for component instances.
    let mut stack = vec![component.root_element.clone()];
    while let Some(element_cell) = stack.pop() {
        let (element_base, children) = {
            let borrowed = element_cell.borrow();
            (borrowed.base_type.clone(), borrowed.children.clone())
        };
        if let i_slint_compiler::element_type::ElementType::Component(child) = element_base {
            if let Some(known) = components_by_id.get(child.id.as_str()) {
                let child_uses =
                    app_drawn_uses_of(known, app_drawn_ids, components_by_id, memo, visiting);
                uses.extend(child_uses);
            } else if app_drawn_ids.contains(child.id.as_str()) {
                uses.insert(child.id.to_string());
            }
        }
        for child in children {
            stack.push(child);
        }
    }
    visiting.remove(component.id.as_str());
    memo.insert(component.id.to_string(), uses.clone());
    return uses;
}

/// What:
/// `impl Writer` here computes app-drawn interface arguments and state constructor parts.
/// Why:
/// written and app-drawn state classes share one constructor and child state creation rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer for app-drawn interfaces
/// ```
impl Writer {
    /// What:
    /// `app_interface_arguments(receiver_prefix)` spells named arguments for each current app interface.
    /// Why:
    /// nested scopes,
    /// content scopes and list rows receive the enclosing state's interfaces by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appInterfaceArguments(receiverPrefix: string): string { return [...uses].map(id => `, ${paramName(id)} = ${receiverPrefix}${paramName(id)}`).join(''); }
    /// ```
    pub(crate) fn app_interface_arguments(
        &self,
        receiver_prefix: &str,
    ) -> String {
        let mut arguments = String::new();
        for id in &self.current_component_uses {
            let parameter = app_param_name(id);
            arguments.push_str(&format!(", {parameter} = {receiver_prefix}{parameter}"));
        }
        return arguments;
    }

    /// What:
    /// `is_app_drawn(component)` says whether the app draws this component's body itself.
    /// Why:
    /// the writer,
    /// selector and checker leave such a component's body to the app.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isAppDrawn(component: Component): boolean { return this.appDrawnIds.has(component.id); }
    /// ```
    pub(crate) fn is_app_drawn(
        &self,
        component: &Rc<Component>,
    ) -> bool {
        return self.app_drawn_ids.contains(component.id.as_str());
    }

    /// What:
    /// `app_drawn_uses_for(component_id)` returns the sorted app-drawn names one component needs.
    /// Why:
    /// state constructors and nested scopes pass the same interface parameters by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appDrawnUsesFor(id: string): string[] { return [...this.componentAppDrawnUses.get(id) ?? []]; }
    /// ```
    pub(crate) fn app_drawn_uses_for(
        &self,
        component_id: &str,
    ) -> Vec<String> {
        return self
            .component_app_drawn_uses
            .get(component_id)
            .map(|uses| return uses.iter().cloned().collect())
            .unwrap_or_default();
    }

    /// What:
    /// `state_constructor_call(state_class, element)` spells a state creation with its app interfaces.
    /// Why:
    /// a child component whose state needs app interfaces must receive them from its enclosing state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateConstructorCall(stateClass: string, element: ElementRc): string { ... }
    /// ```
    pub(crate) fn state_constructor_call(
        &self,
        state_class: &str,
        element: &ElementRc,
    ) -> String {
        // The available interface parameters of the enclosing state class.
        let mut arguments: Vec<String> = Vec::new();
        let base_type = element.borrow().base_type.clone();
        if let i_slint_compiler::element_type::ElementType::Component(child) = base_type {
            for id in self.app_drawn_uses_for(&child.id) {
                let parameter = app_param_name(&id);
                arguments.push(format!("{parameter} = {parameter}"));
            }
        }
        if arguments.is_empty() {
            return format!("{state_class}()");
        }
        return format!("{state_class}({})", arguments.join(", "));
    }

    /// What:
    /// `state_super_call(base_type, base_class)` spells a state class's base constructor call.
    /// Why:
    /// a derived state class forwards the app interfaces its base state requires.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateSuperCall(baseType: ElementType, baseClass: string): string { ... }
    /// ```
    pub(crate) fn state_super_call(
        &self,
        base_type: &i_slint_compiler::element_type::ElementType,
        base_class: &str,
    ) -> String {
        // Forward each interface parameter the base component needs.
        if let i_slint_compiler::element_type::ElementType::Component(parent) = base_type {
            let uses = self.app_drawn_uses_for(&parent.id);
            if !uses.is_empty() {
                let arguments: Vec<String> = uses
                    .iter()
                    .map(|id| {
                        let parameter = app_param_name(id);
                        return format!("{parameter} = {parameter}");
                    })
                    .collect();
                return format!("{base_class}({})", arguments.join(", "));
            }
        }
        return format!("{base_class}()");
    }

    /// What:
    /// `constructor_params_for_uses(uses)` spells the Kotlin constructor parameters of app interfaces.
    /// Why:
    /// a state constructor requires every app-drawn interface below it,
    /// so a missing one is a compile error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructorParamsForUses(uses: string[]): string { return uses.length ? '(' + uses.map(id => `val ${appParamName(id)}: ${appInterfaceName(id)}`).join(', ') + ')' : ''; }
    /// ```
    pub(crate) fn constructor_params_for_uses(
        &self,
        uses: &[String],
    ) -> String {
        if uses.is_empty() {
            return String::new();
        }
        let parameters: Vec<String> = uses
            .iter()
            .map(|id| {
                return format!("val {}: {}", app_param_name(id), app_interface_name(id));
            })
            .collect();
        return format!("({})", parameters.join(", "));
    }

    /// What:
    /// `constructor_plain_params_for_uses(uses)` spells constructor parameters without state properties.
    /// Why:
    /// a scope state extending an app-drawn component state already inherits the interface property.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructorPlainParamsForUses(uses: string[]): string { return uses.length ? '(' + uses.map(id => `${appParamName(id)}: ${appInterfaceName(id)}`).join(', ') + ')' : ''; }
    /// ```
    pub(crate) fn constructor_plain_params_for_uses(
        &self,
        uses: &[String],
    ) -> String {
        if uses.is_empty() {
            return String::new();
        }
        let parameters: Vec<String> = uses
            .iter()
            .map(|id| {
                return format!("{}: {}", app_param_name(id), app_interface_name(id));
            })
            .collect();
        return format!("({})", parameters.join(", "));
    }
}
