//! What:
//!     Controls for collecting callable public function paths from rustdoc items.
//! Why:
//!     Re-exports,
//!     glob imports,
//!     aliases and malformed references each change which paths are listed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // public-function-paths.test.ts: build small rustdoc crate values and check the collected paths
//! ```

/// What:
///     Every item in `public_function_paths.rs`.
/// Why:
///     The controls call `collect_public_function_paths` directly with hand-built crate values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as publicFunctionPaths from './public_function_paths.ts';
/// ```
use super::*;
/// What:
///     Rustdoc record types and `HashMap` build the small synthetic crate values.
/// Why:
///     Edge cases such as self-referential modules cannot come from real rustc output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Abi, Function, FunctionHeader, FunctionSignature, Generics, Item, ItemSummary, Module, Target, Use } from 'rustdoc-types';
/// ```
use rustdoc_types::{
    Abi,
    FORMAT_VERSION,
    Function,
    FunctionHeader,
    FunctionSignature,
    Generics,
    Item,
    ItemSummary,
    Module,
    Target,
    Use,
};
/// What:
///     `HashMap` stores the index and paths maps of a synthetic rustdoc crate.
///     Its sibling `BTreeMap` would also map keys but rustdoc uses a hash map.
/// Why:
///     Rustdoc's `Crate` fields use `HashMap`,
///     so test fixtures match its shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<Id, Item>()`.
/// ```
use std::collections::HashMap;

/// What:
///     Builds a public function item with the minimum rustdoc fields.
/// Why:
///     Function items need only an id,
///     name,
///     visibility and kind for the path collector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionItem(id: number, name: string | undefined, visibility: Visibility): Item
/// ```
fn function_item(
    id: u32,
    name: Option<&str>,
    visibility: Visibility,
) -> Item {
    // `Some` wraps a present name and `None` marks a nameless item.
    let item_name: Option<String> = name.map(str::to_owned);
    // `Function` is the item kind for free functions and methods.
    let function: Function = Function {
        sig: FunctionSignature {
            inputs: Vec::new(),
            output: None,
            is_c_variadic: false,
        },
        generics: Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        header: FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: Abi::Rust,
        },
        has_body: true,
        default_unstable: None,
    };
    // `Item` wraps the function kind with shared fields used by every rustdoc item.
    return Item {
        id: Id(id),
        crate_id: 0,
        name: item_name,
        span: None,
        visibility,
        docs: None,
        links: HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        stability: None,
        const_stability: None,
        inner: ItemEnum::Function(function),
    };
}

/// What:
///     Builds a module item with the given id,
///     name,
///     visibility and child item ids.
/// Why:
///     The collector expands module items and skips private or unnamed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleItem(id: number, name: string | undefined, visibility: Visibility, items: Id[], isCrate = false): Item
/// ```
fn module_item(
    id: u32,
    name: Option<&str>,
    visibility: Visibility,
    items: Vec<Id>,
    is_crate: bool,
) -> Item {
    // `Some` wraps a present module name and `None` marks an unnamed item.
    let item_name: Option<String> = name.map(str::to_owned);
    // `Module` carries the crate flag and child item ids.
    let module: Module = Module {
        is_crate,
        items,
        is_stripped: false,
    };
    // `Item` wraps the module kind with shared fields.
    return Item {
        id: Id(id),
        crate_id: 0,
        name: item_name,
        span: None,
        visibility,
        docs: None,
        links: HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        stability: None,
        const_stability: None,
        inner: ItemEnum::Module(module),
    };
}

/// What:
///     Builds a public `use` item that re-exports a target id under a name or glob.
/// Why:
///     Re-exports are the paths that aliases and globs add to the function list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useItem(id: number, name: string, targetId: number | undefined, isGlob: boolean): Item
/// ```
fn use_item(
    id: u32,
    name: &str,
    target_id: Option<u32>,
    is_glob: bool,
) -> Item {
    // `Use` records the source text,
    // the visible name and the target item id for a rustdoc import item.
    let use_value: Use = Use {
        source: String::from("synthetic::source"),
        name: name.to_owned(),
        id: target_id.map(Id),
        is_glob,
    };
    // `Item` wraps the import kind; rustdoc leaves the shared name field empty for uses.
    return Item {
        id: Id(id),
        crate_id: 0,
        name: None,
        span: None,
        visibility: Visibility::Public,
        docs: None,
        links: HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        stability: None,
        const_stability: None,
        inner: ItemEnum::Use(use_value),
    };
}

/// What:
///     Builds a rustdoc crate document with a root module at id zero.
/// Why:
///     The collector starts at the crate root and reads only the index and paths maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateDocument(index: Map<Id, Item>, paths: Map<Id, ItemSummary>): Crate
/// ```
fn crate_document(
    index: HashMap<Id, Item>,
    paths: HashMap<Id, ItemSummary>,
) -> Crate {
    // `Crate` is the root rustdoc document whose root id is fixed at zero here.
    return Crate {
        root: Id(0),
        crate_version: None,
        includes_private: false,
        index,
        paths,
        external_crates: HashMap::new(),
        target: Target {
            triple: String::new(),
            target_features: Vec::new(),
        },
        format_version: FORMAT_VERSION,
    };
}

/// What:
///     Checks public functions,
///     private skips,
///     aliases,
///     globs and external re-exports.
/// Why:
///     Every traversal branch changes the visible path list the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(collectPublicFunctionPaths(krate)).toEqual(['alias', 'external_fn', 'glob_fn', 'module::nested', 'module_alias::nested', 'root_fn']);
/// ```
#[test]
fn public_functions_and_reexports_are_listed_without_private_or_broken_items() {
    // `HashMap::new()` creates the item index that every synthetic item is inserted into.
    let mut index: HashMap<Id, Item> = HashMap::new();
    // The root module lists every item a caller can see directly from the crate root.
    index.insert(
        Id(0),
        module_item(
            0,
            Some("synthetic_crate"),
            Visibility::Public,
            vec![
                Id(1),
                Id(2),
                Id(3),
                Id(5),
                Id(6),
                Id(7),
                Id(10),
                Id(11),
                Id(12),
                Id(13),
                Id(15),
                Id(17),
                Id(18),
                Id(19),
                Id(999),
            ],
            true,
        ),
    );
    // A public free function is listed under its own name.
    index.insert(Id(1), function_item(1, Some("root_fn"), Visibility::Public));
    // A non-public function is not callable from outside the crate.
    index.insert(
        Id(2),
        function_item(2, Some("hidden_fn"), Visibility::Default),
    );
    // A public module's public function is listed with the module prefix.
    index.insert(
        Id(3),
        module_item(3, Some("module"), Visibility::Public, vec![Id(4)], false),
    );
    index.insert(Id(4), function_item(4, Some("nested"), Visibility::Public));
    // A `pub use` alias lists the target function under the alias text.
    index.insert(Id(5), use_item(5, "alias", Some(1), false));
    // An underscore import is not a name a caller can write.
    index.insert(Id(6), use_item(6, "_", Some(1), false));
    // A glob re-export expands its target module's public items at the current prefix.
    index.insert(Id(7), use_item(7, "glob_source", Some(8), true));
    index.insert(
        Id(8),
        module_item(
            8,
            Some("glob_source"),
            Visibility::Crate,
            vec![Id(9)],
            false,
        ),
    );
    index.insert(Id(9), function_item(9, Some("glob_fn"), Visibility::Public));
    // A module alias lists its public functions under the alias prefix.
    index.insert(Id(10), use_item(10, "module_alias", Some(3), false));
    // An empty import name and a missing target id are skipped.
    index.insert(Id(11), use_item(11, "", Some(1), false));
    index.insert(Id(12), use_item(12, "missing_id", None, false));
    // A re-export whose target is another import has no callable function to list.
    index.insert(Id(13), use_item(13, "import_alias", Some(14), false));
    index.insert(Id(14), use_item(14, "inner_import", Some(1), false));
    // An external function re-export is described only in rustdoc's paths map.
    index.insert(Id(15), use_item(15, "external_fn", Some(99), false));
    // A glob over a non-module target, a missing target and a non-function external item add nothing.
    index.insert(
        Id(16),
        function_item(16, Some("not_a_module"), Visibility::Public),
    );
    index.insert(Id(20), use_item(20, "glob_function", Some(16), true));
    index.insert(Id(21), use_item(21, "glob_missing", Some(98), true));
    index.insert(Id(22), use_item(22, "external_type", Some(97), false));
    // An unnamed module and an unnamed function add no path a caller can write.
    index.insert(
        Id(18),
        module_item(18, None, Visibility::Public, Vec::new(), false),
    );
    index.insert(Id(19), function_item(19, None, Visibility::Public));
    // Let the root also hold the extra uses added above.
    let root_item = index.get_mut(&Id(0)).expect("the root module is inserted");
    if let ItemEnum::Module(module) = &mut root_item.inner {
        module.items.extend([Id(20), Id(21), Id(22)]);
    }
    // `paths` describes external items by their rustdoc ids.
    let mut paths: HashMap<Id, ItemSummary> = HashMap::new();
    paths.insert(
        Id(99),
        ItemSummary {
            crate_id: 1,
            path: vec![String::from("other_crate"), String::from("external_fn")],
            kind: ItemKind::Function,
        },
    );
    paths.insert(
        Id(97),
        ItemSummary {
            crate_id: 1,
            path: vec![String::from("other_crate"), String::from("ExternalType")],
            kind: ItemKind::Struct,
        },
    );
    // `crate_document` wraps the index and paths as a rustdoc crate.
    let krate: Crate = crate_document(index, paths);
    // `expect` unwraps the successful path list for comparison.
    let collected: Vec<String> = collect_public_function_paths(&krate)
        .expect("the synthetic crate has a usable root module");
    assert_eq!(
        collected,
        vec![
            String::from("alias"),
            String::from("external_fn"),
            String::from("glob_fn"),
            String::from("module::nested"),
            String::from("module_alias::nested"),
            String::from("root_fn"),
        ]
    );
}

/// What:
///     Checks that a module containing itself terminates and lists no path.
/// Why:
///     A malformed or cyclic re-export must not loop forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(collectPublicFunctionPaths(selfReferential)).toEqual([]);
/// ```
#[test]
fn a_self_referential_module_terminates() {
    // `HashMap::new()` creates the index for a root and one self-containing module.
    let mut index: HashMap<Id, Item> = HashMap::new();
    index.insert(
        Id(0),
        module_item(
            0,
            Some("synthetic_crate"),
            Visibility::Public,
            vec![Id(1)],
            true,
        ),
    );
    // Module one lists itself as a public child, so expanding it would loop without the guard.
    index.insert(
        Id(1),
        module_item(1, Some("looping"), Visibility::Public, vec![Id(1)], false),
    );
    // `HashMap::new()` gives the empty external paths map.
    let krate: Crate = crate_document(index, HashMap::new());
    // `expect` unwraps the completed empty list.
    let collected: Vec<String> =
        collect_public_function_paths(&krate).expect("the root module is usable");
    assert!(collected.is_empty());
}

/// What:
///     Checks that a missing root id and a non-module root item are refused with plain errors.
/// Why:
///     A document without a module root cannot list callable paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => collectPublicFunctionPaths(empty)).toThrow('no item for its root module');
/// expect(() => collectPublicFunctionPaths(useRoot)).toThrow('root item is not a module');
/// ```
#[test]
fn a_missing_or_non_module_root_is_refused() {
    // An empty index has no item for the root id.
    let missing_root: Crate = crate_document(HashMap::new(), HashMap::new());
    let missing_error =
        collect_public_function_paths(&missing_root).expect_err("a missing root item is refused");
    assert!(
        missing_error
            .to_string()
            .contains("no item for its root module")
    );
    // A root item of another kind cannot hold module children.
    let mut non_module_index: HashMap<Id, Item> = HashMap::new();
    non_module_index.insert(Id(0), use_item(0, "root", Some(1), false));
    let non_module_root: Crate = crate_document(non_module_index, HashMap::new());
    let non_module_error = collect_public_function_paths(&non_module_root)
        .expect_err("a non-module root item is refused");
    assert!(
        non_module_error
            .to_string()
            .contains("root item is not a module")
    );
}
