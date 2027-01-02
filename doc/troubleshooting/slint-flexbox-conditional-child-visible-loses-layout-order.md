# Slint 1.20.0 puts a conditional FlexboxLayout child with visible in the wrong column

Tool:
Slint 1.20.0 from git.
The desktop player compiles `Aquaticat/slint` at
`0a499eeced5befb255fa4129d2a3e7a8a6afca16` (`music-player` in `rust-catalog.toml:224-231`).
The same fixture was also run against `slint-ui/slint` `master` at
`7fe9d64d731f5fd24e2cb570358d9eea992aa238` (2027-01-01).
Both revisions behave the same way and have the same source lines cited in `Root cause`.

## Symptom

A direct child of a `FlexboxLayout` written as a conditional element,
and also carrying a `visible` binding,
loses its `layout-order` value.
The layout solver sees order 0 instead of the written value and places the child in another column.

In `package/music-player/desktop-app/ui/app_window.slint`,
commit `0748a32a752` gave the conditional `FirstRunPane` child a `visible` line;
the current file at line 1033 has the condition in the `if` instead.
With the line back,
the wide player's child reads:

```slint
// package/music-player/desktop-app/ui/app_window.slint:1033 (current, with the visible line at 0748a32a752)
if root.first-run-state != 0 && (root.route == 0 || root.covered-pane-stays-accessible) : FirstRunPane {
    visible: root.route == 0 || root.covered-pane-stays-accessible;
    layout-order: 4;
```

Commit `c25c7f848be` records the two desktop tests `the_wide_first_run_pane_meets_the_track_header_and_the_window_foot`
and `the_message_starts_on_the_first_track_titles_left_edge_and_middle_at_every_title_size`
as red with that `visible` line and green with the condition moved into the `if`.
In this investigation,
running the current `AppWindow` on Slint's testing backend at 900 by 600,
with `first-run-state` set to 1 and that `visible` line added to a scratch copy,
measured the pane at `(0, 56, 450, 544)` instead of `(450, 56, 450, 544)`.
Its `FirstRunPane::words` started at x 0 instead of x 450.
The sibling track header moved from `(450, 0)` to `(450, 544)`,
and the left column's picker and deck moved from x 0 to x 450.

Removing the `visible` binding,
or moving its condition into the `if` as commit `c25c7f848be` did,
restores the right pane at `(450, 56, 450, 544)`.

The smallest fixture that shows the failure is:

```slint
// flexbox_conditional_visible.slint
export component SlintFlexboxConditionalVisible inherits Window {
    in property <bool> show: false;
    width: 200px;
    height: 100px;
    FlexboxLayout {
        width: 100%;
        height: 100%;
        flex-direction: column;
        flex-wrap: wrap;
        alignment: start;
        cross-axis-alignment: start;
        cross-axis-line-alignment: start;
        spacing: 0px;
        left-top := Rectangle { layout-order: 0; width: 100px; height: 20px; background: #ff0000; }
        left-mid := Rectangle { layout-order: 1; width: 100px; height: 30px; background: #00ff00; }
        left-bottom := Rectangle { layout-order: 2; width: 100px; height: 50px; background: #0000ff; }
        right-top := Rectangle { layout-order: 3; width: 100px; height: 20px; background: #00ffff; }
        if root.show : alpha := Rectangle {
            visible: root.show;
            layout-order: 4;
            width: 100px;
            height: 80px;
            background: #ffff00;
        }
    }
}
```

Run on Slint's testing backend at both revisions,
with `show` set to true after the window is shown,
the conditional `alpha` cell sits at `(0, 20, 100, 80)`,
the first column's slot instead of its right-hand slot `(100, 20, 100, 80)`.
The sibling cells land at `(100, 0)`,
`(100, 30)` and `(100, 80)`.

The failure needs all of these at once:

- a `FlexboxLayout`,
- a direct child that is a conditional element (`if ... :`),
- a `visible` binding on that child,
  whether an expression or the literal `true`,
- an element id whose name sorts before the string `layout-order`:
  an explicit id such as `alpha` does this,
  and so does an implicit id taken from the type name,
  such as `firstrunpane-9` for `FirstRunPane` with no `:=` id.

Patterns that do not fail:
an unconditional child with `visible` stays in its cell,
a conditional child with no `visible` binding stays in its cell,
and a conditional child with `visible` whose id sorts after `layout-order` (`zebra`) stays in its cell.

## Root cause

The initial reading was that `inject_element_as_repeated_element` makes `layout-order` survive,
because it copies `layout-order` and `cross-axis-self-alignment` from the injected wrapper to the old root.
That reading was wrong:
the copy is made as a two-way alias,
and a subsequent pass folds the alias away under a mangled name,
leaving the wrapper with no property named `layout-order`.

The walk through Slint's compiler at `7fe9d64d731f5fd24e2cb570358d9eea992aa238` follows.
The same line numbers and code are at `0a499eeced5befb255fa4129d2a3e7a8a6afca16`.

First,
the `visible` pass sees a repeated child (a conditional element is a repeated element).
It creates a `Clip` wrapper around the child's root and injects that wrapper as the repeated root.
Source:
[`internal/compiler/passes/visible.rs`, lines 81 to 91](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/visible.rs#L81-L91):

```rust
// internal/compiler/passes/visible.rs:81
for mut child in old_children {
    if child.borrow().repeated.is_some() {
        let root_elem = child.borrow().base_type.as_component().root_element.clone();
        if has_visible_binding(&root_elem) {
            let clip_elem = create_visibility_element(&root_elem, &clip_type);
            object_tree::inject_element_as_repeated_element(&child, clip_elem.clone());
```

`inject_element_as_repeated_element` links the wrapper's per-item properties to the old root
with `BindingExpression::new_two_way`.
Source:
[`internal/compiler/object_tree.rs`, lines 4620 to 4633](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/object_tree.rs#L4620-L4633):

```rust
// internal/compiler/object_tree.rs:4620
// The item-info accessors read the per-item layout properties from the repeated
// root (now the wrapper). Link them to the inner element that still carries the
// bindings (and the layout's captured references keeping them alive), rather
// than moving them, which would leave those references dangling.
for prop in ["layout-order", "cross-axis-self-alignment"].iter() {
    if old_root.borrow().binding(prop).is_some() {
        new_root.borrow_mut().set_binding(
            SmolStr::new_static(prop),
            BindingExpression::new_two_way(
                NamedReference::new(old_root, SmolStr::new_static(prop)).into(),
            ),
        );
    }
}
```

Instrumenting that function on the player's pane printed the copy working:
the old root had `layout-order` with `has_some=true`,
its expression was `Cast { from: NumberLiteral(4.0, None), to: Int32 }`,
and after `set_binding` the wrapper had a `two_way_bindings` entry with expression `Invalid`.
The generated repeated component still ended with `layout_order : 0f64 as _`.
So the failure is not the missing copy at injection.

Next,
`unique_id::assign_unique_id` gives every element an id.
An element with no explicit id gets one from its base type,
lowercased,
followed by a counter.
Source:
[`internal/compiler/passes/unique_id.rs`, lines 23 to 33](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/unique_id.rs#L23-L33):

```rust
// internal/compiler/passes/unique_id.rs:28
let old_id = if !elem_mut.id.is_empty() {
    elem_mut.id.clone()
} else {
    elem_mut.base_type.to_smolstr().to_ascii_lowercase().into()
};
elem_mut.id = format_smolstr!("{}-{}", old_id, count);
```

The passes run in this order:
`visible::handle_visible` at line 259,
then `unique_id::assign_unique_id` at line 298,
then `move_declarations::move_declarations` at line 312,
then `remove_aliases::remove_aliases` at line 315.
Source:
[`internal/compiler/passes.rs`, lines 259 to 315](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes.rs#L259-L315).

`move_declarations` moves a non-root element's declared properties,
and their bindings,
onto the component root (which for the repeated component is the injected `Clip` wrapper),
renaming each property to `<element-id>-<property>`.
Source:
[`internal/compiler/passes/move_declarations.rs`, lines 103 to 112](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L103-L112),
[lines 204 to 209](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L204-L209),
and [lines 214 to 227](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L214-L227):

```rust
// internal/compiler/passes/move_declarations.rs:214
fn fixup_reference(nr: &mut NamedReference, renames: &RenameMap) {
    let e = nr.element();
    let parent_component = e.borrow().enclosing_component.upgrade().unwrap();
    if !Rc::ptr_eq(&e, &parent_component.root_element)
        && e.borrow().property_declarations.contains_key(nr.name())
    {
        *nr =
            NamedReference::new(&parent_component.root_element, moved_name(renames, &e, nr.name()));
    }
}

fn map_name(e: &ElementRc, s: &SmolStr) -> SmolStr {
    format_smolstr!("{}-{}", e.borrow().id, s)
}
```

For the failing fixture,
the old root's element id is `alpha-<counter>` (in the player it is `firstrunpane-9`),
so its moved binding lands on the `Clip` root as `alpha-<counter>-layout-order`
(and `firstrunpane-9-layout-order`).
The wrapper's own `layout-order` alias from `inject_element_as_repeated_element` is now in the same property set.

`remove_aliases` picks one master per property set by `canonical_order`,
then removes the other members and merges their bindings into the master.
Source:
[`internal/compiler/passes/remove_aliases.rs`, lines 290 to 320](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L290-L320),
[lines 363 to 378](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L363-L378),
and [lines 561 to 568](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L561-L568):

```rust
// internal/compiler/passes/remove_aliases.rs:303
let Some(best) = set.iter().min_by_key(|x| canonical_order(x)).cloned() else { continue };
```

```rust
// internal/compiler/passes/remove_aliases.rs:561
/// The sort key of a property among the properties of its set: the lowest is the best to keep.
fn canonical_order(x: &NamedReference) -> (bool, bool, bool, SmolStr, SmolStr) {
    let element = x.element();
    let element = element.borrow();
    let is_declaration = element.property_declarations.contains_key(x.name());
    let is_global_alias = declaration_aliases_global(&element, x.name());
    (!is_in_global(x), !is_global_alias, is_declaration, element.id.clone(), x.name().clone())
}
```

Both candidates live on the same wrapper element,
so their element ids tie and the last tuple field decides:
the property name.
`"alpha-<counter>-layout-order"` and `"firstrunpane-9-layout-order"` sort before `"layout-order"`,
because `a` and `f` sort before `l`.
The master is the mangled name,
and `remove_alias` deletes the binding and declaration of plain `layout-order`.
Those names sort the other way for `right-rest-9-layout-order` or `zebra-9-layout-order`,
so plain `layout-order` stays the master there and the layout works.

After that,
LLR lowering asks the repeated component root for a property named exactly `layout-order` through `binding_reference`,
which only looks up that exact name.
Source:
[`internal/compiler/llr/lower_to_item_tree.rs`, lines 951 to 971](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/llr/lower_to_item_tree.rs#L951-L971)
and [`internal/compiler/layout.rs`, lines 646 to 671](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/layout.rs#L646-L671):

```rust
// internal/compiler/llr/lower_to_item_tree.rs:951
if root_elem.borrow().child_of_flexbox {
    let has_flex_binding = ["cross-axis-self-alignment", "layout-order"]
        .iter()
        .any(|name| crate::layout::binding_reference(root_elem, name).is_some());
```

The binding is gone under that name,
so the getter returns `None`,
and the repeated item-info builder falls back to `0`.
Source:
[`internal/compiler/llr/lower_layout_expression.rs`, lines 2235 to 2245](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/llr/lower_layout_expression.rs#L2235-L2245):

```rust
// internal/compiler/llr/lower_layout_expression.rs:2239
let prop_ref = |name: &'static str| -> Option<llr_Expression> {
    crate::layout::binding_reference(element, name)
        .map(|nr| llr_Expression::PropertyReference(ctx.map_property_reference(&nr)))
};

let align_self = prop_ref("cross-axis-self-alignment").unwrap_or_else(default_align_self);
let order = prop_ref("layout-order").unwrap_or(llr_Expression::NumberLiteral(0.0));
```

With order 0,
the conditional child ties with the first `layout-order: 0` cell and is placed after it in the same column,
before the cells with orders 1 and higher.

## Verification

Both revisions were run with the fixture in `Symptom` on Slint's headless testing backend.
A scratch crate used:

- `slint-build`,
  `slint` and `i-slint-backend-testing` from the revision under test;
- `slint-build` compiling the fixture with `debug_info` enabled;
- Rust code that creates the component,
  calls `show()`,
  sets `show` to `true`,
  and reads `ElementHandle::find_by_element_id(...).absolute_position()` and `size()`.

Commands used to record the revisions:

```toml
# Cargo.toml dependency line for our revision
slint = { git = "https://github.com/Aquaticat/slint", rev = "0a499eeced5befb255fa4129d2a3e7a8a6afca16", default-features = false, features = ["std", "compat-1-2", "renderer-software"] }
# Cargo.toml dependency line for Slint's main branch on 2027-01-02
slint = { git = "https://github.com/slint-ui/slint", rev = "7fe9d64d731f5fd24e2cb570358d9eea992aa238", default-features = false, features = ["std", "compat-1-2", "renderer-software"] }
```

Measured positions at `Aquaticat/slint` `0a499eeced5befb255fa4129d2a3e7a8a6afca16`:

```text
=== SlintFlexboxConditionalVisible
left-top: x=0 y=0 w=100 h=20
left-mid: x=100 y=0 w=100 h=30
left-bottom: x=100 y=30 w=100 h=50
right-top: x=100 y=80 w=100 h=20
alpha: x=0 y=20 w=100 h=80
=== SlintFlexboxConditionInIf
left-top: x=0 y=0 w=100 h=20
left-mid: x=0 y=20 w=100 h=30
left-bottom: x=0 y=50 w=100 h=50
right-top: x=100 y=0 w=100 h=20
alpha: x=100 y=20 w=100 h=80
=== SlintFlexboxConditionAfterOrderId
left-top: x=0 y=0 w=100 h=20
left-mid: x=0 y=20 w=100 h=30
left-bottom: x=0 y=50 w=100 h=50
right-top: x=100 y=0 w=100 h=20
zebra: x=100 y=20 w=100 h=80
```

The second component is the same fixture with its condition in `if root.show && root.show` and no `visible` line.
The third is the same fixture with the element id `zebra` instead of `alpha`.

Measured positions at `slint-ui/slint` `7fe9d64d731f5fd24e2cb570358d9eea992aa238`:

```text
=== SlintFlexboxConditionalVisible
left-top: x=0 y=0 w=100 h=20
left-mid: x=100 y=0 w=100 h=30
left-bottom: x=100 y=30 w=100 h=50
right-top: x=100 y=80 w=100 h=20
alpha: x=0 y=20 w=100 h=80
=== SlintFlexboxConditionInIf
left-top: x=0 y=0 w=100 h=20
left-mid: x=0 y=20 w=100 h=30
left-bottom: x=0 y=50 w=100 h=50
right-top: x=100 y=0 w=100 h=20
alpha: x=100 y=20 w=100 h=80
=== SlintFlexboxConditionAfterOrderId
left-top: x=0 y=0 w=100 h=20
left-mid: x=0 y=20 w=100 h=30
left-bottom: x=0 y=50 w=100 h=50
right-top: x=100 y=0 w=100 h=20
zebra: x=100 y=20 w=100 h=80
```

A second run on the desktop player's `AppWindow` on the same backend at 900 by 600,
with `first-run-state` set to 1,
measured `FirstRunPane` at `(450, 56, 450, 544)` on the current interface
and `(0, 56, 450, 544)` when the `visible` line was added back to a scratch copy of `app_window.slint`.
No player file was changed by this investigation.

## Verified workarounds

Put the visibility condition into the `if` condition and remove `visible` from the conditional child.
The player does this at `c25c7f848be`:

```slint
// package/music-player/desktop-app/ui/app_window.slint:1033
if root.first-run-state != 0 && (root.route == 0 || root.covered-pane-stays-accessible) : FirstRunPane {
    ...
}
```

Measured result:
`alpha` is at `(100, 20, 100, 80)` on both Slint revisions,
and the player's `FirstRunPane` is at `(450, 56, 450, 544)`.
Tradeoff:
a hidden child is no longer instantiated at all,
so its internal state and its `init`/destroy lifecycle change when the condition flips;
if a child must stay alive while hidden,
this form cannot express that and a different construction is needed.
For this pane that state change is desired:
the hidden pane should take no place and own no focus.

Name a conditional child whose id sorts after `layout-order`.
The id `zebra` instead of `alpha` works,
measured at `(100, 20, 100, 80)` on both revisions.
Tradeoff:
this relies on a lexicographic accident in `canonical_order`,
and renaming the element or changing its type name can bring the bug back invisibly.
Do not use this as a design rule;
it is recorded because it isolates the cause and serves as a control.

## What does not work

- Keeping `visible` on a conditional child whose id sorts before `layout-order`.
  Measured failing cases include an expression `visible: root.show`,
  the constant `visible: true`,
  and the player's implicit id `firstrunpane-9`.
- Expecting `inject_element_as_repeated_element` to keep `layout-order` readable on the wrapper.
  The function does create the two-way binding,
  but `remove_aliases` removes the plain `layout-order` member when the mangled member sorts first.
- Removing `visible` without putting its condition into the `if`:
  that keeps the element alive unconditionally,
  so the hidden pane would still occupy its flex slot and take input.
- Adding `visible` to an unconditional sibling child does not break that sibling's order,
  because the `visible` pass only injects the repeated-root wrapper for repeated children.

## Upstream filing decision

`.out-of-scope/` has no Slint entry,
so the filing check applies.
Nothing is filed,
commented on or offered at Slint,
and no fork branch is pushed:
by the project's decision nothing goes to Slint before the next alpha is out.
This page is the audit record and the draft is **do not file as-is**.

Duplicate and work-in-progress searches run on 2027-01-02 against `slint-ui/slint`:

- `gh search issues --repo slint-ui/slint "layout-order visible"` returned no results.
- `gh search issues --repo slint-ui/slint "FlexboxLayout visible conditional"` returned no results.
- `gh search issues --repo slint-ui/slint "visible FlexboxLayout"` returned no results.
- `gh search issues --repo slint-ui/slint "layout-order"` returned #13504, #15659 and #7841 among others;
  #12795 (`Per-item properties in FlexboxLayout`) and #407 are the nearest layout reports;
  #407 is `layouting constraints not respected for items in if or for`;
  and neither describes a `visible` binding on a conditional FlexboxLayout child losing its order.
- `gh search prs --repo slint-ui/slint "layout-order"` returned #15658 and unrelated open pull requests;
  none names this compiler path or this symptom.
- No branch,
  pull request or comment claiming a fix for this symptom was found in those searches.
- `CONTRIBUTING.md` welcomes issues and pull requests,
  asks big features to be discussed first,
  and has no rule against AI-assisted reports in the text read.
- Trust-system search:
  `gh search code --repo slint-ui/slint "VOUCHED"` returned nothing;
  check the live repository rules again on the day of any filing.

The six-constraint check:

1.  It is upstream's fault:
    yes.
    The compiler in `slint-ui/slint` main at `7fe9d64d731f5fd24e2cb570358d9eea992aa238` reproduces the wrong placement,
    and the losing code is in upstream's `visible`,
    `move_declarations`,
    `remove_aliases` and LLR lowering passes.
2.  Upstream can fix it:
    yes.
    The compiler already has the wrapper and the binding;
    keeping the wrapper's plain `layout-order` name,
    or preventing the alias merge from choosing the mangled moved name,
    is a local compiler change rather than an architectural limit.
3.  Upstream supports the use case:
    yes.
    `FlexboxLayout`,
    conditional children,
    `visible` and `layout-order` are public language features;
    `layout-order` is documented in `internal/compiler/builtin_elements.rs:2910-2921` at both revisions.
4.  Upstream welcomes contributions:
    yes.
    `CONTRIBUTING.md` invites issues and pull requests and places no AI ban in the text read;
    the trust-list search in this section returned nothing.
5.  Upstream is likely to fix it:
    not shown to lean no.
    No matching issue was found,
    and no maintainer declined this behavior in the material read;
    #407 is a different old layout report.
6.  Minimal fix prototyped:
    no.
    No prototype patch was attempted because the project decision defers Slint work until after the next alpha,
    and no fork branch is pushed;
    the audit therefore remains incomplete on this constraint by project choice.

Risk to a poster:
filing would put the poster's account in front of Slint's maintainers,
with the ordinary public-repository exposure and possible trust or blocklist effects.
Filing is the poster's decision;
this page makes no filing recommendation while the project decision is in force.

Draft issue for a future filing:

~~~md
Title: Conditional child of a FlexboxLayout with a visible binding loses its layout-order

Labels: a:compiler, bug

A conditional child of a `FlexboxLayout` whose element id sorts before `layout-order`
and that also has a `visible` binding gets layout order 0 instead of its written value.
The flexbox then places the child in another column.

Minimal reproduction (run on Slint main 7fe9d64d731f5fd24e2cb570358d9eea992aa238 and on Aquaticat/slint 0a499eeced5befb255fa4129d2a3e7a8a6afca16, with show set to true after show()):

```slint
export component SlintFlexboxConditionalVisible inherits Window {
    in property <bool> show: false;
    width: 200px;
    height: 100px;
    FlexboxLayout {
        width: 100%;
        height: 100%;
        flex-direction: column;
        flex-wrap: wrap;
        alignment: start;
        cross-axis-alignment: start;
        cross-axis-line-alignment: start;
        spacing: 0px;
        left-top := Rectangle { layout-order: 0; width: 100px; height: 20px; background: #ff0000; }
        left-mid := Rectangle { layout-order: 1; width: 100px; height: 30px; background: #00ff00; }
        left-bottom := Rectangle { layout-order: 2; width: 100px; height: 50px; background: #0000ff; }
        right-top := Rectangle { layout-order: 3; width: 100px; height: 20px; background: #00ffff; }
        if root.show : alpha := Rectangle {
            visible: root.show;
            layout-order: 4;
            width: 100px;
            height: 80px;
            background: #ffff00;
        }
    }
}
```

Measured with the testing backend after show and setting show = true:
`alpha` is at x=0 y=20 instead of x=100 y=20.
Moving the visibility condition into the `if` or renaming the id to `zebra` gives x=100 y=20.

Source trace:

- [`internal/compiler/passes/visible.rs:81-91`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/visible.rs#L81-L91) wraps the repeated child root in a `Clip` (`inject_element_as_repeated_element`).
- [`internal/compiler/object_tree.rs:4620-4633`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/object_tree.rs#L4620-L4633) links `layout-order` and `cross-axis-self-alignment` from the wrapper to the old root with `BindingExpression::new_two_way`.
- [`internal/compiler/passes.rs:259-315`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes.rs#L259-L315) runs `visible::handle_visible`, then `unique_id::assign_unique_id`, then `move_declarations::move_declarations`, then `remove_aliases::remove_aliases`.
- [`internal/compiler/passes/unique_id.rs:23-33`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/unique_id.rs#L23-L33) names an id-less element from its lowercase type name plus a counter.
- [`internal/compiler/passes/move_declarations.rs:103-112`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L103-L112), [`204-209`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L204-L209) and [`214-227`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/move_declarations.rs#L214-L227) moves the old root's `layout-order` declaration onto the `Clip` root as `<element-id>-layout-order` and rewrites references.
- [`internal/compiler/passes/remove_aliases.rs:290-320`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L290-L320), [`363-378`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L363-L378) and [`561-568`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/passes/remove_aliases.rs#L561-L568) picks the master of the alias set by `canonical_order`; when both properties are on the `Clip` root, the property name breaks the tie, and `alpha-<counter>-layout-order` or `firstrunpane-9-layout-order` sorts before `layout-order`. The plain `layout-order` binding is removed.
- [`internal/compiler/llr/lower_to_item_tree.rs:951-971`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/llr/lower_to_item_tree.rs#L951-L971) and [`internal/compiler/layout.rs:646-671`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/layout.rs#L646-L671) look up the exact name `layout-order` on the repeated component root and find no binding.
- [`internal/compiler/llr/lower_layout_expression.rs:2235-2245`](https://github.com/slint-ui/slint/blob/7fe9d64d731f5fd24e2cb570358d9eea992aa238/internal/compiler/llr/lower_layout_expression.rs#L2235-L2245) falls back to order 0.

Suggested fix:
keep the wrapper's plain `layout-order` property as the canonical one when the moved declaration and the injected wrapper alias meet,
or have `inject_element_as_repeated_element` carry the binding expression on the wrapper under a name that `remove_aliases` cannot rename away from `layout-order`.
The same path handles box layouts through `layout_order_for_repeated`, so both should be checked.
~~~
