# Planning: at which stage of Slint's compiler the Compose generator reads a `.slint` file

**Written by Claude** on 2026-12-31T14:35:00-05:00.
Revised on 2026-12-31T15:44:00-05:00.
Unapproved and non-final:
a proposal for the owner to accept or change.
It answers the open point "At which stage of Slint's compiler the generator reads a file" of
[the generator's plan](compose-screens-from-slint-files.md),
and the layout questions left by D214.
It changes neither the plan page nor the decisions.

## The question and the short answer

The generator reads the early document the compiler has after `run_import_passes`:
`load_root_file_with_raw_type_loader` returns that document beside the finished `TypeLoader`
(`lib.rs:549` in `i-slint-compiler` 1.19.1),
and `TypeLoader::get_document(path)` returns it (`typeloader.rs:2288`).
Names,
types and expressions are resolved there,
and nothing is lowered or inlined yet.
So `VerticalLayout`,
`FlexboxLayout`,
`GridLayout`,
`ListView`,
states,
conditions,
components and their names are still there with their source positions.
No compiler patch or fork is needed:
the generator uses 1.19.1 from crates.io through its public API.
The fork D218 carries (`font-variations`) is a desktop rendering change and has no part in generation.

The generator takes structure,
component boundaries,
slots,
bindings and expressions from that early document alone.
It does itself the work the later compiler passes do for the elements the player uses:
layout constraints and placement,
visibility,
focus,
timers and text input,
and the Compose mapping.
That choice also lets it keep one composable per named component,
which the last form cannot do because its inlining removes component boundaries.

### What the early document holds and what it does not

The probe was run against `i-slint-compiler` 1.19.1 from crates.io,
style `material`,
with `load_root_file_with_raw_type_loader` on
`package/music-player/desktop-app/ui/app.slint` and all files it imports.
It read `raw.all_files()`,
`raw.get_document(path)`,
`Document.inner_components` and each element's `base_type`,
`children`,
`bindings`,
`repeated`,
`debug` span and its component's `child_insertion_points`.

Counts against the source:

- Components:
  74 (60 `component` declarations and 14 `global` declarations) across the 33 UI files the entry point imports.
  The source files hold the same 74 declarations.
- Layouts:
  115 layout declarations,
  matched one by one to the 115 source lines (`ui/*.slint`):
  75 `VerticalLayout`,
  36 `HorizontalLayout`,
  4 `FlexboxLayout`,
  0 `GridLayout`.
  They include the three component roots that inherit a layout
  (`file_details.slint:32`,
  `first_run.slint:40`,
  `deck.slint:297`).
- Folded one-cell layouts:
  the source's one-cell layout `deck.slint:315` is present as a typed `VerticalLayout` with one `Path` child,
  though the last form folds its solve away into `geometry` constants and a plain `Empty`.
  49 layout elements have exactly one child in the early document.
- `if` and `for`:
  conditional elements carry `repeated.is_conditional_element = true`,
  and repeated elements carry their model in `repeated.model`.
  22 layouts have an `if` child directly and 11 have a `for` child directly.
- `@children`:
  `deck_as_a_button.slint:200` is a typed `VerticalLayout` with no element children,
  and its enclosing `DeckAsAButton` component has a `child_insertion_points` entry named `@children`
  whose `parent` is that layout element.
  The slot belongs to the component and points at the layout,
  which is what a composable with a `content` parameter needs.
- `ListView`:
  all 3 (`file_details.slint:270`,
  `search.slint:262`,
  `licenses.slint:166`) are present as `ListView` elements with their `for` children.
  `std-widgets` also supplies `Palette` and `AboutSlint`;
  those are replaced or mapped by the generator's Material 3 parts.

The early document does not hold the layout cell structs
(`Layout::BoxLayout`,
`Layout::FlexboxLayout`,
`Layout::GridLayout`)
or their computed `LayoutInfo`,
because `lower_layouts` creates them later.
It does not hold style defaults,
lowered `states`,
`lower_timers` and `lower_popups` results,
lowered accessibility roles,
item indices,
or the `visible` `Clip` wrappers.
The generator produces those for the player's subset,
using the rules in this page and tests against Slint's renderer.

### Which later passes matter for these files

Read from the pass list in `passes.rs` and a scan of the 34 files in `package/music-player/desktop-app/ui`:

- `run_import_passes`:
  already applied to the early document;
  it resolves names,
  aliases,
  expressions and types,
  so the generator never parses source text.
- `apply_default_properties_from_style`:
  matters for `std-widgets` and style defaults.
  The player's own files import only `Palette`,
  `ListView` and `AboutSlint` from `std-widgets`.
  Material 3 parts replace them and the generator supplies the authored `Theme` colors and fonts.
  Builtin defaults the files rely on (such as `Text`'s no-wrap and layout alignment defaults)
  come from the compiler's builtin property metadata and the generator's checked rule table.
- `lower_states`:
  the files have no `states` or `transitions` blocks.
  The generator may refuse them until a shared screen needs them.
- `lower_timers`,
  `collect_init_code`:
  10 `Timer` elements and 14 `init =>` callbacks.
  The early document keeps each `Timer` element with its `running`,
  `interval` and `triggered` binding,
  and each `init` as a binding on its element.
  The generator maps them to Compose effects and to one-frame focus requests.
- `repeater_component`:
  `for` and `if` are already marked on their elements.
  The generator emits `if`,
  `for` and `LazyColumn` rows directly.
- `lower_popups`:
  one `PopupWindow` (`app_window.slint:1181`,
  the track menu).
  The early document keeps the element,
  its children and bindings.
  The generator maps it to a Compose popup at the authored position.
- `lower_text_input_interface`:
  three `TextInput` elements (`search.slint:220`,
  `number_stepper.slint:378`,
  `template_editor.slint:460`).
  Their `text`,
  `edited`,
  `accepted`,
  selection and focus properties stay in the early document.
  The generator maps them to a Compose text field and the app's input connection.
- `lower_layout`:
  the generator does the layout work itself from the typed layout elements,
  child constraint bindings (`min-width`,
  `max-width`,
  `preferred-height`,
  `horizontal-stretch`,
  and so on)
  and the rules below.
  This is the main new support code.
- `flickable::handle_flickable`:
  11 `Flickable` elements and the 3 `ListView`s.
  Their authored `content-width`,
  `content-height`,
  `content-y`,
  `interactive` and
  viewport bindings stay in the early document.
  The generator maps them to Compose scroll and lazy-list state.
- `visible::handle_visible`:
  44 authored `visible` bindings.
  The generator keeps a hidden layout cell and excludes its touch and semantics,
  as the box and flex rules below state.
- `lower_accessibility_properties`:
  the files author 127 `accessible-role` bindings and 251 `accessible-*` bindings in all.
  The generator reads the authored ones and supplies built-in default roles and label merging in its own support code.
- `inlining`:
  deliberately not used.
  In the last form `element_require_inlining` and `component_requires_inlining`
  inline any component with children,
  `@children`,
  some root bindings and popups,
  so component names and boundaries disappear.
  The early document keeps every named component as one composable.
- `default_geometry`,
  `compile_paths`,
  `clip`,
  `z_order`,
  opacity,
  transforms and border radius:
  their authored properties and expressions are in the early document.
  The generator emits Compose placement and drawing directly,
  with `Path` commands,
  clip and graphics layer from those bindings.
- `binding_analysis`,
  `const_propagation`,
  `remove_unused_properties`,
  item indices:
  not needed as compiler passes.
  The generator compiles the resolved expressions into Kotlin properties and Compose state,
  rejects an expression form it cannot emit,
  and names its source position.

### The two ways this leaves, ranked

**Way E.
Early document alone.**
**Way H.
Early document for structure,
last form for worked-out facts,
joined by source position.**

- Way E
  reads one `TypeLoader` document and emits one composable per component:
  the component's name,
  its `@children` slot as a `content` parameter,
  its children as written,
  its typed expressions as written,
  and its source spans for diagnostics.
  Its layout info functions and placement are generated from the rules in this page.
  The generator owns the passes listed above,
  which is real support code and needs a test per element kind the player uses.
  It gives the most readable Kotlin,
  because a reader finds `DeckAsAButton` and `FactLine` under those names,
  not flattened into the window with compiler-generated names.
- Way H
  reads both documents and joins an element in the early tree to its lowered LLR item by file and span.
  It would get style defaults,
  lowered states,
  accessibility roles,
  timer and popup lowering and text-input interface results without writing them again.
  The join cannot recover a named component as a unit:
  the last form inlines components that have children or `@children`,
  so one source span can appear in several inlined copies with different outer bindings,
  and a component's own parameter references no longer exist there.
  Source position alone therefore does not pick one copy,
  and enabling `debug_info` to get spans also disables `optimize_useless_rectangles` and changes the tree.
  Its Kotlin is less readable because names and call boundaries come from the early tree
  while property logic comes from flattened copies.
  It is also less obviously right for these files:
  the passes that matter most for them (layout,
  repeaters,
  timers,
  focus,
  text input,
  visibility and the material parts) are either absent from the late result
  or must be re-expressed for a component anyway,
  while the join adds an ambiguity that cannot be checked by the source file alone.

Ranking for these files:
**Way E > Way H** on readability and on how directly the Kotlin can be checked against the source.
Way E takes more generator work,
but every needed fact either lies in the early document or has a stated rule and a measured test below.
Way H only helps if a later pass becomes the owner of a rule the generator does not want to write,
and for a component emitted under its own name it cannot supply that pass's result without a per-component join.
