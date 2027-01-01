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
  `Image`,
  `TouchArea`,
  `Empty`,
  `TextInput`,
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
  borders and corner radii,
  text content,
  font,
  colour,
  alignment,
  wrap and overflow,
  letter spacing,
  picture source and fit,
  touch `enabled` and `pressed`
- linear subpixel text advances (`TextMotion.Animated`) with zero inherited tracking and the default optical size,
  so a generated text's width matches Slint's to the pixel
- bindings,
  constants,
  conditions,
  `min` and `max`,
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

Everything else is refused with its file and line,
never skipped:

- `GridLayout`,
  `ListView`,
  `Flickable`,
  `Timer` and `PopupWindow`
- states,
  transitions and animations,
  two-way bindings
- popups,
  menus,
  focus scopes,
  custom fonts,
  paths,
  embedded pictures and any element or function outside the list above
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

## Text input

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01;
no reviewer from another vendor has read it.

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
`font-size`,
`font-weight`,
`font-italic`,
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
Focus on any other element,
focus scopes and the window's Tab order stay refused with `keyboard focus`;
when the keyboard focus piece lands,
it meets this wrapper at `TextInputState.hasFocus` and its `focus()` and `clearFocus()` methods,
which are the places to route focus requests and focus changes through.

What the text field support leaves out stays refused with its file and line:
`page-height`,
`text-cursor-width`,
`input-method-hints`,
`font-metrics`,
`font-family`,
`line-height-factor`,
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
