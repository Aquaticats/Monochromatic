# compose-from-slint

Writes Jetpack Compose Kotlin from a `.slint` file and stops,
with the file and line in the `.slint` file,
at everything it cannot write.
It knows no app:
it reads any `.slint` file with Slint's own compiler (`i-slint-compiler`,
exact-pinned
in the repository's Rust dependency catalog to the release the desktop player is built with),
through `load_root_file_with_raw_type_loader`.
That early document still holds written component,
property,
callback and element names,
component boundaries and resolved expressions;
the generator reads structure and expressions from it and does not use the compiler's lowered last form.

## What it writes

One Kotlin file for the selected component plus a `support/` folder of Kotlin support files copied into
the output once for all screens of an app.
Each selected component becomes one state class and one composable under its written name,
and each written element becomes one state field under its written id or a name from its type.
Every written property is one `Prop`
(`support/Props.kt`) that holds a value or a binding:
an expression reads it as `.value`,
a written binding installs `.bind { ... }` once in the state's `init`,
and an assignment calls `.set(...)`,
which clears the binding as Slint does.
No property is written while Compose composes.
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
  `Empty`,
  `Path` with `commands` text or `MoveTo`,
  `LineTo`,
  `ArcTo`,
  `CubicTo` and `Close` children,
  `Flickable`,
  std-widget `ScrollView`,
  user components,
  `if` elements and `for` elements
- conditions and repeaters:
  an `if` element gets its own remembered scope state,
  made when its condition turns true and gone when it turns false,
  and a false condition contributes no layout cell or spacing;
  a `for` element walks a number,
  an array or a model,
  keys each row by its model item,
  holds its item and index as ordinary state properties,
  and draws each row as its own composable so a moved row keeps its state and a changed row alone is drawn again
- layouts:
  `HorizontalLayout`,
  `VerticalLayout` and `FlexboxLayout`,
  emitted as `SlintHorizontalLayout`,
  `SlintVerticalLayout` and `SlintFlexboxLayout` calls with `Cell` children;
  the layout composables,
  solvers and pure layout-info functions are copied into the output from
  `package/compose-from-slint/compose-support`,
  and both `compile-test` and the conformance bench compile and draw them directly
- properties:
  place,
  size,
  visibility,
  opacity,
  fills,
  borders,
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
  picture source and fit,
  touch `enabled` and `pressed`,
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
  `visible-height` and `scrolled`
- linear subpixel text advances (`TextMotion.Animated`) with zero inherited tracking and the default optical size,
  so a generated text's width matches Slint's to the pixel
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

A `Text` limited by `max-lines` wraps as Slint wraps and trims its last kept line by whole letters until
an ellipsis fits,
so the cut lands at Slint's letter.

Everything else is refused with its file and line,
never skipped:

- `GridLayout`,
  `ListView`,
  `Timer`,
  `TextInput` and `PopupWindow`
- states,
  transitions and animations,
  two-way bindings
- popups,
  menus,
  focus scopes,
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

- `--component` names the window to write;
  `*` writes every exported component (the file is named
  after the first when more than one is exported).
- `--style-folder` supplies Material 3 `.slint` parts;
  without it Slint's `fluent` style is read.
- `--app-drawn Name` names a component the app draws itself (recorded;
  not yet generated).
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
`tests/writing_a_window.rs` checks the generated names and bindings and every refusal.
`tests/writing_functions_and_handlers.rs` checks the body examples and the element reference listing.

## Adding a new piece

Keep the support shapes every branch shares:
`Prop` and `Cb` in `support/Props.kt`,
`ItemState` in `support/Items.kt` with `infoH(ownHeight)` and `infoV(assignedWidth)` as its pure layout info,
and `Cell` in the copied `SlintBoxLayout.kt` as the one layout cell.
A new element kind adds its state class under `support/`,
its view in `support/Drawing.kt` (and its state wrappers in `support/LayoutStates.kt` when it is a layout),
its name to `ALLOWED_ELEMENTS` and property table in `src/checking_what_can_be_written.rs`,
its `item_state_class` mapping in `src/writing_kotlin/element.rs`,
and its call in `render_view_call` in `src/writing_kotlin/tree.rs`.
A new layout also adds its layout cell list in `src/writing_kotlin/component.rs`
and copies its support sources through `src/support_files.rs` from `package/compose-from-slint/compose-support`.
Add one Rust test for the written text and one drawn check in `compile-test`.

## Checks

```text
pants --no-pantsd export-codegen //package/compose-from-slint/cli:lint
pants --no-pantsd export-codegen //package/compose-from-slint/cli:test
```

`compile-test` is a small Gradle Android module of its own.
Its `generateKotlin` task runs the generator on `OpenPill` and every example in `example/`,
compiles the output with the Kotlin compiler and Compose,
and runs Robolectric tests that draw the examples,
read the TalkBack tree,
read "Open folder" as one TalkBack button,
click it and change `icon-only`,
check functions,
handlers,
init callbacks and global callbacks,
and draw the `if` and `for` examples and the real layouts.
Run it after building the generator:

```sh
cd package/compose-from-slint/cli && cargo build --locked
cd ../compile-test
../../music-player/android-app/gradlew --project-dir . :app:testDebugUnitTest --no-daemon --console=plain
```

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-31;
no reviewer from another vendor has read it.

## What a screen reader hears

`support/Accessibility.kt` maps each authored accessibility property onto Compose
semantics,
and `support/Drawing.kt` attaches it to every drawn builtin and component root.
A layout element with authored accessibility is wrapped in `SlintSemantics` so its role,
label and count sit above its children.
`accessible-role` maps onto Compose's `Role` where a matching value exists;
`list` and `list-item` map to `CollectionInfo` and `CollectionItemInfo`,
`radio-group` to a selectable group,
and `slider` and `spinbox` ranges to `ProgressBarRangeInfo`.
`accessible-action-set-value` becomes the progress action,
`-increment` and `-decrement` become custom actions,
and `-expand` becomes the expand or collapse action.
An element with `accessible-role: none` clears its semantics and its children,
and a text with an authored label replaces its drawn characters so a listener hears it once.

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

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01;
the accessibility mapping stands open until the owner checks it on a phone with TalkBack.

## Functions, handlers and callbacks

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

Function declarations become methods on the state class or global object.
Handlers become lambdas,
labeled when they return early.
A callback with a result returns its type's default when no handler is set.
`init` callbacks run after bindings,
children before their parent.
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
`global_callback.slint` and `element_reference.slint` show each shape.
`element_reference.slint` still lists the timer and its restart function as refused
by the timers piece,
while the element reference itself is no longer refused.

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

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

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
