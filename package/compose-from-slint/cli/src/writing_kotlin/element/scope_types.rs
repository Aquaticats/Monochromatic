//! The element scope table types shared by every writer module.
//!
//! What:
//! `ElementField`,
//! `ScopeKind`,
//! `ScopeDef`,
//! `ResolvedElement` and `InlineElementState` describe
//! a component's state class fields and nested scopes,
//! and `ComponentCtx` holds one component's scope tree and element lookup.
//! Why:
//! every expression,
//! binding and view resolves elements and runs rows through this table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scope table record types
//! ```

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a repeated row scope records its model item type for its item Prop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// every field and scope record points at the element it owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use std::collections::BTreeMap;` imports the sorted map type.
/// Why:
/// element address to field or scope index maps are deterministic and looked up by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, sorted by element address.
/// ```
use std::collections::BTreeMap;

/// What:
/// `pub(crate) struct ElementField` is one element's Kotlin state field inside a scope.
/// Why:
/// expressions,
/// bindings and the tree all reach an element through its written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ElementField = { element: ElementRc; field: string; stateClass: string; isRoot: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct ElementField {
    /// The compiler element record.
    pub(crate) element: ElementRc,
    /// The Kotlin field name;
    /// empty for the scope's root element,
    /// whose properties sit on the scope class.
    pub(crate) field: String,
    /// The Kotlin state class of this element.
    pub(crate) state_class: String,
    /// Whether this is the scope's root element.
    pub(crate) is_root: bool,
    /// Distance from the scope's root element,
    /// so init callbacks can run children before parents.
    pub(crate) depth: usize,
}

/// What:
/// `pub(crate) enum ScopeKind` says why a scope state class exists.
/// Why:
/// a component root scope is always there,
/// while an `if` creates its scope only while true and a
/// `for` creates one scope per row place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeKind = 'component' | 'conditional' | 'repeater';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeKind {
    /// The selected component's own state class.
    Component,
    /// The state class of one element written under `if`.
    Conditional,
    /// The state class of one row written under `for`.
    Repeater,
    /// The state class of a popup's children,
    /// made only while the popup is open.
    PopupContent,
    /// The state class of a tooltip's child,
    /// made only while the tip is visible.
    TooltipContent,
}

/// What:
/// `pub(crate) struct ScopeDef` describes one generated state class and its element fields.
/// Why:
/// the writer emits one state class per scope,
/// and expressions resolve element addresses through the
/// scope chain up to the component root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeDef = {
///   ownerElement: ElementRc; kind: ScopeKind; stateClass: string; viewName: string;
///   baseClass: string; parent?: number; outerField: string;
///   fields: ElementField[]; byPtr: Map<number, number>; nested: number[];
///   stateVar: string; modelField: string; indexField: string; itemType?: Type;
/// };
/// ```
pub(crate) struct ScopeDef {
    /// The element whose properties are this scope class's own root properties.
    pub(crate) owner_element: ElementRc,
    /// Whether this scope is the component root,
    /// an `if` element or a `for` row.
    pub(crate) kind: ScopeKind,
    /// The generated Kotlin state class name.
    pub(crate) state_class: String,
    /// The generated Kotlin composable name that draws this scope's root view and children.
    pub(crate) view_name: String,
    /// The Kotlin class this state class extends.
    pub(crate) base_class: String,
    /// The index of the enclosing scope,
    /// or `None` for the component root scope.
    pub(crate) parent: Option<usize>,
    /// The Kotlin property name holding the enclosing scope's state instance.
    pub(crate) outer_field: String,
    /// The root element and every element directly owned by this scope,
    /// root first.
    pub(crate) fields: Vec<ElementField>,
    /// Element address to index in `fields`.
    pub(crate) by_ptr: BTreeMap<usize, usize>,
    /// Nested `if` and `for` scopes in declaration order.
    pub(crate) nested: Vec<usize>,
    /// The local Kotlin variable holding this scope's state in its parent composable.
    pub(crate) state_var: String,
    /// The Kotlin Prop field holding a repeated row's model item,
    /// empty for other scopes.
    pub(crate) model_field: String,
    /// The Kotlin Prop field holding a repeated row's index,
    /// empty for other scopes.
    pub(crate) index_field: String,
    /// The Slint type of a repeated row's item,
    /// when the model gives one.
    pub(crate) item_type: Option<Type>,
    /// Whether this scope is a ListView's lazy row delegate,
    /// whose rows the list runtime builds.
    pub(crate) is_list_view_delegate: bool,
}

/// What:
/// `pub(crate) struct ResolvedElement` is one element found from some scope,
/// with the access chain.
/// Why:
/// bindings in a nested scope read the enclosing component's properties through the stored outer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedElement = { outerChain: string[]; field: string; isRoot: boolean };
/// ```
pub(crate) struct ResolvedElement {
    /// The `outer` property names walked from the reading scope up to the element's scope.
    pub(crate) outer_chain: Vec<String>,
    /// The element's field name inside its own scope;
    /// empty for that scope's root.
    pub(crate) field: String,
    /// Whether the element is its scope's root element.
    pub(crate) is_root: bool,
}

/// What:
/// `pub(crate) struct ComponentCtx` is one component's scope tree and element lookup.
/// Why:
/// every expression and binding in that component resolves elements against this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComponentCtx { componentType; scopes; scopeOfOwner; }
/// ```
/// What:
/// `pub(crate) struct InlineElementState` is one generated subclass for a child element with inline properties.
/// Why:
/// a builtin's shared support state class cannot hold properties written on one instance,
/// so that instance needs a generated state class with those fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InlineElementState = { stateClass: string; baseClass: string; element: ElementRc };
/// ```
pub(crate) struct InlineElementState {
    /// The generated Kotlin state class name of the child element.
    pub(crate) state_class: String,
    /// The support or component state class it extends.
    pub(crate) base_class: String,
    /// The child element whose inline declarations become fields.
    pub(crate) element: ElementRc,
}

/// What:
/// `pub(crate) struct ComponentCtx` is one component's scope tree and element lookup.
/// Why:
/// every expression and binding in that component resolves elements against this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComponentCtx { componentType; scopes; scopeOfOwner; }
/// ```
pub(crate) struct ComponentCtx {
    /// Every scope of this component,
    /// the root scope at index zero.
    pub(crate) scopes: Vec<ScopeDef>,
    /// Repeated or conditional element address to the scope it owns.
    pub(crate) scope_of_owner: BTreeMap<usize, usize>,
    /// PopupWindow element address to the content scope its children live in.
    pub(crate) popup_content_of: BTreeMap<usize, usize>,
    /// Tooltip element address to the content scope its child lives in.
    pub(crate) tooltip_content_of: BTreeMap<usize, usize>,
    /// Generated subclasses for child elements that declare their own properties.
    pub(crate) inline_states: Vec<InlineElementState>,
}
