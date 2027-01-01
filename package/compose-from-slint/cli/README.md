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
- what a screen reader hears through `accessible-role`,
  `accessible-label`,
  `accessible-description`,
  `accessible-value`,
  `accessible-checked` and the `accessible-action-*` callbacks

Everything else is refused with its file and line,
never skipped:

- `GridLayout`,
  `ListView`,
  `Flickable`,
  `Timer`,
  `TextInput` and `PopupWindow`
- states,
  transitions and animations,
  two-way bindings and change callbacks
- popups,
  menus,
  focus scopes,
  custom fonts,
  paths,
  embedded pictures and any element or function outside the list above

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
and runs Robolectric tests that draw `OpenPill`,
the `if` and `for` examples and the real layouts,
read what a listener sees and click the generated controls.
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
