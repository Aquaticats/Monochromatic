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
- `lower_tooltips`:
  23 `Tooltip` children are written inside `TouchArea`s and controls,
  with `text` or a custom `Tip` child.
  The early document keeps the `Tooltip` element and its child;
  the generator maps it to a Compose hover or long-press tooltip near the pointer,
  using the authored `Tip` component.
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
        get() = 42f + mLabel.infoH().preferred + 16f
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
    fun infoH(ownHeight: Float = Float.NaN): Info = ...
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
`infoH(ownHeight)` for its horizontal constraints and `infoV(assignedWidth)` for its vertical constraints at a width.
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

- `infoV(assignedWidth)`:
  called when a parent has assigned a width to this element.
  A text or text field returns its height at `assignedWidth` minus horizontal padding,
  using Android's text measurement with the same font,
  size,
  weight and wrap mode as Slint.
  A box or flexbox layout solves its cells at that width and returns the merged vertical info,
  not merely the height it would draw at today.
  A plain rectangle with a fixed height returns that height;
  one without a fixed height returns its own vertical info.
- `infoH(ownHeight)`:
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
  a horizontal layout solves its main-axis widths from the children's `infoH(ownHeight)`;
  then asks each height-dependent child for `infoV(solvedWidth)`;
  then merges the vertical info.
  A vertical layout assigns child widths by its cross-axis rule,
  asks each child for `infoV(assignedWidth)`,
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
  and vertical `min = preferred = height at the width` with `max` unbounded;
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
  and padding plus 4 spacing give `card.infoV(260).preferred = 209`.
  The outer layout places the 100x20 green box at y = 16 + card height + 12.
  Slint measured the card at x=84 y=16 w=260 h=210 and green at y=238;
  the Compose prototype measured the card at w=260 h=209 and green at y=237,
  the one-pixel difference being the text line-height rounding.
  A test must assert both that the row asked `card.infoV(260)` (not 328) and that the card's measured width was 260.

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
    `stretch` from its `infoH(ownHeight)` or `infoV(assignedWidth)` function,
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

### Flexbox: `FlexboxLayout`

The player files now hold four flexboxes:
`memory_page.slint:62`,
`text_size_page.slint:53`,
`settings.slint:157` and
`settings.slint:193`.
They are wrapping rows whose children have `min-width`,
a `horizontal-stretch: 1` label and a fixed-width stepper or switch.
They are the first real screens to depend on Slint's flexbox rules,
so those rules must be written before the generator emits them.

The recommendation is Compose's stable `FlexBox` (Compose 1.13.1),
emitted with explicit configuration and per-child `Modifier.flex` values.
Its direct API writes `direction`,
`wrap`,
`justifyContent`,
`alignItems`,
`alignContent`,
`rowGap`,
`columnGap`,
`maxItemsInEachLine` and per-child
`Modifier.flex { alignSelf; order; grow; shrink; basis }`.
Its defaults differ from Slint's:
`wrap` defaults to `NoWrap` (Slint's default is `Wrap`),
`alignContent` defaults to `Start` (Slint's default is `Stretch`),
`shrink` defaults to 0 (Slint's flex-shrink is 1),
and it has no `justifyContent: stretch` value (Slint's `alignment: stretch` is the container's
per-item grow rule,
written as per-child `grow`).
The generator writes all of those explicitly,
so Compose `FlexBox` matched every measured case below except RTL:
the generator must set `LocalLayoutDirection` to `Ltr` underneath and mirror itself from the device's
reading direction.
A thin wrapper is still required for Slint's column wrap overflow re-solve and for any cross-axis cap or
percentage rule a test finds different;
if such a case cannot be expressed through the public config,
the fallback is one support composable `SlintFlexboxLayout` written fresh from the rules below,
not `FlowRow`.
`FlowRow` fails measured case 3 (line stretching) and cannot express Slint's per-item grow or shrink.
Compared with an own solver,
Compose `FlexBox` gives more readable Kotlin and less support code,
and the measured cases show its CSS flex rules agree with Slint when the defaults are made explicit.
This keeps the flexbox close to D214's goal of Compose layouts,
though D214 names `FlowRow`,
not `FlexBox`;
the owner should accept that wording change.

#### Flexbox rules

1.  Defaults and axes.
    `flex-direction` defaults to `row`;
    `flex-wrap` defaults to `wrap` (unlike CSS);
    `alignment` defaults to `start`;
    `cross-axis-alignment` defaults to `auto`,
    which resolves to `stretch`;
    `cross-axis-line-alignment` defaults to `stretch`.
    `spacing` applies to both gaps;
    `spacing-horizontal` defaults to `spacing` and is the column gap (between items in a row direction,
    and between columns in a column direction);
    `spacing-vertical` defaults to `spacing` and is the row gap.
    Padding is applied on its four physical sides and subtracted from the content box.
    Row directions (`row`,
    `row-reverse`) have horizontal main axis;
    column directions (`column`,
    `column-reverse`) have vertical main axis.
2.  Container content box and percentage basis.
    Percent constraints resolve against the content box of the container,
    before spacing:
    width percent against `width - padding-left - padding-right`,
    height percent against `height - padding-top - padding-bottom`.
    When the container axis is unbounded (`width <= 0` for an unknown width,
    or `Coord::MAX` in the info path),
    a percentage on that axis is ignored and only the absolute constraint applies.
3.  Item translation into taffy-like flex terms.
    Every item's main-axis basis is its preferred size clamped between its effective min and max.
    Effective min and max fold percent constraints against the finite content box when known.
    For a column flex whose items need a measure callback (height-for-width text),
    the flex basis is `auto` so the item is measured at the width taffy assigns,
    not at its preferred width.
    Every item has `flex-shrink: 1` on the first solve,
    wrapping or not,
    so items shrink in proportion to their basis,
    not their stretch,
    and a lone item on a line shrinks to its min whatever its stretch.
    `flex-grow` is 0 unless the container `alignment` is `stretch`;
    then it is the item's main-axis stretch,
    or 1 for every item when every item in the container has stretch 0.
    That all-zero test is container-wide,
    not per line;
    a line whose items all have stretch 0 beside a line with a stretchy item will not grow,
    and a max-capped item's unclaimed space stays free.
    An item's cross max is capped by the container's content box on the cross axis
    (row:
    content height,
    column:
    content width).
    A stretching item gets `auto` cross size so it fills its flex line;
    a non-stretching item gets its preferred bounded cross size.
4.  Line breaking.
    Lines break by hypothetical main sizes:
    the preferred bounded size clamped by effective min and max,
    not raw preferred widths.
    Under `wrap`,
    items fill a line until the next item would exceed the content main size plus spacing,
    then start a new line.
    `wrap-reverse` flips line order and line alignment only,
    not item order.
5.  Main-axis alignment and spacing.
    `alignment` maps to CSS `justify-content`:
    `start` to flex-start,
    `center` to center,
    `end` to flex-end,
    `space-between`,
    `space-around`,
    `space-evenly` to their CSS values,
    `stretch` to flex-start growth (growth is handled by item `flex-grow`,
    not by spacing).
    The spacing between items on a line is the main-axis gap;
    the gap between lines is the cross gap.
6.  Cross-axis alignment.
    `align-items` is `stretch` for container `auto` or `stretch`,
    and start/center/end for the others;
    `cross-axis-self-alignment: auto` uses the container's setting,
    while a concrete self-alignment overrides it.
    `align-content` (`cross-axis-line-alignment`) distributes flex lines:
    `stretch` grows lines to fill the container cross size,
    `start`,
    `center`,
    `end`,
    `space-between`,
    `space-around` and `space-evenly` place lines accordingly.
7.  Flexbox's own layout info as a cell of another layout.
    On the main axis,
    wrapping flexbox `min` is the widest single item's min plus padding and main gaps ignored,
    not the sum;
    `preferred` is a roughly square arrangement:
    take the target `sqrt(sum((itemPreferred + spacing)^2))` in `f64`,
    accumulate item preferred plus spacing until reaching the target,
    then add padding;
    `max` is always unbounded for every flexbox.
    Under `no-wrap`,
    `min` sums item mins plus spacing plus padding and `preferred` sums item preferred plus spacing plus padding.
    Stretch is the sum of item stretches.
    Empty flexbox reports `min = preferred = max = padding-sum`.
    Cross-axis info runs the flex algorithm twice,
    once with items at min and once at preferred,
    with the main-axis constraint set to the real container size when known,
    otherwise the same square heuristic when wrapping or unbounded when no-wrap.
    For a column wrapping flex whose cross size is settled by a literal height,
    the horizontal info counts columns that fit that height (`layoutinfo-h-at-own-height`);
    when the height is assigned by a parent,
    percentage or expression,
    it reports a single column's width.
8.  Column overflow re-solve.
    A wrapping column flex whose solved columns overflow the width it was given
    is solved a second time without wrapping:
    if it has fewer than two cells or its unwrapped main size fits its height,
    shrink stays 1;
    otherwise shrink is 0 so the content overflows downward instead of being compressed.
    `wrap-reverse` column flex is left alone.
9.  Hidden,
    absent and ordered cells.
    A hidden cell remains a flex item and keeps its gap;
    an `if` cell whose condition is false is absent and consumes no gap.
    `layout-order` sorts visual order ascending,
    stable for equal values,
    without changing declaration order for focus or screen readers;
    geometry is written back to declaration slots before placement.
10. Text inside a flex item.
    A wrapped text's height is measured at the width the flex algorithm assigns it,
    through the item's `infoV(width)` function.
    A row flex with `cross-axis-alignment: stretch` stretches the text's line box to the line height,
    while the text itself wraps at the solved item width.

#### Flexbox numeric tests

The disagreement cases from `disagree.slint`,
drawn by Slint's software renderer at 400x600:

- Stretch with minimum:
  a 200x100 column,
  red `min-height: 40px` and `vertical-stretch: 1`,
  blue fixed 20,
  Slint draws red y=0 h=80 and blue y=80 h=20.
  Compose `FlexBox` with `direction(Column)`,
  `alignItems(Stretch)`,
  `fillMaxWidth()` on both and `grow(1f)` on red
  drew the same red 200x80 and blue y=80 h=20.
- Hidden cell:
  three 20x20 boxes with gap 10 and the middle `visible: false`,
  Slint draws red x=0 and blue x=60.
  Compose `FlexBox` with a 20x20 placeholder also draws blue x=60;
  without the placeholder Compose draws blue at x=30.
- Wrapping line with different heights:
  a 200x120 row,
  wrap,
  gap 8,
  `alignment: start`,
  items 80x30,
  80x50,
  50x20,
  Slint's default line stretch grows the two lines by the free 42 split between them,
  so the first line is 71 tall and the third item starts at y=79 relative to the container
  (Slint measured green at y=259 with container y=180).
  Compose `FlowRow` keeps lines at their tallest item and starts green at y=58.
  Compose `FlexBox` with `wrap(Wrap)`,
  `alignContent(Start)` starts green at y=58;
  with `alignContent(Stretch)` and `rowGap`/`columnGap` set to 8,
  it measured green at y=379 with container y=300,
  which is y=79 relative to the container,
  matching Slint's 79.
- Right to left:
  three 20 wide boxes in a 200 wide row with gap 10 under Compose `LayoutDirection.Rtl`
  gave x=180,
  150,
  120 in Compose `FlexBox`;
  Slint 1.19.1 draws the same file left to right at x=0,
  30, 60.
  Wins for reading direction must come from the device capability and layout mirroring rules below,
  never from Compose's automatic mirroring.
- Shrink:
  two 150 wide items in a 200 wide row with `flex-wrap: no-wrap` have a deficit of 100.
  Slint's flex-shrink is 1 for both with basis 150,
  so CSS shrink reduces each by 50 to width 100,
  100 (not by stretch);
  Compose `FlexBox` with its default shrink 0 measured both at 150 wide,
  so the generator must write `shrink(1f)` on each item.
  A lone item 150 wide with min 120 in a 100 wide line shrinks to its min 120 and overflows 20,
  whatever its stretch.
- All-zero stretch fallback:
  two 60 wide items with stretch 0 in a 200 wide row with a container whose every stretch is 0
  grow by 40 each to 100,
  100 under `alignment: stretch`.
  Compose `FlexBox` with `grow(1f)` on both measured 100,
  100;
  with no grow (the container had `alignment: start`) it measured 60, 60.
  A mixed container with one stretchy line and one all-zero line must leave the all-zero line ungrown,
  which is the container-wide rule the generator computes when writing each child's `grow`.
- Wrap line break uses hypothetical size:
  a 100 wide container with item preferred 120 and max 80 and another item max 100:
  the first item's hypothetical size is 80,
  so both fit on one line (80 + 20),
  not two lines from raw preferred 120.
- Cross cap and percent:
  a 200x50 row with a child `height: 100%` gives 50,
  not 100;
  an unbounded flex ignores its percent and uses the absolute constraint.
- Column wrap overflow:
  a 100 wide by 100 tall wrapping column with three items 60x50 does not widen past 100:
  its columns overflow and the solver re-solves without wrapping;
  two lines at height 50 become one column with height 150 overflow.
- `layout-order`:
  three 20 wide items with orders 2,
  0,
  1 draw at x=40,
  0,
  20 but TalkBack stays in declaration order.
### Lists: `ListView` becomes `LazyColumn`

The three `ListView`s in the player are `file_details.slint:270`,
`search.slint:262` and
`licenses.slint:166`.
In the early document each is a `ListView` component reference whose `for` child has
`repeated.is_listview = Some(ListViewInfo)`.
The parser fills `ListViewInfo` before any pass:
`content_y`,
`content_height: Option` (`None` when the source sets `content-height` explicitly),
`content_width: Option`,
`listview_height`,
`listview_width`,
`ensure_row_visible: Option`,
and the row's `height` reference.
The generator maps the `ListView` element to a Compose `LazyColumn` and does not generate
`std-widgets`' internal `ScrollView` or its `for` materialisation.

#### List rules

1.  Which elements and rows.
    A repeated child with `is_listview` becomes the `LazyColumn`'s `items`/`itemsIndexed` model;
    the repeated model expression is the list of row data,
    and the loop variables (such as `line` or `fact[index]`) stay in the lambda.
    The row template is the generated row composable with the written `width`,
    `height` and child tree.
    The list's `width` and `height` come from its written geometry;
    a row's `width` is the list content width unless the source sets it,
    and its `height` is the measured row height described in rule 3.
2.  Two-way scroll state.
    Slint's `content-y` is 0 at the top and negative when scrolled down;
    `content-height` is the content's total height and
    `content-width` its total width.
    The support keeps a `LazyListState` and exposes `contentY`,
    `contentHeight`,
    `contentWidth` as state projections:
    `contentY = -(sum of measured row heights before firstVisibleItem + firstVisibleItemScrollOffset)`
    (clamped by the actual layout),
    `contentHeight = max(measured total, estimate from cached row height * row count)`,
    `contentWidth = max row width`.
    Writing `content-y` (from a scrollbar,
    a key handler,
    or a page function) resolves a negative pixel offset to
    `(itemIndex, itemScrollOffset)` against the measured heights and calls `scrollToItem` or
    `animateScrollToItem`,
    with `scrollBy` for small line/page steps.
    Reading `content-y`,
    `content-height` and `content-width` after a scroll must give the values a `Scrollbar`
    or page expression uses:
    `range = max(0, height - contentHeight)`,
    `fraction = clamp(-contentY / range, 0, 1)`.
3.  Row heights and height-for-width.
    Rows measure themselves in the list's assigned content width:
    `licenses.slint:174` has `height: max(notice-line.preferred-height, 14px)` where the text wraps at
    `list.width - text-inset - scrollbar-room`,
    and `file_details.slint:277` has variable `FactLine` rows.
    The generated row calls its own `infoV(listContentWidth)` for the row height,
    and `LazyColumn` measures the row at that width;
    `contentHeight` is the sum of measured heights,
    not row count times a fixed height.
    `ListViewInfo.row_height` names the row's height expression;
    if it is a literal or uniform expression,
    the support may use it as the initial estimate before rows are measured.
4.  Explicit content size.
    If the source sets `content-height` or `content-width` on a `ListView`,
    `ListViewInfo.content_height` or `content_width` is `None`.
    `LazyColumn` cannot take an arbitrary content size;
    the generator must either reject such a file with its line or map it to a fixed-size container with the same extent.
    None of the current three lists sets either property.
5.  `content-y` and `content-height` are not row placements.
    In Slint the ListView repeater writes each row's `y` and `height` from `prop_y` and `prop_height`.
    In Compose `LazyColumn` owns item placement;
    the row's generated code drops the repeater-supplied `y` and places its children at the measured height.
    The generator must still evaluate any source expression that reads the row's own `height` or its row index.
6.  `ensure-row-visible`.
    `ListViewInfo.ensure_row_visible` names the function the source calls as `list.ensure-row-visible(row, behavior)`.
    Calls become a support `ensureRowVisible(row, behavior)`:
    `scrollToItem(row)` for instant and `animateScrollToItem(row)` for animated,
    doing nothing when the row is already fully visible with the same margins the source expects.
    The current three files do not call it;
    the rule is required for any future `ListView` and is tested with a row smaller than,
    equal to and taller than the viewport.
7.  Keeping the place.
    Across a fold,
    rotation or text-size change the list saves
    `firstVisibleItemIndex` and `firstVisibleItemScrollOffset`,
    restores them once rows are available,
    and keeps the first visible row's index across a data change when the row still exists.
    This is the same contract as the handwritten `KeepRowInPlace.kt`
    (`requestScrollToItem(index = at, scrollOffset = -height)`)
    and `FileDetailsDialog.kt` (`scrollToItem(index = savedIndex, scrollOffset = savedOffset)`).
    Row keys include the stable row identity when the model gives one;
    a plain index key is enough only for a fixed list such as the notices.
8.  Keyboard and screen reader.
    The std-widget `ListView` has `accessible-role: list`,
    vertical orientation and a focus stop.
    The generated `LazyColumn` gets `Role.List`,
    vertical orientation,
    and the focus ring/target from its wrapper;
    each row keeps its authored `accessible-role` and label,
    and `accessible-label` does not repeat inside the row's texts.
    Page Up/Down,
    Home and End are authored in the page (`licenses.slint:46-47, 140-160`) and call `content-y`;
    they become the scroll helper in rule 2.
    `LazyColumn` composes only visible rows plus its prefetch,
    as Slint keeps visible rows plus about one and a half screens of lookahead;
    tests compare the visible row count and the first/last visible indices,
    not a private recycling count.
9.  List scrollbar and scrollbars in Flickables.
    Eight `Scrollbar` uses read `content-y` and `content-height` and call `scroll-to(y)`
    in `file_details`,
    `licenses`,
    `memory_page`,
    `search`,
    `settings`,
    `template_editor`,
    `text_size_page` and `tracks`.
    The support must make writing `content-y` and `content-height` on a Flickable or ListView update the same
    scroll state and keep `scroll-to` a two-way callback:
    a drag writes a negative offset,
    and the list's state feeds the thumb back.
    For a plain `Flickable` (not a `ListView`),
    the same `contentY/contentHeight` projection uses
    `ScrollState.value` and the content layout's height;
    `content-y` is `-scrollState.value`.
10. Native row keys and focus.
    A row's `TouchArea`,
    focus stop and key handling remain authored in the row;
    `LazyColumn` does not swallow item key events when the row or list focus stop consumes them.
    Tests move focus with Tab and arrows and assert the focused row is scrolled into view by
    `ensureRowVisible` or the authored `scroll-to` call.

#### List numeric tests

- Uniform list:
  a 100 px tall list of 200 rows at 20 px each has `contentHeight = 4000`.
  `content-y = -3900` shows rows 195 to 199 with row 195 at the top;
  a test asserts firstVisibleItemIndex 195,
  visible row count 5,
  and `Scrollbar.range = 3900`.
- Wrapped row:
  a row with text inside a 328 px wide list,
  24 px inset and 16 px scrollbar room wraps at 288 px;
  its height is `max(wrappedHeight, 14px)`,
  so two rows of the same text have different heights when their
  line counts differ;
  `contentHeight` equals the sum of those measured heights,
  not `count * 14`.
- Page step:
  PageDown in the licences handler moves by `viewport * 0.9` (100 px viewport gives 90 px);
  from content-y 0 the measured projection is first visible row 4 at offset 10,
  and the scrollbar fraction is `90 / (contentHeight - 100)`.
- End:
  Home writes content-y 0 and shows row 0;
  End writes `min(0, height - contentHeight)` and shows the last row with its bottom at the viewport bottom.
- Ensure row visible:
  with 200 rows of 40 px in a 200 px viewport,
  `ensureRowVisible(100, instant)` shows row 100 with its top at 0;
  `ensureRowVisible(3, instant)` leaves the view unchanged when row 3 is fully visible;
  a row 300 px tall in a 200 px viewport is aligned to its top.
- Keep place:
  a list scrolled to row 40 with offset 12 keeps row 40 first visible after a rotation or fold recreates the list,
  and after a text-size change restores row 40 and clamps the offset to the new row height.
- Explicit content-height:
  a fixture `ListView { content-height: 200px; ... }` is refused by the generator naming its line,
  because `ListViewInfo.content_height` is `None`.
- Two-way scrollbar:
  dragging a thumb to fraction 0.5 produces content-y `-0.5 * range`;
  scrolling the list by a fling updates content-y and moves the thumb to the same fraction.
- TalkBack:
  the list announces as a vertical list,
  rows in declaration order,
  and a row's authored button role and spoken name are heard once even though its drawn text has
  `accessible-role: none`.
### Grid and other forms not used by the player yet

There are 0 `GridLayout` uses in `package/music-player/desktop-app/ui/*.slint`.
The generator refuses a `GridLayout` with its file and line until a screen needs one;
a grid needs row and column spans,
organized data and its own distribution rules,
which this page does not settle.
The early document does not have the lowered grid struct either,
so adding it later means either writing those rules or taking them from the last form for that element.
`states:` and `transitions:` also appear 0 times in the files;
`animate` appears 21 times and the generator can map it to Compose animation specs on the animated property.
No `MenuBar`,
`TabWidget`,
`RadioGroup` or standard `Button` from `std-widgets` is used;
the three `ListView`s,
`Palette` and `AboutSlint` are their only `std-widgets` imports.
Those,
plus the 23 builtin `Tooltip` children and the one `PopupWindow`,
are in the passes above;
other `std-widgets` parts are refused until a Material 3 part for them exists.

## Accessibility, focus, visibility and order

The files author accessibility on both layout elements and plain items:
`FactCellView` (`file_details.slint:32-42`) is a `VerticalLayout` root with `accessible-role: text`
and a label merging its two child texts,
and its two `Text` children set `accessible-role: none` and `accessible-label: ""`.
The generator must therefore:

- Transfer a layout element's authored `accessible-role`,
  `accessible-label`,
  `accessible-description`,
  `accessible-expandable`,
  `accessible-expanded`,
  `accessible-delegate-focus`,
  `accessible-action-*` and related properties to a Compose
  `Modifier.semantics` node wrapping that layout's place,
  not drop them with the layout.
- Treat `accessible-role: none` or an empty label on a child as "do not emit a semantics node for this item",
  so TalkBack reads the parent's merged label once.
  The 127 authored `accessible-role` bindings and 251 `accessible-*` bindings in the player include many such
  `none` overrides on decorative texts and probes.
- Map Slint roles to Compose roles:
  `button` to `Role.Button`,
  `text` to `Role.Text` or a text semantics node,
  `text-input` to an editable text field with `Role.Text` or text-input semantics,
  `list` to `Role.List` with vertical orientation,
  `list-item` to a row in a list,
  `radio-button` to `Role.RadioButton`,
  `spinbox` to a numeric stepper with increment and decrement actions,
  `groupbox` to `Role.Group` or a labelled group,
  `none` to no node.
  Slint's default role applies when the source names no role:
  action targets such as `TouchArea` with a label are buttons when their enclosing component gives a button role,
  plain texts are text nodes otherwise.
- Keep the authored action names and default actions:
  `accessible-action-default` becomes the Compose `onClick` action with the same label/description,
  `accessible-action-increment` and `-decrement` become the `setProgress`/custom actions on the stepper,
  and a long press uses the authored action name.
  `FocusStop`'s `accessible-role: button`,
  `accessible-label: spoken-name` and `accessible-action-default => activated()` are the common button case,
  as `OpenPill` in the example shows.
- Keep focus order in declaration order,
  regardless of `layout-order` (visual order only).
  `layout-order` is not used in the current files,
  but a test verifies that a visual reorder does not change
  the focus/Tab/screen-reader order.
- Hidden and absent cells follow the box/flex rules:
  `visible: false` keeps the cell's space and removes it from drawing,
  touch and semantics;
  an `if` cell whose condition is false removes both the cell and its spacing.
  A layout element whose own `visible` is false hides its whole subtree the same way.
- Bindings that change focus or `accessible-*` (for example `Focus.zone`,
  `Focus.label`,
  `Focus.stops-made`,
  `Focus.before-message`,
  `Focus.return-tick`) become ordinary generated state updates,
  not a parallel accessibility tree.

## Right to left and physical properties

Slint 1.19.1 has no layout-direction property and draws every layout physically left to right.
The plan's capability answers include the reading direction,
so the generator must take reading direction from the device answer,
not from Slint properties and not from Compose's automatic `LocalLayoutDirection`.
The rules per direction:

- `HorizontalLayout` and flexbox `row`:
  on a right-to-left device mirror the layout's horizontal start and end as a unit,
  including its left and right padding and its placement of cells;
  this is what makes a row start at the right edge.
- Flexbox `row-reverse`:
  Slint already flows right to left;
  do not mirror it again on a right-to-left device,
  or it flips back to left to right.
- `VerticalLayout` and flexbox `column`/`column-reverse`:
  the main axis is vertical and never mirrored;
  the cross axis (horizontal) follows the device reading direction for cross-axis start/end placement,
  but a `column-reverse` main order stays bottom to top.
- `wrap-reverse`:
  line order follows the cross-axis placement rule for its direction;
  do not mirror twice.
- Padding,
  authored `x`/`y`/`width`/`height`,
  and border radii are physical in Slint.
  When a layout is mirrored as a unit,
  mirror its whole padded box once;
  do not mirror an individual child's authored position twice and do not adapt a file that already reads a
  capability property such as `root.inset`.
- Text alignment inside a cell is physical (`horizontal-alignment: left` means left in Slint);
  mirroring a layout must not change text alignment.
- Semantics and focus order never mirror;
  they stay in declaration order.

A test draws a row,
a `row-reverse`,
a column and a `column-reverse` at left-to-right and at right-to-left,
with padding and a left-aligned label,
and asserts positions and text alignment against the Slint screenshot.

## Writer rules for the shared `.slint` files

These follow D214 and the rules above:

- Use `FlexboxLayout` for things side by side that may wrap;
  use `VerticalLayout`/`HorizontalLayout` only for what never wraps.
- Give texts and buttons no typed `x`/`y`,
  no typed height,
  and no typed width except a documented fixed icon or target size.
  Use `min-height: Theme.touch-target` or `max(Theme.touch-target, ...)`,
  never `height: Theme.touch-target` on growing content.
  The player's files already have 68 explicit min-width/min-height constraints;
  use `min-width: 0` on a wrapping text inside a flexbox/box so it can shrink below its preferred width,
  and `horizontal-stretch: 1` to let a label take the remaining room.
- Put a minimum width on a label that must force a flex wrap at a chosen width,
  as `memory_page.slint:82` does with `min-width: max(0px, root.stack-below - 28px - root.controls-width)`.
  A test at 100% and 200% checks the row height,
  the wrap and the untruncated label.
- A hidden thing that must preserve the layout uses `visible: false`;
  a thing that should contribute no cell or gap uses `if`.
  Do not use `visible: false` merely to hide an absent row.
- Do not use `layout-order` to change focus or reading order;
  keep declaration order as the order a listener hears and tabs through.
- Put accessibility on the one node that should speak:
  `accessible-role: none` on decorative or already-named text,
  a merged label on the layout/group,
  and a `TextInput` wrapper role with its label and value on forms.
  The `FactCellView` and `SearchPage` field-area patterns are the examples.
- Prefer lengths from `Theme`/`TextSize`/`Sp` over literals;
  a percent size inside a box/flex needs a finite known basis and a test both bounded and unbounded.
- Do not add `states:`/`transitions:` or `GridLayout` until the generator supports them;
  the generator refuses them by file and line rather than dropping them.

## What the first package should contain

- `package/compose-from-slint/cli` reads with stock `i-slint-compiler` 1.19.1 from crates.io,
  via `load_root_file_with_raw_type_loader`,
  takes `Document` from the raw `TypeLoader` by path for the entry file and its imports,
  and names source file and line in every refusal.
  No compiler patch,
  no fork change,
  no `debug_info = true` dependence.
- A component reader that walks `Document.inner_components` and writes one Kotlin state class and one composable
  per component,
  preserving component,
  property,
  callback,
  element and slot names,
  and turning `@children` into a content parameter.
- An expression writer for the resolved early-document expressions the player uses:
  property references,
  arithmetic,
  comparisons,
  ternary conditions,
  function calls,
  string interpolation,
  arrays and structs,
  `for` models,
  `if` conditions,
  and the builtin property lookups (`preferred-width`,
  `preferred-height`,
  `width`,
  `height`).
  Any unsupported expression refuses with its source location.
- Generated size-info functions per element (`infoH`,
  `infoV`) from the early tree's constraints and builtin types,
  plus the support measure policies:
  `SlintBoxLayout`,
  Compose `FlexBox` configuration and per-child `Modifier.flex` writing
  (with `SlintFlexboxLayout` only if a measured case cannot use Compose `FlexBox`),
  `LazyColumn` list support with two-way `contentY`/`contentHeight`,
  and the pure `Info` arithmetic.
- Support Kotlin written afresh from the rules in this page (no Slint source or translation in it):
  drawing,
  text measurement,
  touch,
  focus and focus ring,
  scrollbars,
  timers,
  text input,
  tooltips,
  screen-reader semantics,
  and animation for `animate`.
- Material 3 parts for the player's `Palette`,
  `AboutSlint` and `ListView`.
- Tests from the numeric tests above,
  a 100% and 200% visual comparison with Slint for each real screen,
  a TalkBack replay before a screen replaces a handwritten one,
  and a frame/row-count check on a long list.
- What is left out of the first package is refused,
  not skipped silently.

## Open points

- The owner should accept or reject the page's recommendation of the early document alone over the
  early-document-plus-last-form join (Way E > Way H) and the custom `SlintBoxLayout` support over
  D214's literal `Row`/`Column` wording.
  It recommends Compose `FlexBox` for flexboxes over D214's `FlowRow` wording.
  The recommendation is what the next agent builds to unless the owner vetoes it.
- Compose `FlexBox` measured agreement with Slint on stretching,
  hidden cells and wrapping line stretch when configured explicitly,
  and the generator can write the all-zero grow and shrink values;
  it still needs the column overflow re-solve and the reading-direction table,
  and any unmeasured cross-cap or percentage difference stays a test to add.
- `GridLayout`,
  `states`,
  `transitions` and other `std-widgets` are not in the first package;
  whether the generator writes its own rules or reads the last form for a future one
  is deferred until a screen needs it.
- Robolectric still does not count drawn frames without image capture;
  the frame check must run on an emulator or with image capture and a real fling.
- `ensure-row-visible` has no caller in the current three lists;
  the rule above is written from Slint's lowered behavior and needs the three numeric tests when a list uses it.
- The generator's support API names (`SlintComponent`,
  `SlintPlace`,
  `Cell`,
  `Info`) are a proposed shape;
  they may be renamed without changing the one-composable-per-component rule.
- Why the generated list of the trial drew its frames slower is measured in
  [the frame-work audit record](../audit/music-player-generated-list-frame-work-2026-12-31.md):
  its rows had no key of their own,
  so when a song left at the top every row in view laid out its text again.
  Every row of a generated list therefore carries the key of its item.
  With the key the list still took about twice as long as the handwritten one,
  and that rest is open.

## What was checked and by whom

Decided:
none;
this is a proposal.
Written by Claude,
revised on 2026-12-31T15:44:00-05:00.
Checked by Claude on 2026-12-31:
the stock `i-slint-compiler` 1.19.1 early-document probe on `app.slint` and all its imports
(74 components,
115 layouts against 115 source sites,
75 vertical,
36 horizontal,
4 flexbox,
3 ListView,
1-cell/`if`/`for`/`@children` present),
and the layout measurements recorded above.
Not checked:
a shipping generator or support layout,
drawn frame counts on an emulator or phone,
a full TalkBack replay of the current files.
