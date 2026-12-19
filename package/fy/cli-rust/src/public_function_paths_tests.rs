//! What:
//!     Controls for collecting callable public function paths and re-export warnings.
//! Why:
//!     Re-exports,
//!     glob imports,
//!     aliases,
//!     keyword names and malformed references each change the listing.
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
///     `Duration`,
///     `mpsc` and `thread` wait a bounded time for cyclic traversal controls.
/// Why:
///     A cycle without its guard must fail the test instead of hanging forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout } from 'node:timers';
/// ```
use std::sync::mpsc;
/// What:
///     `thread` runs one traversal in a worker so a broken cycle guard times out.
/// Why:
///     A hung worker thread cannot report its own failure from the same thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// What:
///     `Duration` names the bounded wait for a cyclic traversal control.
/// Why:
///     `recv_timeout` takes a `Duration` deadline for the helper thread result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a millisecond count.
/// ```
use std::time::Duration;

/// What:
///     `CYCLE_WAIT_MILLIS` bounds how long a cyclic traversal control waits for its worker.
/// Why:
///     A cycle without its guard must fail in a bounded time instead of hanging the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CYCLE_WAIT_MILLIS = 2_000;
/// ```
const CYCLE_WAIT_MILLIS: u64 = 2_000;
/// What:
///     `FIXTURE_JSON_PATH` names the synthetic JSON file in error-message controls.
/// Why:
///     The collector names its JSON file in root errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_JSON_PATH = '/fixture/rustdoc.json';
/// ```
const FIXTURE_JSON_PATH: &str = "/fixture/rustdoc.json";

/// What:
///     Builds a public function item with the minimum rustdoc fields.
/// Why:
///     Function items need only an id,
///     name,
///     visibility,
///     header and kind for the path collector.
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
///     Builds an unsafe public function item for exclusion controls.
/// Why:
///     The plain-word call cannot call an unsafe function without an unsafe block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsafeFunctionItem(id: number, name: string): Item {
///   const item = functionItem(id, name, 'public');
///   item.inner.function.header.isUnsafe = true;
///   return item;
/// }
/// ```
fn unsafe_function_item(
    id: u32,
    name: &str,
) -> Item {
    // `mut` allows changing the function header after building the shared fields.
    let mut item: Item = function_item(id, Some(name), Visibility::Public);
    // `if let` reaches the function kind to set its unsafe flag.
    if let ItemEnum::Function(function) = &mut item.inner {
        function.header.is_unsafe = true;
    }
    // The modified item is the unsafe function to insert.
    return item;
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
///     Re-exports are the paths that aliases,
///     globs and warnings add to the listing.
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
///     Runs the collector on one crate and fails if it does not return within the bound.
/// Why:
///     A cyclic synthetic crate without its guard must fail instead of hanging the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectWithinBound(krate: Crate): CollectedFunctionPaths {
///   const [tx, rx] = channel();
///   spawn(() => tx.send(collectPublicFunctionPaths(krate, FIXTURE_JSON_PATH)));
///   const result = rx.recvTimeout(CYCLE_WAIT_MILLIS);
///   if (result === timeout) throw new Error('traversal did not terminate');
///   return result.unwrap();
/// }
/// ```
fn collect_within_bound(krate: Crate) -> CollectedFunctionPaths {
    // `channel` passes the collector result from the worker thread back to the control.
    let (sender, receiver) = mpsc::channel();
    // `spawn` moves the crate into a worker so the control can stop waiting on a cycle.
    thread::spawn(move || {
        let result: Result<CollectedFunctionPaths, CliError> =
            collect_public_function_paths(&krate, Path::new(FIXTURE_JSON_PATH));
        // `is_err` ignores a receiver that already timed out and dropped.
        if sender.send(result).is_err() {
            return;
        }
    });
    // `recv_timeout` waits at most the named bound for the worker's result.
    let received = receiver
        .recv_timeout(Duration::from_millis(CYCLE_WAIT_MILLIS))
        .expect("cyclic traversal must finish within the bound");
    // `expect` unwraps the collector's successful result.
    return received.expect("the synthetic crate has a usable root module");
}

/// What:
///     Checks public functions,
///     skipped private,
///     unsafe and keyword items,
///     aliases,
///     globs,
///     external functions and unfollowed re-export warnings.
/// Why:
///     Every traversal branch changes the visible path list or the warning list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = collectPublicFunctionPaths(krate, FIXTURE_JSON_PATH);
/// expect(result.paths).toEqual([...]);
/// expect(result.warnings).toEqual([...]);
/// ```
#[test]
fn public_functions_and_reexports_are_listed_and_unfollowed_reexports_warn() {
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
                Id(18),
                Id(19),
                Id(20),
                Id(21),
                Id(22),
                Id(23),
                Id(24),
                Id(26),
                Id(27),
                Id(28),
                Id(29),
                Id(30),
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
    // A glob at a missing target and an external module alias each produce one warning.
    index.insert(Id(20), use_item(20, "glob_missing", Some(98), true));
    index.insert(Id(21), use_item(21, "external_module", Some(96), false));
    // A non-function external item adds no path and no re-export warning.
    index.insert(Id(22), use_item(22, "external_type", Some(97), false));
    // A direct function named by a keyword needs raw syntax and is left out.
    index.insert(Id(23), function_item(23, Some("match"), Visibility::Public));
    // A module named by a keyword cannot appear in a written path and is left out.
    index.insert(
        Id(24),
        module_item(24, Some("match"), Visibility::Public, vec![Id(25)], false),
    );
    index.insert(
        Id(25),
        function_item(25, Some("inside_keyword"), Visibility::Public),
    );
    // An unsafe function and its alias cannot be called and are left out.
    index.insert(Id(26), unsafe_function_item(26, "unsafe_fn"));
    index.insert(Id(27), use_item(27, "unsafe_alias", Some(26), false));
    // A keyword-named function re-exported under a normal alias is callable.
    index.insert(Id(28), function_item(28, Some("type"), Visibility::Public));
    index.insert(Id(29), use_item(29, "raw_alias", Some(28), false));
    // A non-function external item adds nothing to the listing.
    index.insert(Id(30), use_item(30, "external_type", Some(97), false));
    // An unnamed module and an unnamed function add no path a caller can write.
    index.insert(
        Id(18),
        module_item(18, None, Visibility::Public, Vec::new(), false),
    );
    index.insert(Id(19), function_item(19, None, Visibility::Public));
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
        Id(96),
        ItemSummary {
            crate_id: 1,
            path: vec![String::from("other_crate"), String::from("external_module")],
            kind: ItemKind::Module,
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
    // `expect` unwraps the collected paths and warnings for comparison.
    let collected: CollectedFunctionPaths =
        collect_public_function_paths(&krate, Path::new(FIXTURE_JSON_PATH))
            .expect("the synthetic crate has a usable root module");
    assert_eq!(
        collected.paths,
        vec![
            String::from("alias"),
            String::from("external_fn"),
            String::from("glob_fn"),
            String::from("module::nested"),
            String::from("module_alias::nested"),
            String::from("raw_alias"),
            String::from("root_fn"),
        ]
    );
    assert_eq!(
        collected.warnings,
        vec![
            String::from(
                "cannot follow glob re-export `synthetic::source::*` in the crate root: its target module is outside this crate, so functions it re-exports are not listed"
            ),
            String::from(
                "cannot follow module re-export `external_module` (from `synthetic::source`) in the crate root: its target module is outside this crate, so functions it re-exports are not listed"
            ),
        ]
    );
}

/// What:
///     Checks that a module's glob of its parent lists the parent's callable functions.
/// Why:
///     `sub::plain` is callable through `pub use super::*`
///     and must appear even though the parent is an ancestor module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = collectPublicFunctionPaths(parentGlobCrate, FIXTURE_JSON_PATH);
/// expect(result.paths).toEqual(['child::parent_fn', 'parent_fn']);
/// ```
#[test]
fn a_modules_glob_of_its_parent_lists_parent_functions() {
    // `HashMap::new()` creates the root module and its child module.
    let mut index: HashMap<Id, Item> = HashMap::new();
    index.insert(
        Id(0),
        module_item(
            0,
            Some("synthetic_crate"),
            Visibility::Public,
            vec![Id(1), Id(2)],
            true,
        ),
    );
    // The child module glob-imports its parent crate root.
    index.insert(
        Id(1),
        module_item(1, Some("child"), Visibility::Public, vec![Id(3)], false),
    );
    index.insert(
        Id(2),
        function_item(2, Some("parent_fn"), Visibility::Public),
    );
    index.insert(Id(3), use_item(3, "super", Some(0), true));
    // `crate_document` wraps the parent-glob crate.
    let krate: Crate = crate_document(index, HashMap::new());
    // `expect` unwraps the collected listing.
    let collected: CollectedFunctionPaths =
        collect_public_function_paths(&krate, Path::new(FIXTURE_JSON_PATH))
            .expect("the synthetic crate has a usable root module");
    assert_eq!(
        collected.paths,
        vec![String::from("child::parent_fn"), String::from("parent_fn")]
    );
    assert!(collected.warnings.is_empty());
}

/// What:
///     Checks that self-referential and mutual glob cycles terminate within a bound.
/// Why:
///     A cyclic re-export must not loop forever or run out of memory,
///     and the control fails quickly if the cycle guards are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(collectWithinBound(selfReferential).paths).toEqual([]);
/// expect(collectWithinBound(mutualGlob).paths).toEqual(['b_fn', 'root_fn']);
/// ```
#[test]
fn cyclic_reexports_terminate_within_a_bounded_time() {
    // First, a module that lists itself as a public child.
    let mut self_index: HashMap<Id, Item> = HashMap::new();
    self_index.insert(
        Id(0),
        module_item(
            0,
            Some("synthetic_crate"),
            Visibility::Public,
            vec![Id(1)],
            true,
        ),
    );
    self_index.insert(
        Id(1),
        module_item(1, Some("looping"), Visibility::Public, vec![Id(1)], false),
    );
    // `crate_document` wraps the self-referential crate.
    let self_crate: Crate = crate_document(self_index, HashMap::new());
    // `collect_within_bound` fails if the self-reference loops forever.
    let self_result: CollectedFunctionPaths = collect_within_bound(self_crate);
    assert!(self_result.paths.is_empty());

    // Second, a root module and a child module that glob-import each other.
    let mut mutual_index: HashMap<Id, Item> = HashMap::new();
    mutual_index.insert(
        Id(0),
        module_item(
            0,
            Some("synthetic_crate"),
            Visibility::Public,
            vec![Id(3), Id(4)],
            true,
        ),
    );
    mutual_index.insert(
        Id(1),
        module_item(
            1,
            Some("child"),
            Visibility::Public,
            vec![Id(2), Id(5)],
            false,
        ),
    );
    mutual_index.insert(Id(2), function_item(2, Some("b_fn"), Visibility::Public));
    mutual_index.insert(Id(3), function_item(3, Some("root_fn"), Visibility::Public));
    mutual_index.insert(Id(4), use_item(4, "child", Some(1), true));
    mutual_index.insert(Id(5), use_item(5, "super", Some(0), true));
    // `crate_document` wraps the mutual-glob crate.
    let mutual_crate: Crate = crate_document(mutual_index, HashMap::new());
    // `collect_within_bound` fails if the mutual globs loop forever.
    let mutual_result: CollectedFunctionPaths = collect_within_bound(mutual_crate);
    assert_eq!(
        mutual_result.paths,
        vec![String::from("b_fn"), String::from("root_fn")]
    );
}

/// What:
///     Checks that missing root and non-module root errors name the rustdoc JSON file.
/// Why:
///     A malformed document needs a message naming which file was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => collectPublicFunctionPaths(empty, FIXTURE_JSON_PATH)).toThrow(FIXTURE_JSON_PATH);
/// expect(() => collectPublicFunctionPaths(useRoot, FIXTURE_JSON_PATH)).toThrow(FIXTURE_JSON_PATH);
/// ```
#[test]
fn a_missing_or_non_module_root_is_refused_naming_the_json_file() {
    // An empty index has no item for the root id.
    let missing_root: Crate = crate_document(HashMap::new(), HashMap::new());
    let missing_error = collect_public_function_paths(&missing_root, Path::new(FIXTURE_JSON_PATH))
        .expect_err("a missing root item is refused");
    let missing_message: String = missing_error.to_string();
    assert!(
        missing_message.contains("has no item for its root module"),
        "the refusal names the missing root: {missing_message}"
    );
    assert!(
        missing_message.contains(FIXTURE_JSON_PATH),
        "the refusal names the JSON file: {missing_message}"
    );
    // A root item of another kind cannot hold module children.
    let mut non_module_index: HashMap<Id, Item> = HashMap::new();
    non_module_index.insert(Id(0), use_item(0, "root", Some(1), false));
    let non_module_root: Crate = crate_document(non_module_index, HashMap::new());
    let non_module_error =
        collect_public_function_paths(&non_module_root, Path::new(FIXTURE_JSON_PATH))
            .expect_err("a non-module root item is refused");
    let non_module_message: String = non_module_error.to_string();
    assert!(
        non_module_message.contains("has its root item as a non-module"),
        "the refusal names the non-module root: {non_module_message}"
    );
    assert!(
        non_module_message.contains(FIXTURE_JSON_PATH),
        "the refusal names the JSON file: {non_module_message}"
    );
}
