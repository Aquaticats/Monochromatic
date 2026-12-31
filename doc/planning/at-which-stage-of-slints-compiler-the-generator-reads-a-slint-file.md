# Planning: at which stage of Slint's compiler the Compose generator reads a `.slint` file

**Written by Claude** on 2026-12-31T14:35:00-05:00.
Unapproved and non-final:
a proposal for the owner to accept or change.
It answers the open point "At which stage of Slint's compiler the generator reads a file" of
[the generator's plan](compose-screens-from-slint-files.md),
and the two layout questions left by D214.
It changes neither the plan page nor the decisions.

## The question and the short answer

The trial generator reads the compiler's last form,
the low-level representation (`llr`),
where every layout has become solved positions.
So its Kotlin computes places itself in `support/Layout.kt`
and holds no `Row`,
`Column` or `FlowRow`,
which the plan promises and D214 asks for.

The crate `i-slint-compiler` 1.19.1 cannot hand a program the tree before layouts are lowered,
because the whole pass pipeline runs inside one private sequence.
Two of the three ways are open:
the last form as it is (way 1),
and the last form with the layout facts it still carries read and emitted as Compose layouts (way 3).
The earlier form (way 2) would need a patch or fork of a crate whose version is fixed to the desktop app.
Way 3 also gives a `ListView` its rows in view only,
because the last form still marks its repeater,
so the generator can emit a `LazyColumn`.

## What the crate `i-slint-compiler` 1.19.1 lets a program see

Read from the installed crate source:
`passes.rs`,
`lib.rs`,
`typeloader.rs`,
`llr/item_tree.rs`,
`llr/expression.rs`,
`llr/lower_layout_expression.rs` and `passes/lower_layout.rs`,
and from a probe run on the prototype screen with a scratch copy of the crate that prints the tree
where `lower_layouts` is called.

### The passes, and where layouts stop being layouts

`passes::run_passes` is the only pipeline the crate offers,
called by `load_root_file` and `compile_syntax_node`.
Before `lower_layouts` it has already run:
import passes,
public API check,
libraries and subcomponents,
tooltips,
tab widgets,
radio groups,
menus,
component containers,
style defaults,
states,
text input interface,
repeater components,
popups,
init code,
timers,
typed slots,
the `ListView` `ensure-row-visible` pass,
inlining of required components,
focus on init,
and the window setup.
Then,
for each component,
`compile_paths`,
`border_radius`,
drag areas,
rotation origin and `flickable::handle_flickable` run,
and then `lower_layouts` replaces every `HorizontalLayout`,
`VerticalLayout`,
`FlexboxLayout` and `GridLayout` with an `Empty` element.

At that point the probe showed the screen tree still typed:
`VerticalLayout` with `spacing`,
`padding`,
`alignment`,
`FlexboxLayout` with `spacing`,
`alignment`,
`cross-axis-alignment`,
`flex-wrap`,
and user components (`Chip`,
`SongRow`) still standing as component references without inlined children.
The `std-widgets` `ListView` is already lowered by the required-component inlining
into its `Flickable`,
a repeater and scroll bar parts.

After `lower_layouts`,
in the same loop and later,
run:
`default_geometry`,
`synthesize_layoutinfo_v_with_constraint`,
`optimize_single_cell_layouts`,
`lower_absolute_coordinates`,
`z_order`,
opacity and cache-render-hint element lowering,
`visible` to `Clip`,
transform lowering,
shadows,
`clip`,
`lower_accessibility_properties` (when `accessibility` is on),
`lower_repeated_rows`,
materialize fake properties,
layout checks,
globals,
optional inline-all,
image clip rects,
`binding_analysis`,
unique ids,
key binding warnings,
`lower_platform`,
useful-rectangle removal,
`move_declarations`,
aliases,
returns,
constant propagation,
constant conditions,
deduplicated property reads,
unused properties,
structs and enums,
item indices,
and image and glyph embedding.
A generator stopped before `lower_layouts` owns all of that itself.

### The crate cannot stop there

No public item of the crate stops the pipeline before `lower_layouts`.
`load_root_file`,
`compile_syntax_node` and `load_root_file_with_raw_type_loader` all run
`passes::run_passes` to its end;
the raw type loader of the third is the loader before passes,
not a document.
`passes::run_passes` takes the document and runs one fixed sequence,
and every pass module is private or `pub(crate)`,
`lower_layout` included.
`layout.rs` and `object_tree.rs` are public,
but they do not expose the states,
popups,
timers,
repeaters or accessibility passes.
The probe could only see the pre-layout tree by adding two calls inside the crate's own `passes.rs`.
So way 2 in the unmodified crate is closed;
reaching it means carrying a patched or forked `i-slint-compiler` at 1.19.1,
which rises with the desktop app's version.

### What the last form still carries about layouts

The low-level representation keeps more than solved positions:

- A layout element is an `Empty` item whose `layout-cache` property is bound to a solve expression:
  `solve_box_layout(BoxLayoutData { alignment, cells, padding, size, spacing }, repeater_indices)`
  for boxes,
  `solve_flexbox_layout(FlexboxLayoutData { alignment, cells_h, cells_v, cross_axis_alignment,
  cross_axis_line_alignment, direction, flex_props, flex_wrap, padding_h, padding_v,
  spacing_h, spacing_v, width, height }, repeater_indices)`
  for flexboxes,
  and `solve_grid_layout` with organized grid data for grids.
- Each cell carries its `ImplicitLayoutInfo(orientation)(element, width)`,
  which is the child's least,
  preferred and largest size and stretch in that orientation.
- The layout's own `layoutinfo-h` and `layoutinfo-v` are `box_layout_info`,
  `box_layout_info_ortho` or the flexbox info functions over the same cells.
- Each child's `x`,
  `y`,
  `width` and `height` are `LayoutCacheAccess` reads of that cache.
- Repeated cells name their repeater and its templates
  (`WithLayoutItemInfo` with static or repeated elements,
  `layout_repeated` and row templates),
  and `BoxLayoutInfoOrthoWithMeasure` names height-for-width cells.
- A `ListView` is not forgotten either:
  its `RepeatedElement` has `listview: Some(ListViewInfo { content_y, content_height,
  content_width, listview_height, listview_width, prop_y, prop_height })`.
- Source location and element identity per item need `CompilerConfiguration::debug_info = true`
  (`llr::debug_info`),
  which the trial does not set today.

What the last form loses:
a one-cell box layout whose solve the compiler rewrote in `optimize_single_cell_layouts`
no longer has a solve expression and is indistinguishable from a plain `Empty`;
property names for spacing,
padding and alignment are literal fields of the layout data
or moved to the root by `move_declarations`;
component boundaries are gone because components are inlined;
binding names,
states and style defaults are lowered away.
None of those are needed to place and draw the screen,
because the last form already lowered them.

## What each Slint layout becomes in Compose

The brief asks what `VerticalLayout`,
`HorizontalLayout`,
`FlexboxLayout` and `ListView` become.
All four can be read from the last form:

- `VerticalLayout` becomes a vertical Slint-rule layout,
  sketched as `Column` only where Compose's rules give the same numbers;
- `HorizontalLayout` becomes a horizontal Slint-rule layout,
  sketched as `Row` under the same condition;
- `FlexboxLayout` becomes a flexbox Slint-rule layout,
  sketched as `FlowRow` only where its rules agree with Slint's defaults;
- `ListView` becomes a `LazyColumn` driven by the repeater's `ListViewInfo`
  (`content_y` as the list state's offset,
  `content_height` as the content height,
  `prop_y` and `prop_height` for each row's place and height),
  so only rows in view are composed;
- `GridLayout` (not asked,
  but on the same path) becomes a grid Slint-rule layout from `solve_grid_layout`.

Slint's `ListView` already works this way at run time:
`i-slint-core/model/repeater.rs::update_visible_instances` keeps only instances in the viewport
plus about one and a half screens of lookahead,
measures each row as it is instantiated and estimates the rest from cached heights.

### Where plain `Row`, `Column` and `FlowRow` disagree with Slint

The trial's own `support/Layout.kt` exists because Slint's rules differ from Compose's.
A small `.slint` file with four cases (`disagree.slint` in the prototype,
drawn by `slint-viewer`
with its software renderer at 400x600) and the same cases in plain Compose under Robolectric
measure the difference in logical pixels:

- A stretching child with a least size.
  In a 100 tall column,
  a child with `min-height: 40px` and `vertical-stretch: 1` above a 20 tall child:
  Slint's default alignment `stretch` grows the first child to 80 (red `y=0 h=80`,
  blue `y=80 h=20`);
  Compose `Column` leaves it at its least height (red `y=0 h=40`,
  blue `y=40 h=20`).
- Spacing around a hidden child.
  Three 20 wide boxes with 10 spacing and the middle one `visible: false`:
  Slint keeps the hidden cell and its spacing,
  so the third box sits at `x=60`;
  Compose with the hidden child not composed puts it at `x=30`.
  A zero-size placeholder composed in Compose would still keep one spacing but not the cell.
- A wrapping line with children of different heights.
  Three boxes of widths 80,
  80 and 50 and heights 30,
  50 and 20 in a 200x120
  `FlexboxLayout` with 8 spacing:
  Slint's default `cross-axis-line-alignment: stretch` grows the two lines by the free 42,
  so the first line is 71 tall and the third box starts at `y=259` (79 below the container top).
  Compose `FlowRow` with 8 spacing keeps the first line at 50 tall,
  so the third box starts at `y=218`
  (58 below).
- Right to left.
  A row of three 20 wide boxes with 10 spacing under `LayoutDirection.Rtl` in Compose
  mirrors to `x=180, 150, 120`.
  Slint 1.19.1 has no layout-direction property,
  so the same file draws left to right at `x=0, 30, 60` regardless.
  A layout that follows the reading direction must take it from the device answer the plan describes,
  not from a Slint property.

Cases 1 and 2 were then drawn with a small Compose `Layout` written from the rules below,
and its measured bounds reproduced both of Slint's numbers (red 80 and blue at `y=80`;
blue at `x=60`).
Case 3's arithmetic from the rules (lines of 50 and 20,
42 free,
each line grown by 21)
gives the third box at 79 below the container top,
which is Slint's measured place.

The last three cases also show why "ordinary Compose" needs one Compose `Layout` of our own
for layouts rather than plain `Row`,
`Column` and `FlowRow`:
the rules differ in stretching,
hidden cells,
line stretching and direction.

### The rules the shipping layout must follow

Whoever writes the layout support code afresh,
having read neither Slint's source nor the trial's
translation,
needs these rules (read here from `i-slint-core/layout.rs` and its flexbox code,
and checked against the measurements above):

- Every element asks its content for four numbers in each direction:
  least size,
  preferred size,
  largest size,
  and stretch weight.
  For text,
  preferred is one line,
  least is the longest word when wrapping,
  and height is measured at the width the layout assigns (height-for-width).
  Padding and spacing are added around cells;
  percentages resolve against the layout's content box.
- Main axis of a box layout.
  Preferred sizes plus spacing plus padding are asked of the parent.
  When the layout has room and `alignment` is `stretch`,
  free room is distributed to cells in
  proportion to their main-axis stretch,
  each clamped to its least and largest size;
  if every stretch is zero,
  free room is shared equally.
  When the content does not fit,
  cells shrink toward their least size the same way.
  With another `alignment` and spare room,
  cells keep their preferred size and are placed `start`,
  `center`,
  `end`,
  `space-between`,
  `space-around` or `space-evenly`.
- Cross axis of a box layout.
  `cross-axis-alignment: stretch` gives every cell the inner cross size,
  clamped to its least and largest;
  `start`,
  `center` and `end` use the preferred cross size and place it.
  A cell's `cross-axis-self-alignment` overrides the container,
  and `auto` now means `stretch`.
- A hidden cell (`visible: false`) keeps its cell and its spacing,
  draws nothing,
  takes no touch and is not read aloud.
- Flexbox layout.
  Defaults are direction `row`,
  `flex-wrap: wrap`,
  `alignment: start`,
  `cross-axis-line-alignment: stretch` and computed `cross-axis-alignment` (stretch unless set).
  Cells fill a line until preferred widths plus spacing exceed the inner width,
  then wrap;
  directions `row-reverse` and `column-reverse` and `column` flow the other way.
  A line is as tall as its tallest cell,
  and `cross-axis-line-alignment: stretch` grows lines
  by the free cross space;
  items align on the cross axis by `cross-axis-alignment` or their own.
  Main-axis `alignment: stretch` grows items by their stretch factor,
  sharing equally if all are zero;
  items shrink toward their least size under wrap,
  and are not shrunk without wrap.
  Per-cell `layout-order` reorders cells without moving their cache slots.
- Right to left.
  Positions the rules give in the reading direction are mirrored for right-to-left devices
  by the generator or the support layout,
  on both main and cross axes.

## The prototype and its measured numbers

The prototype is one small screen:
the heading "Paper Harbour",
a wrapping line of six buttons (Play,
Add to queue,
Open menu,
Share,
Details,
Clear queue),
two rows with a long wrapping title and a second line,
and a `ListView` of 200 rows with a wrapping title and a second line.
It was drawn in Slint by `slint-viewer` with `SLINT_BACKEND=winit-software` at 360x800,
and in Compose under Robolectric (API 36,
native graphics,
mdpi) with the same Inter variable font.
Text was set at 100% and at 200% (`text-size: 14px` and `28px`).

### Places and sizes, measured

At 100% text:

- Slint's chips,
  as drawn (solid boxes in the screenshot):
  `(16,58,52,33)`,
  `(76,58,113,33)`,
  `(197,58,101,33)`,
  `(16,99,63,33)`,
  `(87,99,69,33)`,
  `(164,99,105,33)`.
- Compose's plain `Column` with `FlowRow` chips:
  `(16,57,52,33)`,
  `(76,57,114,33)`,
  `(198,57,100,33)`,
  `(16,98,62,33)`,
  `(86,98,69,33)`,
  `(163,98,104,33)`.
- Slint's two rows are `(16,144,328,67)` and `(16,223,328,50)`,
  list rows begin at `y=285`.
  Compose's plain rows are `(16,143,328,67)` and `(16,222,328,50)`,
  list at `y=284`.
- The differences are one logical pixel vertically (Slint's Inter line height rounds to 30 and Compose's
  to 29 for the heading) and one pixel in some chip widths;
  the wrapped title's row height (67) and the one-line row height (50) agree.

At 200% text:

- Slint's chips wrap two per line:
  `(16,87,80,50)`,
  `(104,87,202,50)`,
  `(16,145,178,50)`,
  `(202,145,101,50)`,
  `(16,203,114,50)`,
  `(138,203,185,50)`.
- Slint's rows are `(16,265,328,116)` and `(16,393,328,82)`,
  list rows begin at `y=487`.
- Compose's plain `Column` with `FlowRow` chips places the same wraps within one pixel:
  heading 328x58 at `y=16`,
  chips at `y=86`,
  `144` and `202` (Slint:
  `87`,
  `145`,
  `203`),
  widths 81,
  202,
  178,
  102,
  115 and 186 (Slint:
  80,
  202,
  178,
  101,
  114,
  185);
  rows at `y=264` and `391` with heights 115 and 81 (Slint:
  `265`,
  `393`,
  heights 116 and 82),
  list at `y=484` (Slint:
  `487`).
  The differences are the one-pixel line-height rounding of each text,
  added up.
- One trap showed up:
  Slint's `Text` defaults to `no-wrap`,
  while Compose's default `Text` wraps,
  so a heading without `softWrap = false` grew to two lines
  (117 tall) in Compose where Slint drew one line.

The remaining differences come from text shaping:
Slint shapes with its own font stack and Compose with Android's,
so widths can differ by a pixel for the same font.
Sizes and places that a layout decides agreed within that pixel once Compose's text defaults matched.

### What a frame of a fling costs, as counts

Counts come from the prototype's counters:
a composable body counts one composition,
a layout modifier counts one measure,
and a draw modifier counts one draw.
A 72 px scroll step of the 200-row list was made,
then the counters were read.

- Plain Compose `LazyColumn`:
  first 72 px step composed 4 elements and measured 3 counted nodes;
  the second step composed 2 elements and measured 2.
- The trial's way as prototyped (every row alive in a `Column`,
  moved by the scroll offset):
  a 72 px step composed 613 elements,
  and the second step the same.
  This count overstates recomposition in the real trial,
  because the prototype passed the scroll offset
  as a composition input while the trial reads `content_y` while it places each row;
  what it does show is that every element of the 200-row list is touched by one scroll step.
- Draw counts in the Robolectric run stayed 0,
  because Robolectric's Compose host does not rasterize
  frames unless an image is captured;
  measure counts are only the counted wrappers that ran.
  So the composition counts are the measured numbers,
  and the drawn count is open.
- Rows alive:
  the trial's `Rep` in `support/Tree.kt` derives `instances` from the whole model size,
  keeps every instance in `kept`,
  binds each row's `y` from the sum over all earlier rows,
  and its `listView` sums every row's height;
  so a 200-row `ListView` keeps 200 rows alive and recomposes all of them on a scroll,
  where `LazyColumn` keeps the rows in view (4 here) and composes one new row per step.
  This does not explain the emulator finding in the plan,
  that the generated list's frame took up to twice as long as the handwritten one.
  That list,
  `SongList.kt`,
  does not use the helper:
  `built_count` comes from the height of the pane and `first_row` from the scroll position,
  so it holds only the rows in view.
  The extra work in a frame that changed one row is counted in
  [the frame-work audit record](../audit/music-player-generated-list-frame-work-2026-12-31.md).
  (Corrected on 2026-12-31T14:52:00-05:00;
  the page had named the rows kept alive as the cause.)

## The ways, ranked

The three ways the brief names,
with what each gives up:

- **Way 3.
  The last form,
  with the layout facts it carries,
  emitted as Compose layouts.**
  Reads `llr` as today,
  recovers each layout's cells,
  spacing,
  padding,
  alignment and solve kind from
  `solve_box_layout`,
  `solve_flexbox_layout`,
  `solve_grid_layout` and the layout info expressions,
  and emits Compose layouts:
  one Slint-rule `Layout` for boxes and flexboxes,
  and `LazyColumn` for a
  `ListView` repeater.
  Pros:
  the crate is used as published,
  nothing outside the generator changes,
  the output is ordinary Compose that reflows with text size and fonts,
  the list keeps only rows in view,
  and `Grid`,
  `Row` templates and height-for-width cells are all
  present in the data.
  Cons:
  the generator parses layout expressions rather than a typed tree,
  a one-cell box layout folded by `optimize_single_cell_layouts` looks like a plain `Empty`,
  and the support layout must be written fresh from the rules above (none of Slint's code).
- **Way 1.
  The last form,
  positions solved by the generator,
  as the trial does.**
  Reads `llr` and computes every position and size in Kotlin,
  holding no Compose layout for boxes.
  Pros:
  closest to today's working trial,
  no dependence on layout expression shape,
  correct pictures already checked on the owner's phone.
  Cons:
  output is not ordinary Compose (no `Row`,
  `Column`,
  `FlowRow`,
  no `LazyColumn` unless added),
  the support solver reimplements Slint's rules and the trial's copy is translated from GPL source,
  and the long list holds every row alive unless the repeater is mapped to `LazyColumn` anyway.
- **Way 2.
  Stop the compiler before layouts are lowered.**
  Reads the tree with `VerticalLayout` and `FlexboxLayout` still typed and user components not inlined.
  Pros:
  layout structure is already a typed tree with no expression to parse.
  Cons:
  the crate has no public stop;
  it needs a patched or forked `i-slint-compiler` 1.19.1,
  whose version is tied to the desktop app;
  the generator would then own all the passes after `lower_layouts`
  (inlining,
  visibility,
  z-order,
  geometry,
  accessibility and more),
  and any compiler update would move that work.

Ranking:
**Way 3 > Way 1 > Way 2**,
because:

- Way 3 beats Way 1 by doing everything Way 1 does while emitting the Compose layouts and the lazy
  list that D214 and the plan ask for,
  and by keeping only the rows in view of a `ListView`;
  its only extra cost is reading layout data that the last form still carries in full.
- Way 1 beats Way 2 because it uses the published crate and already draws correct screens,
  while Way 2 needs a patched compiler plus a reimplementation of the later passes for no gain
  the last form does not already carry.

## What the first package should contain

So that way 3 can be built:

- `package/compose-from-slint/cli`,
  a command line program as the plan describes,
  reading with
  `i-slint-compiler` 1.19.1 at the version the desktop app uses,
  with `debug_info = true`
  so a stopped run names file and line,
  and refusing any element kind or expression it cannot write.
- A reader that recognises layout elements from their `layout-cache` and layout-info expressions and
  builds one layout node per layout (orientation,
  cells with their element references,
  spacing,
  padding,
  alignment,
  cross-axis alignment,
  wrap,
  direction,
  order,
  repeated cells),
  instead of per-element
  absolute placement.
- An emitter that writes `SlintBoxLayout` and `SlintFlexboxLayout` calls from that reader,
  maps a `ListView` repeater to a `LazyColumn` with the repeater's `ListViewInfo`,
  keeps an explicit
  hidden-cell place for `visible: false`,
  and mirrors for right to left from the device answer.
- Support Kotlin written afresh from the rules in this page (no Slint source in it),
  holding the measure policy for boxes and flexbox and the lazy list support.
- The plan's checks:
  a `.slint` file per element kind and property drawn by both and compared as
  numbers beside the pictures,
  a frame count of a long list beside the handwritten list,
  and a TalkBack check before any screen replaces a handwritten one.

## Open points

- Draw counts per frame could not be measured under Robolectric in this run,
  and the trial-way count recomposed the whole subtree because the prototype fed the offset as an input;
  the plan's frame check should count composed,
  measured and drawn elements on an emulator or
  with Robolectric image capture,
  reading the scroll offset the way the generated code does.
- How far plain `Row`,
  `Column` and `FlowRow` can be used for cases that match Slint's rules exactly
  is not decided;
  the disagreement cases here suggest one Slint-rule layout for all boxes and flexboxes is simpler,
  and it must be checked per property against the rule list.
- `optimize_single_cell_layouts` folds one-cell box layouts away before the last form;
  the generator can still place their single child,
  but padding and alignment of such a layout
  must be read from its remaining geometry bindings or treated as a plain `Empty`.
- The trial's `support/Layout.kt` remains a translation from GPL source and must not ship;
  the rules above are what replaces it.

## What was checked and by whom

Decided:
none;
this is a proposal.
Written by Claude.
Checked by Claude on 2026-12-31:
the prototype screen and disagreement cases in Slint's renderer at 100% and 200%,
the same cases in Compose under Robolectric,
the pass order and public API by reading and probing `i-slint-compiler` 1.19.1,
and the source of `i-slint-core`'s box,
flexbox and list view code.
Not checked:
an emulator frame draw count,
a real phone,
and a shipping support layout (none written).
