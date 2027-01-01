//! What:
//!  The identity of a resolved callee and the replacement the help names for it.
//!  A callee is matched by the compiler's definition path (its crate and module segments),
//!  never by a name spelled in this crate's source.
//! Why:
//!  Some callees accept only a closure whose captured state has no other way in;
//!  a named function there fails to compile with E0434,
//!  so the rule must leave the closure alone.
//!  Other callees have a form without a closure that does the same or less work,
//!  and the help names that form for the callee it stands at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Replacement = 'search-by-key' | 'step-by' | 'list-of-keys' | 'one-pass' | 'let-else' | 'match-option' | 'loop-over-all' | 'map-into-collection' | 'unknown';
//! function isClosureOnly(defId: DefId): boolean;
//! function replacementFor(defId: DefId, closure: Expr): Replacement;
//! ```

/// Import the definition identifier type of a callee.
use rustc_hir::def_id::DefId;
/// Import the compiler's high-level IR node types for walking an iterator chain.
use rustc_hir::{
    Expr,
    ExprKind,
    Node,
};
/// Import the lint context that gives access to the compiler's definition paths.
use rustc_lint::LateContext;

/// What:
///  The replacement the help names for a closure at a known callee.
///  `#[derive(Clone, Copy, Debug, Eq, PartialEq)]` lets values be copied and compared like TS string-literal unions.
/// Why:
///  Each callee shape has its own fastest closure-free form;
///  `Unknown` keeps the old named-function advice but says the replacement must do no more work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Replacement = 'search-by-key' | 'step-by' | 'list-of-keys' | 'one-pass' | 'let-else' | 'match-option' | 'loop-over-all' | 'map-into-collection' | 'unknown';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Replacement {
    /// A search over sorted items by a key,
    /// such as `slice::partition_point`.
    SearchByKey,
    /// An ordered map thinned by `retain`,
    /// such as `BTreeMap::retain`.
    StepBy,
    /// A sort whose key comes from captured state,
    /// such as `slice::sort_by_key`.
    ListOfKeys,
    /// A list or map filtered in one pass,
    /// such as `Vec::retain`.
    OnePass,
    /// `Option::ok_or_else`.
    LetElse,
    /// `Option::map`.
    MatchOption,
    /// An iterator method that walks over every item,
    /// such as `Iterator::for_each`.
    LoopOverAll,
    /// `Iterator::map`,
    /// `filter_map` or `flat_map` feeding a collection.
    MapIntoCollection,
    /// A callee the rule has no special fast form for.
    Unknown,
}

/// What:
///  The names of the definition-path segments of `def_id`,
///  leaving out anonymous segments such as the `impl` that holds a method.
///  The crate root is also anonymous and so is left out too.
/// Why:
///  Compiler definition paths hold the same module and item names across a crate;
///  comparing the names with the crate name identifies the function without matching a local function's source name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathNames(defId: DefId): string[] {
///   return defPath(defId).data.flatMap((segment) => segment.name === undefined ? [] : [segment.name]);
/// }
/// ```
fn path_names(
    cx: &LateContext<'_>,
    def_id: DefId,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for segment in &cx.tcx.def_path(def_id).data {
        if let Some(name) = segment.data.get_opt_name() {
            names.push(name.to_string());
        }
    }
    return names;
}

/// What:
///  True when `names` equals `expected` name for name.
/// Why:
///  The path segments name the module chain and the item;
///  an exact comparison cannot confuse two different functions that share a last name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesAre(names: string[], expected: string[]): boolean {
///   return names.length === expected.length && names.every((name, index) => name === expected[index]);
/// }
/// ```
fn names_are(
    names: &[String],
    expected: &[&str],
) -> bool {
    if names.len() != expected.len() {
        return false;
    }
    for (name, wanted) in names.iter().zip(expected.iter()) {
        if name.as_str() != *wanted {
            return false;
        }
    }
    return true;
}

/// What:
///  True when `def_id` belongs to the standard library crates and its definition path ends in the `expected` names.
/// Why:
///  Standard-library functions can move between `core`,
///  `alloc` and `std`;
///  the crate check keeps a local function from matching,
///  and the segment check picks the function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSysrootPath(defId: DefId, expected: string[]): boolean {
///   return ['core', 'alloc', 'std'].includes(crateName(defId)) && namesAre(pathNames(defId), expected);
/// }
/// ```
fn sysroot_path_is(
    cx: &LateContext<'_>,
    def_id: DefId,
    expected: &[&str],
) -> bool {
    let crate_name: String = cx.tcx.crate_name(def_id.krate).to_string();
    if !matches!(crate_name.as_str(), "core" | "alloc" | "std") {
        return false;
    }
    return names_are(&path_names(cx, def_id), expected);
}

/// What:
///  True when `def_id` is the constructor of `std::panic::AssertUnwindSafe`.
/// Why:
///  `catch_unwind` is often written `catch_unwind(AssertUnwindSafe(|| ...))`;
///  the wrapper belongs to the same call as the closure,
///  so the placement must look through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAssertUnwindSafe(defId: DefId): boolean {
///   return isSysrootPath(defId, ['panic', 'unwind_safe', 'AssertUnwindSafe']);
/// }
/// ```
pub fn is_assert_unwind_safe(
    cx: &LateContext<'_>,
    def_id: DefId,
) -> bool {
    return sysroot_path_is(cx, def_id, &["panic", "unwind_safe", "AssertUnwindSafe"]);
}

/// What:
///  True when `def_id` is a callee that accepts only a closure carrying the caller's state.
///  The list is matched by the compiler's resolved definition path,
///  never by the source name alone.
/// Why:
///  `thread::scope`,
///  `Scope::spawn`,
///  `Builder::spawn_scoped` and `catch_unwind` pass no state argument;
///  a named function that reads a local fails with E0434,
///  and implementing `FnOnce` by hand needs unstable features.
///  Tokio's `AsyncFdReadyGuard::try_io` and `AsyncFd::try_io` pass only the descriptor,
///  so the same refusal applies to a closure that carries caller state.
///  The trial programs in `doc/decision/rust-closure-lint-dylint.md` record those compiler errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isClosureOnly(defId: DefId): boolean {
///   return isSysrootPath(defId, ['panic', 'catch_unwind'])
///     || isSysrootPath(defId, ['thread', 'scoped', 'scope'])
///     || isSysrootPath(defId, ['thread', 'scoped', 'spawn'])
///     || isSysrootPath(defId, ['thread', 'scoped', 'spawn_scoped'])
///     || isTokioPath(defId, ['io', 'async_fd', 'try_io'])
///     || isTokioPath(defId, ['io', 'async_fd', 'try_io_mut']);
/// }
/// ```
pub fn is_closure_only(
    cx: &LateContext<'_>,
    def_id: DefId,
) -> bool {
    if sysroot_path_is(cx, def_id, &["panic", "catch_unwind"])
        || sysroot_path_is(cx, def_id, &["thread", "scoped", "scope"])
        || sysroot_path_is(cx, def_id, &["thread", "scope"])
        || sysroot_path_is(cx, def_id, &["thread", "scoped", "spawn"])
        || sysroot_path_is(cx, def_id, &["thread", "scoped", "spawn_scoped"])
    {
        return true;
    }
    let crate_name: String = cx.tcx.crate_name(def_id.krate).to_string();
    if crate_name != "tokio" {
        return false;
    }
    let names: Vec<String> = path_names(cx, def_id);
    return names_are(&names, &["io", "async_fd", "try_io"])
        || names_are(&names, &["io", "async_fd", "try_io_mut"]);
}

/// What:
///  True when the iterator method call that holds `closure` feeds a `collect`,
///  `sum` or `extend` call.
/// Why:
///  Converting a whole block into a new collection with `map` inside a collecting chain
///  has a closure-free form as fast as the closure,
///  while a loop that pushes into a fresh vector was measured at 15 times the time for 16-bit samples.
///  The help names the fast form only where the chain actually collects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBeforeCollectingCall(closure: Expr): boolean {
///   let current = parentCallOf(closure);
///   while (true) {
///     const parent = parentExprOf(current);
///     if (parent is method call named collect or sum with receiver current) return true;
///     if (parent is method call named extend with receiver or argument current) return true;
///     if (parent is method call whose receiver is current) { current = parent; continue; }
///     return false;
///   }
/// }
/// ```
fn is_before_collecting_call<'tcx>(
    cx: &LateContext<'tcx>,
    closure: &'tcx Expr<'tcx>,
) -> bool {
    let Node::Expr(parent) = cx.tcx.parent_hir_node(closure.hir_id) else {
        return false;
    };
    let ExprKind::MethodCall(_, _, _, _) = parent.kind else {
        return false;
    };
    let mut current: &'tcx Expr<'tcx> = parent;
    loop {
        let Node::Expr(ancestor) = cx.tcx.parent_hir_node(current.hir_id) else {
            return false;
        };
        let ExprKind::MethodCall(segment, receiver, arguments, _) = ancestor.kind else {
            return false;
        };
        let name: String = segment.ident.name.to_string();
        let is_receiver: bool = receiver.hir_id == current.hir_id;
        let mut is_argument: bool = false;
        for argument in arguments {
            if argument.hir_id == current.hir_id {
                is_argument = true;
            }
        }
        if matches!(name.as_str(), "collect" | "sum") && is_receiver {
            return true;
        }
        if name == "extend" && (is_receiver || is_argument) {
            return true;
        }
        if !is_receiver {
            return false;
        }
        current = ancestor;
    }
}

/// What:
///  The replacement the help names for the resolved callee `def_id`.
/// Why:
///  The old help said "or with a loop" for every callee,
///  and agents wrote loops that did more work than the closure;
///  naming the form for the callee keeps the replacement as fast as the closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replacementFor(defId: DefId, closure: Expr): Replacement {
///   if (isSysrootPath(defId, ['slice', 'partition_point']) || isSysrootPath(defId, ['slice', 'binary_search_by'])) return 'search-by-key';
///   if (isSysrootPath(defId, ['collections', 'btree', 'map', 'retain'])) return 'step-by';
///   if (isSortCallee(defId)) return 'list-of-keys';
///   if (isRetainCallee(defId)) return 'one-pass';
///   if (isSysrootPath(defId, ['option', 'ok_or_else'])) return 'let-else';
///   if (isSysrootPath(defId, ['option', 'map'])) return 'match-option';
///   if (isForEachCallee(defId)) return 'loop-over-all';
///   if (isIteratorMapCallee(defId) && isBeforeCollectingCall(closure)) return 'map-into-collection';
///   return 'unknown';
/// }
/// ```
pub fn replacement_for<'tcx>(
    cx: &LateContext<'tcx>,
    def_id: DefId,
    closure: &'tcx Expr<'tcx>,
) -> Replacement {
    if sysroot_path_is(cx, def_id, &["slice", "partition_point"])
        || sysroot_path_is(cx, def_id, &["slice", "binary_search_by"])
    {
        return Replacement::SearchByKey;
    }
    if sysroot_path_is(cx, def_id, &["collections", "btree", "map", "retain"]) {
        return Replacement::StepBy;
    }
    if sysroot_path_is(cx, def_id, &["slice", "sort_by"])
        || sysroot_path_is(cx, def_id, &["slice", "sort_by_key"])
        || sysroot_path_is(cx, def_id, &["slice", "sort_unstable_by"])
        || sysroot_path_is(cx, def_id, &["slice", "sort_unstable_by_key"])
    {
        return Replacement::ListOfKeys;
    }
    if sysroot_path_is(cx, def_id, &["vec", "retain"])
        || sysroot_path_is(cx, def_id, &["collections", "vec_deque", "retain"])
        || sysroot_path_is(cx, def_id, &["collections", "hash", "map", "retain"])
        || sysroot_path_is(cx, def_id, &["collections", "hash", "set", "retain"])
    {
        return Replacement::OnePass;
    }
    if sysroot_path_is(cx, def_id, &["option", "ok_or_else"]) {
        return Replacement::LetElse;
    }
    if sysroot_path_is(cx, def_id, &["option", "map"]) {
        return Replacement::MatchOption;
    }
    if sysroot_path_is(
        cx,
        def_id,
        &["iter", "traits", "iterator", "Iterator", "for_each"],
    ) || sysroot_path_is(
        cx,
        def_id,
        &["iter", "traits", "iterator", "Iterator", "try_for_each"],
    ) {
        return Replacement::LoopOverAll;
    }
    if (sysroot_path_is(
        cx,
        def_id,
        &["iter", "traits", "iterator", "Iterator", "map"],
    ) || sysroot_path_is(
        cx,
        def_id,
        &["iter", "traits", "iterator", "Iterator", "filter_map"],
    ) || sysroot_path_is(
        cx,
        def_id,
        &["iter", "traits", "iterator", "Iterator", "flat_map"],
    )) && is_before_collecting_call(cx, closure)
    {
        return Replacement::MapIntoCollection;
    }
    return Replacement::Unknown;
}
