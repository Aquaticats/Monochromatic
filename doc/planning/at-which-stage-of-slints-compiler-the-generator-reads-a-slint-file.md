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
## The Kotlin of one component, read from the early document

The early document keeps the component's written name,
its written properties and callback,
its written element ids,
its conditions and its layout elements.
The generator keeps those names in the Kotlin.
The pill below is `OpenPill` from `package/music-player/desktop-app/ui/bars.slint`,
shortened to the lines this example needs:
its tooltip,
focus ring,
key badge and badge use are left out.
The rule is one composable per written component and one state class under the written name.

The `.slint` excerpt:

```slint
// package/music-player/desktop-app/ui/bars.slint

component OpenPill inherits Rectangle {
    in property <string> badge;
    in property <bool> icon-only: false;
    callback clicked();

    m-label := Text {
        opacity: 0;
        accessible-role: none;
        text: "Open folder";
        font-size: Theme.label-large;
        font-weight: 500;
        wrap: no-wrap;
    }
    out property <length> labeled-width: 42px + m-label.preferred-width + 16px;
    out property <length> icon-width: 48px;

    height: max(48px, pill.height + 8px);
    width: root.icon-only ? root.icon-width : root.labeled-width;
    pill := Rectangle {
        x: root.icon-only ? 4px : 0px;
        y: (root.height - self.height) / 2;
        height: max(40px, pill-row.preferred-height);
        width: root.icon-only ? 40px : parent.width;
        border-radius: self.height / 2;
        background: Theme.secondary-container;
        StateLayer {
            radius: parent.height / 2;
            tint: Theme.on-secondary-container;
            hovered: open-touch.has-hover;
            pressed: open-touch.pressed;
        }
        pill-row := HorizontalLayout {
            width: parent.width;
            padding-left: root.icon-only ? 11px : 16px;
            padding-right: root.icon-only ? 11px : 16px;
            spacing: root.icon-only ? 0px : 8px;
            cross-axis-alignment: center;
            open-glyph := FolderOpenGlyph { }
            open-label := Text {
                text: "Open folder";
                accessible-role: none;
                font-size: Theme.label-large;
                font-weight: 500;
                vertical-alignment: center;
                color: Theme.on-secondary-container;
                visible: !root.icon-only;
            }
        }
    }
    open-touch := TouchArea {
        mouse-cursor: pointer;
        clicked => {
            Focus.ring-visible = false;
            root.clicked();
        }
    }
    open-stop := PlayerStop {
        label: "open-pill";
        spoken-name: "Open folder";
        activated => { root.clicked(); }
    }
}
```

The Kotlin the generator should write:

```kotlin
// generated/OpenPill.kt

@Stable
class OpenPillState {
    // Parameters under their written names.
    var badge: String by mutableStateOf("")
    var iconOnly: Boolean by mutableStateOf(false)
    var clicked: () -> Unit = {}

    // Out properties stay getters over the written expressions.
    val labeledWidth: Float
        get() = 42f + mLabel.h().preferred + 16f
    val iconWidth: Float get() = 48f
    val width: Float
        get() = if (iconOnly) iconWidth else labeledWidth
    val height: Float
        get() = maxOf(48f, pill.height + 8f)

    // One state object per written element, under its written id.
    val mLabel = TextState()
    val pill = RectangleState()
    val layer = StateLayerState()
    val pillRow = HorizontalLayoutState()
    val openGlyph = FolderOpenGlyphState()
    val openLabel = TextState()
    val openTouch = TouchAreaState()
    val openStop = PlayerStopState()

    // Size Compose actually assigned to this call, where source reads parent.width or root.height.
    var assignedWidth by mutableStateOf(0f)
    var assignedHeight by mutableStateOf(0f)

    init {
        // A binding is a lambda over the written names, so a change re-evaluates what reads it.
        mLabel.opacity = 0f
        mLabel.accessibleRole = AccessibleRole.None
        mLabel.text = "Open folder"
        mLabel.fontSize = { Theme.labelLarge }
        mLabel.fontWeight = 500
        mLabel.wrap = TextWrap.NoWrap

        pill.x = { if (iconOnly) 4f else 0f }
        pill.y = { (assignedHeight - pill.height) / 2f }
        pill.height = { maxOf(40f, pillRow.infoV(pill.width).preferred) }
        pill.width = { if (iconOnly) 40f else assignedWidth }
        pill.borderRadius = { pill.height / 2f }
        pill.background = { Theme.secondaryContainer }

        layer.radius = { pill.height / 2f }
        layer.tint = { Theme.onSecondaryContainer }
        layer.hovered = { openTouch.hasHover }
        layer.pressed = { openTouch.pressed }

        pillRow.width = { pill.width }
        pillRow.paddingLeft = { if (iconOnly) 11f else 16f }
        pillRow.paddingRight = { if (iconOnly) 11f else 16f }
        pillRow.spacing = { if (iconOnly) 0f else 8f }
        pillRow.crossAxisAlignment = CrossAxisAlignment.Center

        openGlyph.fill = { Theme.onSecondaryContainer }
        openLabel.text = "Open folder"
        openLabel.accessibleRole = AccessibleRole.None
        openLabel.fontSize = { Theme.labelLarge }
        openLabel.fontWeight = 500
        openLabel.verticalAlignment = VerticalAlignment.Center
        openLabel.color = { Theme.onSecondaryContainer }
        openLabel.visible = { !iconOnly }

        openTouch.mouseCursor = MouseCursor.Pointer
        openTouch.clicked = {
            Focus.ringVisible = false
            clicked()
        }

        openStop.label = "open-pill"
        openStop.spokenName = "Open folder"
        openStop.activated = { clicked() }
    }

    // The two pure info functions the size-flow rule calls; no Compose measure here.
    fun infoH(): Info = ...
    fun infoV(assignedWidth: Float): Info = ...
}

@Composable
fun OpenPill(state: OpenPillState, modifier: Modifier = Modifier) {
    SlintComponent(state = state, modifier = modifier) {
        // Written children in declaration order; a written place or layout call holds each one.
        Text(state.mLabel) // opacity 0; still measured for labeledWidth, no semantics
        SlintPlace(state.pill.x, state.pill.y, state.pill.width, state.pill.height) {
            Rectangle(state.pill) {
                StateLayer(state.layer) // hovered and pressed come from openTouch state
                SlintHorizontalLayout(state.pillRow) {
                    Cell { FolderOpenGlyph(state.openGlyph) }
                    // visible: false keeps the cell and its spacing, draws nothing, speaks nothing.
                    Cell(visible = !state.iconOnly) { Text(state.openLabel) }
                }
            }
        }
        TouchArea(state.openTouch)
        // FocusStop, which PlayerStop inherits, sets accessible-role button and label spoken-name:
        // TalkBack gets one button named "Open folder", not the two text elements.
        PlayerStop(
            state.openStop,
            modifier = Modifier.semantics {
                role = Role.Button
                contentDescription = state.openStop.spokenName
                onClick(label = "Activate") {
                    state.openStop.activated()
                    true
                }
            },
        )
    }
}

// In the parent that writes `open-pill := OpenPill { ... }`:
val openPill = remember { OpenPillState() }
openPill.badge = Keys.badges.openFolder
openPill.iconOnly = root.iconOnly
openPill.clicked = { root.open() }
OpenPill(openPill)
```

What this fixes from the last-form Kotlin:
`Pill` is still `OpenPill` in its component file,
`open-pill` is still the element id,
`iconOnly` and `labeledWidth` can be found and checked against the source,
the condition is an `if` expression,
the layout is a `SlintHorizontalLayout` call,
and the screen reader gets `openStop`'s button role and spoken name while `openLabel` and `mLabel` keep
`accessible-role: none`.
The only compiler-shaped names left are the ones the support API owns:
`infoH`,
`infoV`,
`SlintComponent`,
`SlintPlace`,
`SlintHorizontalLayout` and
`Cell`.

## What each Slint layout becomes in Compose

### How sizes flow: one rule

**No layout asks Compose for a child's size or preferred size.**
Every generated element exposes pure Kotlin functions that answer with a `LayoutInfo`:
`h(ownHeight)` for its horizontal constraints and `v(assignedWidth)` for its vertical constraints at a width.
`LayoutInfo` has the six fields Slint uses:
`min`,
`preferred`,
`max`,
`minPercent`,
`maxPercent` and
`stretch`.
A parent layout calls those functions for its cells,
solves their sizes itself,
and only then calls Compose `measure` once with the solved fixed width and height.
Nothing reads a Compose `Measurable`'s measured size back into layout info.
Compose's intrinsic APIs are not used:
they are deprecated,
do not carry percentages or stretch,
and can only be answered by re-measuring children.

The early document gives the generator the element tree,
resolved property expressions and each element's builtin type.
It does not contain the compiler's later `LayoutInfo` expressions,
so these functions are generated by the generator from the rules on this page,
not read from the last form.
The support code supplies the same pure functions for each builtin and layout kind.

- `v(assignedWidth)`:
  called when a parent has assigned a width to this element.
  A text or text field returns its height at `assignedWidth` minus horizontal padding,
  using Android's text measurement with the same font,
  size,
  weight and wrap mode as Slint.
  A box or flexbox layout solves its cells at that width and returns the merged vertical info,
  not merely the height it would draw at today.
  A plain rectangle with a fixed height returns that height;
  one without a fixed height returns its own vertical info.
- `h(ownHeight)`:
  called when a parent asks for horizontal constraints.
  A box's or row flexbox's width does not depend on its own height;
  a column flexbox may,
  so `ownHeight` is passed where the source settles its height.
  `NaN` means the height is not settled.
- Unconstrained query:
  when a parent asks for height without assigning a width,
  use the node's own preferred width bounded by its min and max,
  as Slint's generated code does (`root_measure_width = width > 0 ? width : preferred-width`).
  When a layout is assigned a width,
  pass that width to every child info that needs one.
- Width before height:
  a horizontal layout solves its main-axis widths from the children's `h(ownHeight)`;
  then asks each height-dependent child for `v(solvedWidth)`;
  then merges the vertical info.
  A vertical layout assigns child widths by its cross-axis rule,
  asks each child for `v(assignedWidth)`,
  and merges heights.
- Overflow:
  a size solved below a cell's minimum or above its maximum is not clamped to the layout's assigned box.
  Cells lay out at their minimums and draw past the box,
  matching Slint's solver.
- Text defaults:
  Slint's `Text` defaults to `no-wrap`,
  while Compose's `Text` wraps by default.
  The generator emits `softWrap = false` and `maxLines = 1` when the source has no `wrap`.
  Wrapped text is word-wrapped;
  its horizontal minimum is the longest word when it clips,
  and its preferred width is the single-line width.
- Builtin layout info:
  `Text` and `TextInput` have horizontal `min` and `preferred` from their text,
  and vertical `min = preferred = max` from their height at the width;
  their stretch defaults to 0.
  A builtin with a constant layout info (`Rectangle`,
  `Path`,
  `TouchArea` and the other item types
  the compiler lists) defaults to preferred 0 and the stretch that builtin constant names;
  the source size or constraint merges on top.
  A user component reports its root layout's info with the component's root constraints merged on top.
- Numeric check from the measured prototype:
  a 360x400 window has an outer vertical layout with 16 padding and 12 spacing,
  then a row with 60 fixed red,
  8 spacing,
  and a card with `min-width: 100`,
  `max-width: 260`,
  `horizontal-stretch: 1`.
  The row has width 328 and inner width 328,
  so it solves 60 + 8 + card,
  giving card width 260.
  At that width the card's 28sp title wraps to 170 high,
  the second line is 19 high,
  and padding plus 4 spacing give `card.v(260).preferred = 209`.
  The outer layout places the 100x20 green box at y = 16 + card height + 12.
  Slint measured the card at x=84 y=16 w=260 h=210 and green at y=238;
  the Compose prototype measured the card at w=260 h=209 and green at y=237,
  the one-pixel difference being the text line-height rounding.
  A test must assert both that the row asked `card.v(260)` (not 328) and that the card's measured width was 260.

The rules for each layout kind follow:
boxes,
flexbox,
lists.
Each rule names its numeric test so a writer or reviewer can check the numbers without reading Slint's source.

### Boxes: `VerticalLayout` and `HorizontalLayout`

Both become one support composable in the generator's Kotlin support library,
`SlintBoxLayout`,
which takes the axis,
padding,
spacing,
alignment,
cross-axis alignment,
and each cell's generated info functions.
It solves Slint's rules and places cells;
it does not use Compose's `Row` or `Column` measure policies.
The measured reason:
a column with `stretch` growing a child with `min-height: 40px` to 80 is not what Compose `Column` does
(Compose leaves it at 40 and puts the next child at 40,
not 80),
and a hidden cell keeps its cell and spacing,
which a `Row` or `Column` without a placeholder does not.

This is a deviation from D214's sentence that a row or column of Slint becomes a `Row` or `Column` of Compose.
The sentence's goal is ordinary Compose layouts and reflow,
but Compose's own distribution rules differ in the cases 200 percent text and hidden cells hit first.
The owner should accept this deviation or reject it;
the page recommends the custom support layout for both boxes and flexboxes.

#### Box rules

1.  Cell constraints and sums.
    For each cell take `min`,
    `preferred`,
    `max` and
    `stretch` from its `h()` or `v(assignedWidth)` function,
    then apply the cell's explicit `min-width`,
    `max-width`,
    `preferred-width`,
    `min-height`,
    `max-height`,
    `preferred-height`,
    `horizontal-stretch` and
    `vertical-stretch` properties as overrides.
    A cell's own length width or height binding is a fixed size,
    which sets min,
    max and preferred to that value.
    A percent width or height binding becomes min and max percent of that value
    and leaves preferred unchanged;
    it is not one of the explicit min or max bounds reported in layout info.
    Padding adds around all cells;
    spacing multiplies by `cells - 1` and is inside the main-axis content size.
2.  Percent basis.
    On the main axis the percent basis is
    `content = inner - spacing * (cells - 1)`,
    after subtracting padding and every spacing.
    On the cross axis the basis is `inner`,
    without subtracting spacing.
    A percent is resolved only when its basis is finite and known;
    an unbounded parent leaves it unresolved and uses the absolute bounds.
3.  Main-axis info for the parent.
    With `n` cells and `extra = padding-start + padding-end + spacing * (n - 1)`:
    `min = sum(cell.min) + extra`,
    `preferred = sum(clamp(cell.preferred, cell.min, cell.max)) + extra`,
    `max = max(sum(cell.max) + extra, min)` when `alignment` is `stretch`,
    otherwise unbounded,
    and `stretch = sum(cell.stretch)`.
    On its main axis an empty layout has `min = preferred = padding-start + padding-end`,
    and `max = min` under `stretch`,
    else unbounded.
4.  Solve order.
    Effective min and max are `max(min, minPercent * content / 100)` and
    `min(max, maxPercent * content / 100)`.
    Start every cell at its preferred size clamped to those effective bounds.
    If the sum exceeds the available content,
    shrink the cells by rule 5;
    otherwise grow them by rule 5 only under `alignment: stretch`,
    or place them at preferred by rule 6.
5.  Grow and shrink loop.
    Repeat until no free room remains or no open cell can move:
    take the open cells that can still grow (or shrink) toward their max (or min);
    their weight is their stretch factor,
    or 1 for each open cell when every open cell's stretch is 0;
    give each `room / totalWeight * weight`,
    clamped by the smallest remaining capacity among the open cells;
    cells that reach a bound leave the open set and the remainder is redistributed in the next round.
    When every cell is capped,
    the leftover room stays free;
    the solver does not force sizes beyond max.
    Overflow past a cell's min draws past the layout's box;
    cells are never shrunk below min or clamped to the assigned box.
6.  Alignment when there is spare room.
    `start`,
    `center`,
    `end`,
    `space-between`,
    `space-around` and `space-evenly`
    keep each cell at its preferred (bounded) size and place it:
    `start` at padding-begin,
    `center` with half the remainder before the cells,
    `end` with the whole remainder before the cells,
    `space-between` dividing the remainder among the gaps,
    `space-around` adding half a gap at each end,
    `space-evenly` adding a full gap at each end.
    When there is no spare room under a non-stretch alignment,
    the cells shrink by rule 5 like `stretch`.
7.  Cross axis.
    `cross-axis-alignment` defaults to `auto`,
    which means `stretch`;
    a cell's `cross-axis-self-alignment` overrides the container and `auto` on the cell means the container's setting.
    Under `stretch` every cell gets the inner cross size,
    clamped to its effective min and max.
    Under `start`,
    `center` or `end` it gets its preferred bounded size,
    placed at the start,
    centered,
    or at the end of the inner cross size.
8.  Cross-axis info for the parent.
    Merge the cell infos by taking
    `min = max(cell.min)`,
    `max = min(cell.max)`,
    `preferred = max(cell.preferred)`,
    `stretch = min(cell.stretch)`,
    and clamping preferred between min and max;
    add padding;
    report `minPercent = 0` and `maxPercent = 100`.
    The `max = max(max, min)` clamp runs before padding is added.
9.  Hidden,
    absent and ordered cells.
    A cell with `visible: false` keeps its solved size and contributes its spacing to the solver,
    but is not composed for drawing,
    touch or semantics;
    the generator emits a placeholder of the solved size so the other cells stay put.
    An `if` cell whose condition is false is absent from the solver:
    it contributes no cell and no spacing.
    `layout-order` sorts only visual placement,
    stable for equal values;
    focus order and screen-reader order remain declaration order,
    so children are composed in declaration order and placed at the solved positions.

#### Box numeric tests

- Stretch and minimum:
  a 200x100 column with default `alignment: stretch`,
  red `min-height: 40px` and `vertical-stretch: 1`,
  blue fixed height 20:
  Slint measured red at y=0 h=80 and blue at y=80 h=20.
  Compose `Column` gives red h=40 and blue y=40;
  the test for `SlintBoxLayout` asserts 80 and 80.
- All-zero stretches:
  a 120 wide row with three cells of preferred 10 and stretch 0 under `alignment: stretch`
  has 90 free,
  so each cell gets 30 and becomes 40 wide.
- A capped cell loops:
  a 100 wide row with spacing 0,
  A preferred 0 max 20 stretch 1,
  B and C preferred 0 max 100 stretch 1:
  first round gives 33.33 each but A caps at 20,
  leaving 80 to split between B and C,
  so the widths are 20,
  40,
  40;
  total 100 with no free room.
- Hidden cell:
  three 20x20 boxes with spacing 10 and the middle `visible: false`:
  red is at x=0,
  hidden cell at x=30 w=20,
  blue at x=60.
  A Compose `Row` omitting the hidden child puts blue at x=30;
  a zero-width placeholder puts blue at x=30 too,
  so the test feeds the hidden cell's solved 20 size.
- Percent spacing:
  a 100 wide row with 10 spacing between two cells and the first `width: 100%`:
  content is 100 - 10 = 90,
  so the percent cell resolves to 90,
  not 100.
  A 100 wide column with 10 cross padding and a cell `width: 50%`:
  the cross basis is 90,
  so it resolves to 45.
- Visibility and `if`:
  `bars.slint:173-189` has a label `visible: !root.icon-only` with changing padding and spacing,
  and `file_details.slint:70-170` has an `if` cell per fact kind.
  Tests replay both:
  hidden keeps its cell and spacing,
  false `if` removes both.
- Cross alignment:
  a 200x100 row with a 30 tall cell under default cross alignment gets height 100;
  with `cross-axis-alignment: center` and a fixed 30 height it sits at y=35;
  with `cross-axis-self-alignment: end` on that cell it sits at y=70.
- Order:
  three 20 wide cells with `layout-order` 2,
  0,
  1 draw at x=40,
  0,
  20,
  while TalkBack and focus stay in declaration order 1,
  2, 3.
- Empty box:
  an empty vertical layout with top 4,
  bottom 6 padding has preferred 10;
  with `alignment: stretch` max is 10,
  otherwise max is unbounded.
- Overflow:
  a 100 wide box with two cells each min 80 under stretch lays them 80 wide and draws past 100;
  the test asserts no clamp to 100.
