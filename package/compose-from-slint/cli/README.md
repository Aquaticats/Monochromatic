# compose-from-slint

Writes Jetpack Compose Kotlin from a `.slint` file and stops,
with the file and line in the `.slint` file,
at everything it cannot write.
It knows no app:
it reads any `.slint` file with Slint's own compiler (`i-slint-compiler`,
exact-pinned
in the repository's Rust dependency catalog to the release the desktop player is built with),
through `TypeLoader::load_root_file` with `keep_raw`,
which parses the file,
resolves its imports,
runs every compiler pass and keeps the early document taken before lowering.
That early document still holds written component,
property,
callback and element names,
component boundaries and resolved expressions;
the generator reads structure and expressions from it and does not use the compiler's lowered last form.
A file Slint's build refuses stops the generator with Slint's own message,
file and line,
and writes no output.

## License

The generator is GPL-3.0-or-later
([`LICENSES/GPL-3.0-or-later.txt`](LICENSES/GPL-3.0-or-later.txt))
with this exception for what it writes,
which every written file carries too
(D213 in [the player's decisions](../../music-player/design/decisions.md)):

> As an additional permission under section 7 of the GNU General Public License version 3,
> you may convey a work that contains output of compose-from-slint,
> including the support files it copies into that output,
> changed or unchanged,
> under terms of your choice,
> so long as that work is not itself a program that generates screens from those support files.

## What it writes

One Kotlin file for each reached `.slint` component,
global,
enum and struct,
plus a `support/` folder of Kotlin
support files copied into the output once for all screens of an app.
A component shared by screens is therefore written once,
and a global keeps one Kotlin object for the whole window.
Each selected component becomes one state class and one composable under its written name in its own file,
and each written element becomes one state field under its written id or a name from its type.
A drawn element with a written id carries that id as its Compose test tag,
including `Path`,
`Flickable`,
`ListView`,
`ScrollView` and the root of an `if` or `for` element,
while only the selected window's own root is named `root`.
Every written property is one `Prop`
(`support/Props.kt`) that holds a plain value,
a live Compose state value or a binding:
an expression reads it as `.value`,
a written binding installs `.bind { ... }` once in the state's `init`,
a constant written expression installs `.init(value)` as a stored value,
and an assignment calls `.set(...)`,
which clears the binding as Slint does.
Only an input property,
a property written at runtime or an animated property owns a Compose state cell;
a plain constant or bound property holds a plain field or closure.
Reading a plain value also reads one shared late-write state,
and a write after that read gives the property its own cell and bumps that state once,
so every reader notices without a cell in the normal case.
The assignment scan in `values_that_never_change.rs` is only a shortcut for speed;
correctness does not depend on it.
An assigned width or height cell is created when a binding first reads that size.
No property other than a list row's item and index is written while Compose composes.

Caching every Int,
Bool,
Color or String binding in Compose `derivedStateOf` was measured on a rented machine and cost more than it saved:
swiping took 1.45 times as long,
single-pixel scroll steps 1.57 times and opening 1.07 times,
while requested memory fell by half;
two equal versions differed by 1 to 2 percent there.
Bindings are therefore left to recompute on read,
except an element's bound `visible`,
which is kept in one `derivedStateOf` so a scope that reads it observes that state rather than the inputs its binding reads and keeps its wake-up when another component's groups move,
while a written constant is stored with `.init` and
an element's layout info is cached in a `derivedStateOf` only because walking the nested layout tree is expensive,
returning at once when no input it read changed.
A component's authored accessibility role,
name and default action travel with the component that writes them,
such as `FocusStop`,
and are applied by that component's composable.

The supported subset of this piece:

- elements:
  `Window`,
  `Rectangle`,
  `Text`,
  `StyledText` (with `@markdown` plain text,
  placeholders and `<u>` underline),
  `Image`,
  `TouchArea`,
  `FocusScope`,
  `Empty`,
  `Path` with `commands` text or `MoveTo`,
  `LineTo`,
  `ArcTo`,
  `CubicTo` and `Close` children,
  `Flickable`,
  std-widget `ScrollView`,
  `TextInput`,
  `PopupWindow`,
  `Tooltip`,
  user components,
  `if` elements and `for` elements
- conditions and repeaters:
  an `if` element gets its own remembered scope state,
  made when its condition turns true and gone when it turns false,
  and a false condition contributes no layout cell or spacing;
  a `for` element walks a number,
  an array or a model,
  gives each row its state at its place in the model,
  holds its item and index as ordinary state properties that update when the model changes,
  and draws each row as its own composable so a changed model row updates its place
- layouts:
  `HorizontalLayout`,
  `VerticalLayout` and `FlexboxLayout`,
  emitted as `SlintHorizontalLayout`,
  `SlintVerticalLayout` and `SlintFlexboxLayout` calls with `Cell` children;
  the layout composables,
  solvers and pure layout-info functions are copied into the output from
  `package/compose-from-slint/compose-support`,
  and both `compile-test` and the conformance bench compile and draw them directly
- `ListView`:
  one `for` row model becomes `SlintListViewElement` over `SlintListView`,
  with live content-y,
  content-height,
  content-width,
  viewport-y,
  viewport-width,
  viewport-height,
  visible-height,
  visible-width and both scroll bar policies;
  a count model stays one count and an array or model is read at the row index,
  never copied into rows;
  `ensure-row-visible` becomes a call that reveals the named row
- scroll bar policies:
  `ScrollBarPolicy.as-needed`,
  `always-off` and `always-on`,
  and `ScrollBehavior.instant` and `smooth`
- properties:
  place,
  size,
  visibility
  (a hidden layout or element draws nothing and takes no presses,
  focus or screen-reader place,
  while a hidden cell inside a layout keeps its place and spacing as Slint does;
  a component whose tree draws only plain rectangles is composed only while it shows,
  and one with no written child only while its own fill,
  border,
  shadow or opacity can paint),
  opacity
  (an element under 1 draws its drop shadow,
  fill,
  border and children as one picture,
  read in the draw phase so a fade recomposes nothing,
  while an element at 1 adds no layer),
  fills,
  borders
  (drawn before a rectangle's children,
  so a child patch in the page colour hides the border behind it),
  corner radii and drop shadows,
  path viewbox,
  fill rule,
  stroke width,
  line caps and joins,
  text content,
  font,
  colour,
  alignment,
  wrap,
  overflow and `max-lines`,
  letter spacing,
  `line-height-factor` on `Text` and `TextInput`,
  picture source and fit,
  touch `enabled`,
  `pressed`,
  `has-hover`,
  `mouse-cursor`,
  `mouse-x`,
  `mouse-y`,
  `pressed-x`,
  `pressed-y`,
  `clicked`,
  `moved`,
  `pointer-event` and `scroll-event`,
  `absolute-position`,
  focus `enabled`,
  `focus-on-click`,
  `focus-on-tab-navigation`,
  `has-focus`,
  `forward-focus`,
  `key-pressed`,
  `key-released`,
  `capture-key-pressed`,
  `capture-key-released`,
  `focus-gained`,
  `focus-lost`,
  `focus-changed-event`,
  `.focus()` and `.clear-focus()`,
  Flickable `content-x`,
  `content-y`,
  `content-width`,
  `content-height`,
  the `viewport-*` aliases,
  `interactive`,
  `mouse-drag-pan-enabled`,
  `flicked`,
  and `changed content-x` or `changed content-y` handlers,
  ScrollView `enabled`,
  `vertical-scrollbar-policy`,
  `horizontal-scrollbar-policy`,
  `visible-width`,
  `visible-height` and `scrolled`,
  the layout constraints (`min-width`,
  `max-width`,
  `min-height`,
  `max-height`,
  `preferred-width`,
  `preferred-height`,
  `horizontal-stretch`,
  `vertical-stretch` and
  `cross-axis-self-alignment`)
  and percent `width` and `height` bindings
- linear subpixel text advances (`TextMotion.Animated`) with zero inherited tracking,
  and the host-resolved family with its optical size and grade axes,
  so a generated text's width matches Slint's to the pixel
- animations and state overrides:
  `animate` with `duration`,
  `delay`,
  `easing`,
  `iteration-count` and `direction`,
  `states` with `when`,
  `in`,
  `out` and `in-out` transitions,
  `Timer` with `interval`,
  `running`,
  `triggered` and its `start()`,
  `stop()` and `restart()` controls,
  and `animation-tick()`
- bindings,
  constants,
  conditions,
  `min` and `max`,
  an array's `length` as the Kotlin list's `size`,
  a color's `.red`,
  `.green`,
  `.blue` and `.alpha` as bytes,
  user callbacks and callbacks invoked from them
- bodies:
  `function` and `public pure function` with parameters and results,
  `let`,
  `if`,
  blocks as statements and values,
  `return`,
  compound assignments,
  callback handlers with results and early returns,
  `init =>` run inside out,
  `changed property =>` queued for a later turn,
  calls of functions and callbacks on this component,
  a child and a global,
  and an element reference handed on as a value
- what a screen reader hears through `accessible-role` with every Slint role,
  `accessible-label`,
  `accessible-description`,
  `accessible-value` with `-minimum`,
  `-maximum` and `-step`,
  `accessible-checked` and `-checkable`,
  `accessible-enabled`,
  `accessible-expanded` and `-expandable`,
  `accessible-item-index`,
  `-count`,
  `-selected` and `-selectable`,
  `accessible-delegate-focus`,
  `accessible-live-region`,
  `accessible-read-only`,
  `accessible-placeholder-text`,
  `accessible-action-default`,
  `-increment`,
  `-decrement`,
  `-set-value` and `-expand`
- children slots:
  a component with `@children` or an implicit builtin-root slot takes a content parameter,
  a slot-taking base forwards it,
  a layout slot's children become its cells,
  and its direct children also feed the layout's pure info cells;
  named slots and slot forwarding are refused by name
- two-way bindings:
  a `<=>` link becomes `Prop.linkTwoWay` in the state init,
  before ordinary bindings,
  with the right-hand value or binding winning at the start,
  across elements,
  component instances and globals

A `Text` limited by `max-lines` wraps as Slint wraps and trims its last kept line by whole letters until
an ellipsis fits,
so the cut lands at Slint's letter.
A text's `vertical-alignment` places its line box at the top,
center or bottom of a taller layout cell,
for `Text`,
`StyledText` and max-lines text alike.

Everything else is refused with its file and line,
never skipped:

- `GridLayout`
- a `ListView` with no `for` row model,
  one that sets `content-height`,
  `content-width`,
  `viewport-height` or `viewport-width`,
  and any other ListView property or function outside the list above
- states,
  transitions and animations
- two-way bindings through struct fields or into repeated-row model data,
  and callback aliases

- two-way bindings,
  spring easings,
  angle interpolation and states that change another element's property
- menus,
  `double-clicked` and `KeyBinding` (`@keys`),
  `PointerEvent.modifiers`,
  custom fonts,
  `QuadraticTo` path children and unwritten `Path` properties,
  drop-shadow spread,
  embedded pictures,
  markdown features other than plain text,
  placeholders and `<u>`,
  StyledText selection and links,
  and any element or function outside the list above
  (a function on a child element is refused by its name and line)

## Running it

```sh
pants --no-pantsd export-codegen //package/compose-from-slint/cli:build
```

The built binary is this package's `target/release/compose-from-slint`.
Every option is a flag and no environment variable steers the program:

```sh
compose-from-slint \
  --slint-file example/one_rectangle.slint \
  --component OneRectangle \
  --kotlin-package test.screens \
  --output-folder out
```

- `--component` names one window to write and may be repeated,
  so one run writes every listed screen and each
  reached component,
  global,
  enum and struct to its own file;
  `*` adds every exported component of the root file.
- `--style-folder` supplies Material 3 `.slint` parts;
  without it Slint's `fluent` style is read.
- `--app-drawn Name` names a component the app draws itself and may be repeated:
  its body is neither checked nor written,
  the layout row-size check ends at its wrapper,
  and the generator writes its state class with the public properties,
  callbacks and functions,
  an `<Name>App` interface the app implements,
  and a composable that wraps the app's part in the root's layout,
  visibility and focus scope;
  every screen reaching it takes that interface in its state constructor,
  so a missing implementation is a Kotlin compile error.
- `--heading Name` names the component whose elements are headings for assistive technology:
  each element of that component is written with Compose's `heading()` semantics,
  also when it stands in an `if`,
  a `for`,
  a component that inherits it or another component;
  a name that no component has is refused.
- `--list-what-is-missing` writes nothing and prints every refusal with its file,
  line and kind,
  once for each place,
  including the gaps only the writer finds.

## Examples

`example/` holds one `.slint` file per element and property,
each with a sentence about what it shows
on its first line.
`example/open_pill.slint` is the shortened `OpenPill` from the player's `bars.slint`,
with `Theme`,
`StateLayer`,
`FolderOpenGlyph` and `FocusStop` as the smallest stand-ins under the written names.
`example/flex_rows.slint` shows an `if` cell and `for` rows inside a real `FlexboxLayout`.
`example/headings.slint` shows a heading in an `if`,
in a `for` and in a component of its own with `--heading HeadingText`.
`example/children_slots.slint` shows `@children` at a component root,
inherited by a stop-like component,
and inside a vertical layout with a direct child,
an `if` child and a `for` row.
`example/two_way.slint` shows links between a page and its panel,
across a component instance to the window,
and with a global.
`example/app_drawn.slint` shows a component the app draws itself,
used in a layout,
under `if` and `visible`,
linked two-way,
with its callback and public function,
and placed a second time as the wide form;
its unsupported `GridLayout` body is ignored,
so the example is generated only with `--app-drawn DrawnPane`.
`tests/writing_a_window.rs` checks the generated names and bindings and every refusal.
`tests/writing_functions_and_handlers.rs` checks the body examples and the element reference listing.
`tests/writing_children_and_two_way_bindings.rs` checks the slot and two-way output and refusals.

## Adding a new piece

Keep the support shapes every branch shares:
`Prop` and `Cb` in `support/Props.kt`,
`ItemState` in `support/Items.kt` with `infoH(ownHeight)` and `infoV(assignedWidth)` as its pure layout info,
and `Cell` in the copied `SlintBoxLayout.kt` as the one layout cell.
A new element kind adds its state class under `support/`,
its view in `support/Drawing.kt` (and its state wrappers in `support/LayoutStates.kt` when it is a layout),
its name to `ALLOWED_ELEMENTS` and property table in `src/checking_what_can_be_written/property_tables.rs`,
its `item_state_class` mapping in `src/writing_kotlin/element/kinds.rs`,
and its call in `render_view_call` in `src/writing_kotlin/tree/views.rs`.
A new layout also adds its layout cell list in `src/writing_kotlin/component/layout_cells_and_counted_children.rs`
and copies its support sources through `src/support_files.rs` from `package/compose-from-slint/compose-support`.
Add one Rust test for the written text and one drawn check in `compile-test`.

## Checks

```text
pants --no-pantsd export-codegen //package/compose-from-slint/cli:lint.clippy
pants --no-pantsd export-codegen //package/compose-from-slint/cli:test
```

`compile-test` is a small Gradle Android module of its own.
Its `generateKotlin` task runs the generator on `OpenPill` and every example in `example/`,
and its `generatePlayerScreens` task writes all twenty player screens from the repository's `.slint` files
into a second package in the same module;
both compile the output with the Kotlin compiler and Compose,
and the module runs Robolectric tests that draw the examples,
read the TalkBack tree,
read "Open folder" as one TalkBack button,
click it and change `icon-only`,
check functions,
handlers,
init callbacks and global callbacks,
and draw the `if` and `for` examples and the real layouts.
Run its Pants task,
which builds the generator first:

```sh
pants --no-pantsd export-codegen //package/compose-from-slint/compile-test:test
```

To run it after building the generator by hand:

```sh
cd package/compose-from-slint/cli && cargo build --locked
cd ../compile-test
../../music-player/android-app/gradlew --project-dir . :app:testDebugUnitTest --no-daemon --console=plain
```

The player-screen check is `GeneratedPlayerScreensCompileTest`:
it confirms the generator wrote each of the twenty
screens from the current `.slint` files and that their Kotlin state and file classes compiled.
On a rented 8-vCPU Beam machine on 2027-01-01 the check,
including generating every example and all twenty player
screens and compiling them,
took 172 seconds.
`pants --no-pantsd export-codegen //package/compose-from-slint/compile-test:test` runs it with the module's other tests,
and the `compose-from-slint-kotlin-tests` push check runs that task,
so a `.slint` file that no longer compiles on Android turns a push check red.

## Status


## Animations, states and timers

`animate` blocks become `bindAnimated` on the written property,
or `animate` on a Flickable's live offset when no binding is written,
with a `SlintAnimationSpec` built from the
evaluated `duration`,
`delay`,
`easing`,
`iteration-count` and `direction`,
and every animation is disabled
while `SlintMotionRuntime.reducedMotion` is true.
An element whose written place or size animates is placed in the layout phase,
reading its bounds during placement,
and reports a size inside its parent's bounds while it keeps its written size and overflows as Slint does.
`states` write a `SlintStateSelection` from their `when` conditions and each overridden property keeps one
binding whose `in`,
`out` and `in-out` transitions select their animation from the selected and previous state.
A `Timer` becomes a `TimerState` field and a `TimerEffect` call in the tree,
and `animation-tick()` reads the
shared frame clock.
`ReducedMotion()` reads the host answer (`HostAnswers.reducedMotion` through `LocalSlintContext`) instead of a
constant.
The player's files use 21 `animate` blocks (properties `x`,
`width`,
`opacity`,
`background`,
`content-y`,
floats and `duration`/`delay`/`easing` with `linear`,
`ease-out`,
`ease-in-out` and `cubic-bezier`) and 10
`Timer` elements with `interval`,
`running`,
`triggered`,
`start()`,
`stop()` and `restart()`.
What the player's files do not use is either written and tested (`direction`,
`iteration-count`,
`states`,
`animation-tick()`) or left refused with its line (spring easings,
angle interpolation,
cross-element state
changes).

## List views

A `ListView` is written as one `SlintListViewElement` call with one row at each place in its model.
The row count is the model size as a number and each row reads its item at the row index,
so a list of a million rows never becomes a million objects.
Each row becomes its own remembered scope at its place in the model,
with the item and its index as ordinary properties that take the model's values before the row view composes when the model changes.
Slint rows carry no keys,
so equal rows,
two headings and different rows with the same hash all draw,
and a row's state belongs to its place in the model as it does in Slint.
This is the lazy form the song-list audit names as fast as the handwritten list.

The generated scope creates the runtime list state with `rememberSlintListViewState` and attaches it
before any binding in that scope reads the list.
The written properties map to the list's live projections:
`content-y` and `viewport-y` read and write the list offset,
`content-height` and `content-width` read the measured content,
`visible-height` and `viewport-width` read the viewport,
and `vertical-scrollbar-policy` and `horizontal-scrollbar-policy` set the scroll bar policies.
`list.ensure-row-visible(row, behavior)` becomes `ensureRowVisible` with the row and behavior.

`SlintListViewElement` and `ListViewElementState` live in `support/ListViewElement.kt`,
copied with the other support files.
The list and a `Flickable` record the width and height Compose assigns them,
so a row or binding that reads the element's width measures at the layout's size.
`ListViewElementState` answers its pure layout info with least 50 px on both axes,
preferred zero and stretch one,
as Slint's ScrollView style does,
so a list in a layout's conditional child is measured without drawing it.
The runtime list and its scroll bar come from `compose-support`.
`compile-test` provides a small stand-in for them and draws `example/list_view.slint` and
`example/million_rows.slint`.

## What a screen reader hears

`support/Accessibility.kt` maps each authored accessibility property onto Compose
semantics,
and `support/Drawing.kt` attaches it to every drawn builtin and component root.
A layout element with authored accessibility is wrapped in `SlintSemantics` so its role,
label and count sit above its children.
`accessible-role` maps onto Compose's `Role` where a matching value exists,
with `list-item` becoming a button and `spinbox` a value picker;
`list` and `list-item` also map to `CollectionInfo` and `CollectionItemInfo`,
`groupbox` to a named traversal group,
`radio-group` to a selectable group,
and `slider` and `spinbox` ranges to `ProgressBarRangeInfo`.
`accessible-label` and `accessible-description` are the content description,
so TalkBack says the explanation after the name;
the description of a `list-item` is its state description instead,
because it says how the item stands in its list ("Current track"),
and TalkBack says a state before the name;
a radio button reports `selected` and a switch or checkbox `toggleableState`,
and only roles that offer a click get the default action.
`accessible-action-set-value` becomes the progress action,
`-increment` and `-decrement` become custom actions,
and `-expand` becomes the expand or collapse action,
or the long-press action labeled `Open menu` when the element authors no open or expandable state.
An element with `accessible-role: none` clears its semantics and its children,
and a text with an authored label replaces its drawn characters so a listener hears it once.
A component named by `--heading` writes each element with `heading()`,
so TalkBack's heading navigation stops on it;
the app supplies its own heading component,
such as the player's `HeadingText`.

The compile test draws `example/accessibility.slint` under Robolectric and checks
roles,
names,
descriptions,
checked and selected states,
list places,
ranges and actions,
read-only and placeholder hints,
live regions,
and the same semantics at 200 percent text
and from right to left.
`slint-viewer` was not used for these claimed numbers;
the test reads the Compose semantics tree.

## Functions, handlers and callbacks

Function declarations become methods on the state class or global object.
Handlers become lambdas,
labeled when they return early.
A callback with a result returns its type's default when no handler is set.
`init` callbacks run once the whole part is made,
children before their parent:
`SlintInitCode` keeps them until the part has its own bindings
and the values and links that the part around it hands over.
`changed` callbacks register on their prop after bindings and run from `SlintChangeQueue`
in the next composition turn,
at most ten passes,
only when the value differs from the value at the last run.
An element reference becomes the path of that element's state object.
Slint's floor,
ceil and round return `Int`,
round is halfway away from zero,
and `/` is Float division that truncates toward zero when cast to `Int`.
The examples `functions.slint`,
`handlers.slint`,
`init_callback.slint`,
`init_callback_after_values.slint`,
`global_callback.slint` and `element_reference.slint` show each shape.
`element_reference.slint` writes the timer and its restart function as well.

## Path and drop shadow

A `Path` is written from its `commands` SVG string or from `MoveTo`,
`LineTo`,
`ArcTo`,
`CubicTo` and `Close` children,
with `viewbox-x`,
`viewbox-y`,
`viewbox-width`,
`viewbox-height`,
`fill`,
`fill-rule`,
`stroke`,
`stroke-width`,
`stroke-line-cap` and `stroke-line-join`.
A component that inherits `Path` extends the support `PathState` and draws through the support `Path` view.
A `Rectangle` writes `drop-shadow-blur`,
`drop-shadow-offset-x`,
`drop-shadow-offset-y` and `drop-shadow-color`,
including with rounded corners.
`example/path.slint` and `example/drop_shadow.slint` show both pieces,
and `tests/writing_a_window.rs` checks their bindings and their refusals.
`QuadraticTo`,
unwritten `Path` properties such as `fit`,
`clip` and `stroke-miter-limit`,
and unwritten `Rectangle` shadow properties such as `drop-shadow-spread` are refused by name and line.

## Flickable and ScrollView

A `Flickable` writes a `FlickableElementState` field and calls `SlintFlickableElement` with its children.
The state exposes `contentX`,
`contentY`,
`contentWidth`,
`contentHeight`,
`viewportX`,
`viewportY`,
`viewportWidth`,
`viewportHeight`,
`interactive`,
`mouseDragPanEnabled` and `flicked`,
and `changed content-x` or `changed content-y` handlers observe those live properties.
Its runtime is `rememberSlintFlickableState()` from the support package,
which uses Compose's `ScrollState` so a finger flings as Android flings,
and adds wheel scrolling,
Page Up,
Page Down,
Home and End keys,
focus reveal,
and screen-reader scroll actions.
A std-widget `ScrollView` writes a `ScrollViewElementState` field and calls `SlintScrollViewElement`,
which draws its vertical and horizontal bars over the same scrolling content.

Slint's `Flickable.scroll-to` function is refused by name at its line:
the compile-test fixture `flickable_scroll_to` shows the refusal.
Other Flickable or ScrollView properties and functions outside the list above are refused by their name and line.

`example/flickable.slint` is cut from the player's Settings page with invented words,
and `example/scroll_view.slint` wraps an invented page body in a ScrollView with its bars.
The compile test generates both.

## Children slots and two-way bindings

A component that writes `@children` takes an optional content parameter and invokes it at the
placeholder's parent and child index.
A builtin-rooted component used with supplied children takes an implicit content parameter for
children after its own,
as Slint's inlining does;
only components that receive children get that parameter.
A component inheriting a slot-taking base forwards the content parameter to its base's composable.
When the slot's parent is a `HorizontalLayout`,
`VerticalLayout` or `FlexboxLayout`,
the parameter has the layout's `SlintBoxScope` receiver so supplied children become cells,
and direct supplied children are also passed to the layout's pure info cell list;
`example/children_slots.slint` fills its 200 by 120 slot at Slint's measured places,
including a direct child,
an `if` child and two `for` rows.
Named slots and slot forwarding are refused by their own name and line,
and `children_slots.slint` is drawn under Robolectric on the rented machine with a real click
on a child inside the inherited stop.

A `<=>` binding emits `target.linkTwoWay(other)` in the state class init before ordinary bindings.
`Prop.linkTwoWay` delegates the left property to the right,
so the right-hand property's starting value or binding wins,
every write on either side updates the one shared value,
and a chain of links joins one shared property across component boundaries.
Two-way bindings through a struct field and into repeated-row model data are refused by name and line.
`example/two_way.slint` links a page's `scroll-y` to its panel's `content-y` and the window's
`page-scroll`,
and links the dial and the window to the global `Meter`;
its drawn text and property values are checked under Robolectric after real clicks on each side,
and the global is reset before each case because it is one singleton for the run.
A test beside the screen counts recompositions and sees that changing the page chain recomposes
only the page reader and changing the dial recomposes only the dial reader.

## Sizes and stretch

Every supported element takes `min-width`,
`max-width`,
`min-height`,
`max-height`,
`preferred-width`,
`preferred-height`,
`horizontal-stretch`,
`vertical-stretch` and
`cross-axis-self-alignment`,
written directly,
through a binding,
or inherited from a component's root.
Each becomes a `Prop` on the element state and reaches both the `Cell` or `SlintBoxCell`
that its parent layout reads and the element's own `infoH` and `infoV`.
A read of `preferred-width` or `preferred-height` without its own written binding
uses `intrinsicInfoH` or `intrinsicInfoV` instead,
which leaves out the element's own written width or height and its stretch as Slint's preferred size does.
So a row whose height follows its content's preferred height while its content fills that height
draws without a binding loop,
and a layout whose `horizontal-stretch` asks its own preferred width draws without one too.
A `width` or `height` written as a percentage,
including `100%`,
becomes `widthPercent` or `heightPercent` on the cell,
and a percent width in a preferred-height lookup resolves against the size the parent assigned.
A preferred-height lookup on an element with no written width measures at the width Compose assigned it,
as Slint reads the element's own width when its vertical layout info is asked without a width constraint,
so a row whose height follows its content wraps at the width its parent gives it.
An element's `width` or `height` read by a child resolves to the length Compose assigned
when no fixed binding is written,
so a `parent.width` or `parent.height` expression follows the solved cell.
A read of another component's `width` or `height` follows a length that component wrote on its root,
so it is known before the component's first measure and while its parent layout hides it.
A component root takes its written length,
or the bounded size its parent offers,
before its children compose,
so bindings that read the root's width or height see a number on the first drawing.
A child whose width or height binding names its parent's own size is marked
`widthFillsParent` or `heightFillsParent`:
a layout solves that axis without reading the binding back as the child's fixed size,
its cell is stretched there whatever the layout's own alignment says,
and a placed child fills the parent's final box,
measured at its content size first.
A component root that draws its children sizes its box from their content,
then fills each child that follows the parent to that final box;
a root in a lazy list therefore grows and shrinks with its lines
instead of pinning the height it was first assigned.
A non-layout element with unplaced children merges its layout info into its own,
as Slint does:
its minimum and preferred size take the largest child values,
its maximum and stretch take the smallest child values,
and its written constraints merge first while a parent layout still overrides them as a cell.
A layout element's own layout info is its cells' result,
and its written constraints apply only when a parent layout reads it as a cell.
A box's cross-axis preferred size is the largest preferred size of its cells,
not lifted to the largest minimum size,
so a height-for-width cell whose minimum height at its narrowest width is taller than its preferred height at its preferred width keeps its one-line preferred height.
A horizontal flexbox cell's cross-axis minimum and maximum come from its height at its own preferred width,
and a row flexbox's vertical info solves its cells' main sizes at the width it is given,
so wrapped text reports the height its line needs and a shorter row keeps its cells inside it.

Slint also allows a percentage `preferred-width` or `preferred-height`;
the generator refuses it by property name and line because the layout support has only absolute preferred overrides.

`example/layout_constraints.slint` shows a component root's inherited limits,
a binding that depends on the window,
a 100 percent width,
a parent-sized child and centre and end self-alignment.
`example/preferred_height_row.slint` shows a row whose height follows its content's preferred height
while that content fills the row's height without a binding loop.
`writing_layout_constraints.rs` checks the written bindings and cells and the percentage refusal.
`GeneratedLayoutConstraintsTest` draws the example under Robolectric and compares its bounds
with the numbers `slint-viewer` 1.19.1 drew in the repository's nested session,
then checks double text and right-to-left placement and the screen-reader names.
`GeneratedPreferredHeightTest` draws the preferred-height row.
`example/component_height_read.slint` shows a placed marker reading a hidden component's written height,
and `GeneratedComponentHeightReadTest` draws it on the first drawing.

## Text input

A written `TextInput` becomes one `TextInputState` field under its written id,
drawn by the support `TextInput(state)` view.
`support/SlintTextInput.kt` is copied from `package/compose-from-slint/compose-support` with the other support files,
and `support/TextInputItem.kt` is the generator's own wrapper around the text field state:
it keeps the element's layout,
opacity,
test tag and screen-reader properties on `ItemState`,
while `SlintTextInputState` keeps Compose's text field state,
selection and input method composition.

The properties a field can write or read are
`text`,
`font-family`,
`font-size`,
`font-weight`,
`font-italic`,
`font-variations`,
`letter-spacing`,
`color`,
`horizontal-alignment`,
`vertical-alignment`,
`wrap`,
`single-line`,
`read-only`,
`input-type`,
`enabled`,
`selection-background-color`,
`selection-foreground-color`,
`has-focus`,
`has-selection`,
`cursor-position-byte-offset`,
`anchor-position-byte-offset`,
`preedit-text`,
and the common place,
size,
visibility,
opacity and layout order properties,
besides the accessible role,
label,
description and value the field support maps.
The callbacks are `edited`,
`accepted`,
`key-pressed` and `key-released`,
the last two taking Slint's `KeyEvent` with its `text`,
`modifiers` and `repeat` fields and returning `EventResult.accept` or `EventResult.reject`.
The functions are `set-selection-offsets`,
`select-all`,
`clear-selection`,
`copy`,
`cut`,
`paste`,
`focus` and `clear-focus`.

`text` is written in both directions:
a written binding feeds the field through `TextInputState`,
a user edit adopts the typed text and clears the binding as Slint does,
and an external write keeps an input method's composing letters as the support text field does.
No property is written while Compose composes;
the wrapper copies bound values into the text field
and the field's results back to the generated `Prop`s in a `SideEffect`,
and only when a value differs.
`preedit-text` is the characters inside the composition range,
so a binding that reads it,
such as `field.text == "" && field.preedit-text == ""`,
changes while the letters are still unfinished.
`cursor-position-byte-offset` and `anchor-position-byte-offset` are UTF-8 byte offsets as Slint counts them,
converted to and from Compose's UTF-16 indices by the support field.

`focus()` and `clear-focus()` on a `TextInput` use the text field's own focus requester and focus manager,
and `has-focus` follows the field's `onFocusChanged` answer.
Focus scopes,
the focus host and the window's Tab order are written by the focus piece;
the two still meet at `TextInputState.hasFocus`,
its `focus()` and `clearFocus()` methods,
and the host's scope registry:
a text field is not yet a scope in that registry,
so a forwarded focus target that is a field still needs that bridge;
Tab from a focused field continues from the last Slint scope's declaration-order place.
The popup piece's return-focus path meets the same host when a menu closes,
and the text field and popup writers own those two joins.

What the text field support leaves out stays refused with its file and line:
`page-height`,
`text-cursor-width`,
`input-method-hints`,
`font-metrics`,
the `cursor-position-changed` callback,
and the `undo` and `redo` functions.
A custom password mask character is not a property of Slint's `TextInput`;
the support masks a password with `*`.

The example `example/text_input.slint` cuts the shapes of the player's three fields with invented words:
a property-bound number field,
a multi-line body field whose selection is reported through byte offsets,
a read-only field,
a number-only field,
an empty hint that depends on both `text` and `preedit-text`,
a preedit probe,
and buttons for focus,
selection,
copy and paste.
`tests/writing_text_input.rs` checks the generated text,
the support files and every refusal by name and line.
`compile-test`'s `GeneratedTextInputTest` draws the generated example under Robolectric and checks:
- typing `é`,
  `花` and `👋` through the generated screen and reading back offsets 2,
  5 and 9 from its report function;
- holding an unfinished input method composition while a value beside the field changes,
  with the empty hint and preedit probe changing before the commit and the composing letters surviving;
- focus and its changed callback,
  Escape through `key-pressed`,
  typing into the number-only and read-only fields,
  Enter through `accepted`,
  and select,
  copy,
  clear,
  cut and paste through real button clicks;
- one typed letter and one caret move,
  counting screen compositions and window measures.

In the Robolectric run of this workstation on 2027-01-01,
all four `GeneratedTextInputTest` cases passed and reported:

```text
PERF generated text-input typed screenCompositions=0 windowMeasures=0 allocationsBytes=970528
PERF generated text-input selected screenCompositions=0 windowMeasures=0 allocationsBytes=56032
```

Those numbers rest on the Robolectric run in this package's compile test;
`slint-viewer` numbers for the text field itself are in
[`package/compose-from-slint/compose-support/README.md`](../compose-support/README.md).

## Focus scopes, key handlers and touch events

A written `TouchArea` becomes one `SlintTouchAreaElementState` field drawn through `SlintTouchAreaElement`,
which drives the real `SlintTouchArea` in the copied `SlintTouchInput.kt` instead of the old drawing stand-in.
It carries `enabled`,
`pressed`,
`has-hover`,
`mouse-cursor`,
`mouse-x`,
`mouse-y`,
`pressed-x`,
`pressed-y`,
`clicked`,
`moved`,
`pointer-event` and `scroll-event`,
and `absolute-position` reads the touch area's window place from its support state.
A generated `FocusScope`,
and a component whose root inherits one,
becomes a `SlintFocusScopeElementState`
drawn through `SlintFocusScopeElement` over the real `SlintFocusScope`.
It carries `enabled`,
`focus-on-click`,
`focus-on-tab-navigation` and `has-focus`,
the six key and focus callbacks,
`key-pressed`,
`key-released`,
`capture-key-pressed`,
`capture-key-released`,
`focus-gained`,
`focus-lost`,
`focus-changed-event`,
and the calls `.focus()` and `.clear-focus()` from init,
handlers and functions.
Slint's compiler lowers `forward-focus` before the generator sees the file;
the generated focus call on a component root becomes an `override fun focus()` or `override fun clearFocus()`
that forwards to that component's inner target.
`SlintTouchAndFocusElements.kt` and `SlintFocusOrder.kt` are copied with `SlintTouchInput.kt`,
`SlintFocusScope.kt`,
`SlintFocusHost.kt`,
`SlintKeyEvents.kt` and `SlintDoubleShift.kt` from
`package/compose-from-slint/compose-support`.

A screen that reaches a focus scope gets one `SlintFocusHost` wrapper,
and each component,
`if` branch and repeated row carries its declaration-order path,
so Tab and Shift+Tab walk the order in the file across component calls,
branches and rows.
The app that places a generated screen sets `LocalSlintFocusWholeWindow`:
its default `true` keeps Slint's wrapping inside the host,
while `false` hands Tab and Shift+Tab on to Compose's own window focus order at the host's edges,
so a page placed beside hand-written controls does not trap the keyboard.
Key callbacks receive Slint's `KeyEvent` text,
modifiers and `repeat`,
answer `accept` or `reject`,
and the `Key.*` names arrive as their Slint characters.
`@testable` is enabled for the compiler so an example's measured properties can be read back by `slint-viewer`;
it changes nothing the generator writes.
`double-clicked`,
`KeyBinding` and reading `PointerEvent.modifiers` are refused by name and line,
as Slint allows more than this piece writes.
The text field and popup writers meet this piece at `TextInputState.hasFocus`,
its `focus()` and `clearFocus()`,
the focus host's scope registry and the popup return-focus path;
those joins belong to their own runs.

### Focus and touch examples

`example/focus_row.slint` is a row of focusable stops with invented names:
Tab and Shift+Tab walk them,
clear-focus,
programmatic focus from a handler and a function,
a component with `forward-focus`,
and Return activation.
`example/focus_list.slint` is a list of invented songs whose ringed row moves with the arrow keys,
opens with Enter,
and carries a focus scope inside an `if` and inside a row place.
`example/root_key_scope.slint` is a root scope that hears Ctrl+F in its capture handler,
Escape in its normal handler,
clears focus and refocuses,
and has a focus scope inside an `if`.
`example/touch_events.slint` is a touch probe and a list row with pointer events,
movement,
hover,
press coordinates,
window place and wheel events;
the row rejects the wheel so the list scrolls.
`example/touch_long_press.slint` is a row whose `Timer` opens a menu on a long press,
while a right press opens it at once and a release plays no row.
`example/touch_cancel.slint` puts such a row inside a generated `ListView` and inside vertical and sideways
`Flickable`s,
and `GeneratedTouchCancelTest` checks that a slow drag cancels the press once,
clears `pressed` and opens no timer,
while a move inside the touch slop keeps its press and a lift clicks.
`compose-support/fixtures/slint_focus_touch_examples_measurements.json` holds the bounds and
`@testable` property snapshots `slint-viewer 1.19.1` drew for those examples in the nested headless session.
`tests/writing_a_window.rs` checks the written Kotlin for every example and the refusal fixtures;
`compile-test`'s `GeneratedFocusAndTouchTest` replays the interactions under Robolectric with real clicks,
keys,
mouse,
touch,
the Compose clock and TalkBack semantics,
and `GeneratedFocusAndTouchPerformanceTest` counts one focus move,
one activation and one touch press and release.
The test passes at 200 percent text and from right to left too.
In the Robolectric run of this workstation on 2026-12-31,
all focus and touch cases passed and the performance case reported:

```text
PERF generated focus-move screenCompositions=0 chosenReads=0 windowMeasures=0
PERF generated focus-activate screenCompositions=0 chosenReads=1 windowMeasures=0
PERF generated touch-press screenCompositions=0 clicksReads=0 windowMeasures=0
PERF generated touch-release screenCompositions=0 clicksReads=1 windowMeasures=0
```

## Fonts, the window icon and the host operating system

The generator reads Slint's compiler from the player's fork,
at the revision the catalog entry `[catalogs.slint-fork]` names,
so the player's `font-variations`,
`default-font-family` and
`default-font-variations` properties are part of the early document.
`font-family`,
`default-font-family`,
`font-variations` and `default-font-variations`
are written on `Text`,
`StyledText` and `TextInput`.
The window's `default-font-family` and `default-font-variations` reach every text below it
through composition-level defaults.

A generated screen asks the host for a family by its name and its axis values
(`SlintFontHost`,
`SlintFontRequest` and `SlintFontAxis` in `support/SlintFonts.kt`);
it does not name an app font resource.
The support parses Slint's CSS-style variation list,
resolves `opsz` with the same
non-linear text scale Compose uses to draw the text,
and keeps one made family while the family name and resolved axis values stay equal.
`Support`'s family cache is shared below the window,
so a scroll or a recomposition
makes no new family.
The pure measuring in `SlintTextMetrics` takes the same resolved family,
so its widths and heights come from the same axes as the drawing.

A `Window`'s `icon` is accepted and left undrawn,
since an Android window has no icon of its own.
`Platform.os` reads the host answer in `SlintPlatform.os`,
defaulting to
`OperatingSystemType.Android` and allowing a host to report another Slint value.
Slint's standard `Palette.color-scheme` reads `SlintPlatform.systemDark`
and its generated `E_ColorScheme` constants.
A component whose root inherits `HorizontalLayout`,
`VerticalLayout` or `FlexboxLayout`
extends that layout's support state
and draws its written children as layout cells.

`example/font_variations.slint` draws one invented name in Latin,
Cyrillic and Greek,
plain and with grade 150,
at 16 px.
`example/font_scroll.slint` draws a short wrapping list with the same font axes.
`example/platform_os.slint` reads `Platform.os`.
`example/window_icon.slint` writes a window icon and keeps its label.
`writing_fonts_and_platform.rs` checks the written properties and the icon and OS answers.
`GeneratedFontsAndPlatformTest` draws the four examples under Robolectric:
the plain and grade 150 widths equal each other and Slint's,
at 100 percent and at 200 percent where Compose's non-linear table draws 16 sp at 28 px;
Slint's widths were measured with the fork's `slint-viewer 1.20.0`
in `compose-support/fixtures/slint_font_variations_measurements.json`;
a scroll and a scroll offset make no new font family,
the host's OS answer changes the drawn description,
and the icon window draws its label.

## Host accent and an animated Flickable offset

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01;
no reviewer from another vendor has read this section.

`SlintInternal.accent-color` becomes `SlintHostAnswers.accentColor` read from one support file,
`support/SlintHostAnswers.kt`.
`HostAnswers.accentColor` is the app's answer and defaults to `Color.Transparent`.
Slint's testing backend and runtime keep the accent in a `Property<Color>` initialized to `Color::default()`
(`internal/core/context.rs` and `graphics/color.rs` on the fork),
so transparent means no accent and a read re-evaluates when `set_accent_color` runs.
The root `SlintComponent` mirrors the answer into Compose state once,
so a changed system accent redraws the bindings and changed handlers that read it without subscribing every nested
component.

**What the Android app has to hand over** (D108,
A3;
read from `PlayerTheme.kt`,
not edited here):
on API 31 and later it gives the opaque colour of `android.R.color.system_accent1_500`,
re-read when a configuration change arrives,
as `systemAccentRoot` does there today.
Below API 31,
or where no accent palette exists,
it gives `Color.Transparent`,
never the Fold baseline hex:
the shared screen and the Rust role derivation treat transparent as "use the baseline" (D108).
The answer must be backed by Compose state (for example a `mutableStateOf` updated with the configuration),
so a changed accent reaches `SlintHostAnswersHost` while the screen is composed.

`ui/folders.slint` writes `animate content-y` on its rail `Flickable` with no `content-y:` binding.
At the early document the compiler stores that block on an `Invalid` placeholder binding
(`BindingExpression` with an animation in `object_tree/members.rs`'s `add_property_animations`),
and later keeps the animation on the property while skipping the missing expression.
The generator treats that `Invalid` with an animation as "animate this property's default or live value":
a plain property still gets `bindAnimated` over its default,
and a Flickable's live offset gets `rail.contentY.animate { SlintAnimationSpec(...) }`.
`FlickableLiveProperty` then animates each assignment to the offset through `SlintAnimationState` and
`SlintMotionRuntime`,
honoring duration,
delay,
easing,
iteration count,
direction and reduced motion,
while a live drag or wheel move still clears the written binding.
A written binding with an `animate` block on a Flickable live offset,
a state transition on one,
and an animation on a `ListView` live offset are refused by name and line,
because Slint allows them and this piece does not write those forms.

`example/accent_color.slint` is cut from the player's `theme.slint` with invented words;
`example/flickable_animated_content_y.slint` is cut from the rail in `folders.slint` with invented words.
`compose-support/fixtures/slint_accent_and_rail_measurements.json` holds
the probe bounds and colour snapshots drawn by `slint-viewer 1.19.1` in the repository's nested headless session
on 2027-01-01 (the session's host accent answered `#6060c0ff`;
an override of `#336699ff` won),
and the rail's static bounds and final `-24` offset from the same viewer.
The rail offset samples at 0,
256,
512,
768 and 1024 ms are Slint's measured ease-out progress from
`slint_motion_frame_measurements.json` (`motion_easing.slint`:
1.000,
0.614,
0.303,
0.082,
0.000) scaled to the `-24` target.
`tests/writing_accent_and_the_last_place.rs` checks the written accent answer,
the `.animate` offset and the named refusals.
`compile-test`'s `GeneratedAccentAndRailTest` draws the examples under Robolectric:
the transparent fallback and the host accent's drawn swatch pixels follow a changed answer and an override,
the probe still speaks and mirrors at 200 percent text and right to left,
the rail's offset follows Slint's times,
the drawn rows move and the click jumps at once under reduced motion.
`GeneratedAccentAndRailPerformanceTest` reports one accent change at zero screen compositions,
zero unrelated reader compositions and zero window measures,
and one rail animation at zero screen compositions and zero window measures.

## Popups and tooltips

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

A `PopupWindow` becomes a `PopupWindowState` field with its `x`,
`y`,
`width`,
`height` and `close-policy` bindings installed when it opens.
Its children live in a content state remembered only while `is-open` is true,
so their state and `init` callbacks are not made while the popup is closed.
It draws through `SlintPopupWindow` with the host's window size,
insets and fold from `LocalSlintContext`.
`show()` and `close()` calls from handlers and functions call the state's own methods,
and `is-open` reads its open state.
Each generated root also holds a Compose focus group,
so closing a popup returns focus to the child that had it before it opened.
When a screen has a focus host,
opening the popup moves Compose focus to the host's hidden sink
so Compose does not put focus back on the first stop.
A popup inside an `if` or a `for` lives in that scope and gets one state per branch or row.
The example `popup_menu.slint` shows the place,
size,
close policy and both calls;
`popup_in_if.slint` and `popup_in_for.slint` show the two scopes.

A `Tooltip` wraps its owner in `SlintTooltip` with its authored `Tip` child in a
content state remembered only while the tip is visible.
The wrapper reads the hovering pointer answer and the window size from
`LocalSlintContext`,
and a conditional `Tooltip` passes its condition as `enabled`.
The example `tooltip.slint` shows both a button tip and a conditional tip.

`PopupWindow`'s deprecated `close-on-click`,
a bound `is-open`,
a `Tooltip` with the simple `text` property,
a repeated `Tooltip`,
a second `Tooltip` on one owner
and a component inheriting `PopupWindow` are refused by name and line.
The tests `tests/writing_popups_and_tooltips.rs` check the written shapes and
those refusals,
and the compile test draws the examples under Robolectric,
reads the placement against host insets,
checks the hovering and non-hovering tooltip answers,
and checks both at 200 percent text and from right to left.

A popup's own `x`,
`y`,
`width` and `height` bindings keep their `animate` blocks through the same animated property binding as other elements,
and the popup state carries `stateInfo` for that animation.

The combinations with the pieces that landed beside this one each have a small example cut from the player's files with invented words:
`popup_contents_slot.slint` puts a component that takes contents in a popup and gives the popup's child and its layout cells a percent width,
a minimum width and a stretch;
`popup_in_supplied_contents.slint` writes a popup inside the contents one component supplies to another;
`popup_text_input.slint` puts a text field in a popup whose edited handler writes a window property;
`tooltip_layout_cell.slint` wraps tooltips around layout cells that carry a percent size,
a minimum size and a stretch;
and `popup_animated_place.slint` animates a popup's place between two authored edges.
`tests/writing_popup_combinations.rs` checks each generated shape and that none of those places is refused,
and `GeneratedPopupCombinationsTest` draws them under Robolectric with real clicks,
typing,
hover,
200 percent text and right to left.
One combination is left out:
a popup written inside a `Tooltip`'s `Tip` child,
because the player has no such place and a tip is itself a lazy popup scope,
so the example would not correspond to any player screen.

## Layout sizes with repeated and conditional rows

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

A layout's pure size functions now count every repeated row and every present `if` cell,
including a layout that is a component root.
Each component or scope state holds one row state per `for` place and one state for a true `if`,
so the pure size functions and the composable cells read the same states.
The holder updates only changed row places on a model change,
reuses one mutable `SlintBoxCell` per row place,
and keeps the remembered declaration-order path of each row,
so adding one row does not rebuild the other rows.
Every state passes the composition's text metrics into its children and row states,
so wrapped text at 200 percent text measures before its row composes.
A layout's `min-width`,
`max-width`,
`min-height`,
`max-height`,
`horizontal-stretch` and `vertical-stretch` reads without its own written binding
use the layout info function,
as Slint's lowered references do;
a `preferred-width` or `preferred-height` read uses the intrinsic layout info,
which leaves out the element's own written width or height and its stretch.
A written zero width or height now draws at zero,
while an unset or percent axis still fills its parent.
The same holds for `SlintPlaced`,
which places every element of a component with an animation:
a finite width or height fixes that axis,
zero included,
and only a length that is not a number fills the parent.

A binding that reads an element's `x` or `y` gets the place its layout gave it,
relative to the immediate layout and including that layout's padding,
in a nested layout relative to the nested layout itself,
and for a hidden cell,
while a hidden layout lays out no children so theirs stay zero.
A layout cell hands its solved place to an element state only when some binding,
callback or state reads that element's `x` or `y`,
and the state writes each axis only when the place changed;
a cell nobody reads passes no callback and writes nothing.
A place binding that reads a layout child's `x` or `y` is placed through `SlintPlaced`,
so the place write stays in Compose's layout phase and does not compose the page again.
Slint 1.19.1 has no layout direction and draws every layout left to right;
on a right-to-left device Compose mirrors the place it gives cells and the read follows the mirrored place.
`example/layout_place_reads.slint` covers padding,
a centered and a start-aligned box layout,
a nested row,
a hidden cell,
a hidden layout,
a flexbox row,
and a sibling marker placed from a row child's `x` and a column child's `y`,
with `compose-support/fixtures/slint_layout_place_reads_measurements.json` holding the values
`slint-viewer` 1.19.1 read in the repository's nested headless session,
and `GeneratedLayoutPlaceReadsTest` checks every read and the drawn marker at left-to-right and mirrored right-to-left.

An `Image` or `ImageItem` inside a layout's `for` or `if` child is counted from the size in its source file's
PNG,
GIF,
JPEG,
WebP or SVG header,
as Slint's `ImageItem::layout_info` does:
its preferred width is the source width,
its preferred height scales the source height by the width its layout assigns,
and its least size is zero with stretch zero.
An SVG without width and height takes them from its `viewBox`.
A picture whose source file has no readable size is still refused by its file and line,
because its size is only known by drawing it,
and a guessed size would be too small.
That refusal also names the component whose layout row reaches the picture,
says that everything around it can be written,
and names `--app-drawn <that component>` as the way to leave that component's body to the app;
the row walk ends at an app-drawn component's wrapper instead of visiting its unwritten body.
A `ListView` inside such a child is not refused:
it does not grow with its rows,
and like Slint's ScrollView style its pure layout info asks for least 50 px on both axes,
preferred zero and stretch one.

`example/layout_rows_size.slint` covers no row,
one row,
many rows,
a model that grows while the screen is open,
wrapped rows at 200 percent text,
and both true and false conditions,
with `@testable` height properties and drawn probe rectangles.
`compose-support/fixtures/slint_layout_rows_size_measurements.json` holds the heights Slint 1.19.1 computed
and the probe and row bounds `slint-viewer` drew in the repository's nested headless session.
`GeneratedLayoutRowsSizeTest` draws the generated screen under Robolectric and checks every computed height,
probe bound and row place against that capture as the model grows and as both conditions toggle.
`example/picture_in_conditional.slint` has a picture in an `if` child of a vertical layout and another in an `if`
child of a horizontal layout with written preferred width and least height,
with `compose-support/fixtures/slint_picture_in_conditional_measurements.json` holding the picture,
neighbour place and size numbers Slint 1.19.1 drew in the nested headless session,
and `GeneratedPictureInConditionalTest` draws them in Compose,
toggles the condition and checks what a screen reader gets.
`example/list_in_conditional.slint` and
`compose-support/fixtures/slint_list_in_conditional_measurements.json` do the same for a `ListView` in an `if` child
of each layout,
with `GeneratedListInConditionalTest` checking its 50 px least size and the neighbours it moves.
`tests/writing_layout_rows_size.rs` checks the generated holder and cell shapes,
a root layout's cells,
the refusal of a picture whose source file has no readable size,
and a picture row with a readable source written with its natural size.
`example/layout_rows_performance.slint` and `GeneratedLayoutRowsPerformanceTest` add one row at ten and at 1,000 rows
and count row states made,
screen compositions,
window measures and allocated bytes.
On the rented 4-vCPU Beam machine on 2027-01-01,
the two cases reported:

```text
PERF generated-rows existing=1000 rowStatesMade=1 screenCompositions=0 windowMeasures=0 allocationsBytes=708656 heightBefore=21998.0 heightAfter=22020.0
PERF generated-rows existing=10 rowStatesMade=1 screenCompositions=0 windowMeasures=0 allocationsBytes=94112 heightBefore=218.0 heightAfter=240.0
```

The player files use `preferred-height` of layouts holding `for` or `if` in
`folders.slint` (the rail),
`menu.slint`,
`overlays.slint`,
`first_run.slint`,
`file_details.slint`,
`template_editor.slint`,
`settings.slint`,
`search.slint` and `tracks.slint`;
none of them places an `Image` or `ListView` inside such a row of its own;
the Licenses page that `AppWindow` places as a conditional child of `settings-panes` reaches `AboutSlint`'s picture
and its notice `ListView`,
which are now measured without a refusal.
The player uses none of `min-width`,
`max-width`,
`min-height`,
`max-height`,
`horizontal-stretch` or `vertical-stretch` as a read expression on a layout,
and no `GridLayout`,
`states` or `transitions`,
so those stay refused as before.
