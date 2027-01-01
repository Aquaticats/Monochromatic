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
  `HorizontalLayout` and `VerticalLayout`,
  emitted as `SlintHorizontalLayout` and `SlintVerticalLayout` calls with `Cell` children;
  those two composables and their state classes are written by the layout support package
  (`package/compose-from-slint/compose-support`),
  and `compile-test` uses a small stand-in for them
- `ListView`:
  one keyed `for` row model becomes `SlintListViewElement` over `SlintListView`,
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
  visibility,
  opacity,
  fills,
  borders and corner radii,
  text content,
  font,
  colour,
  alignment,
  wrap and overflow,
  picture source and fit,
  touch `enabled` and `pressed`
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

- `FlexboxLayout`,
  `GridLayout`,
  `Flickable`,
  `Timer`,
  `TextInput` and `PopupWindow`
- a `ListView` with no `for` row model,
  one that sets `content-height`,
  `content-width`,
  `viewport-height` or `viewport-width`,
  and any other ListView property or function outside the list above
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

## Examples

`example/` holds one `.slint` file per element and property,
each with a sentence about what it shows
on its first line.
`example/open_pill.slint` is the shortened `OpenPill` from the player's `bars.slint`,
with `Theme`,
`StateLayer`,
`FolderOpenGlyph` and `FocusStop` as the smallest stand-ins under the written names.
`tests/writing_a_window.rs` checks the generated names and bindings and every refusal.

## Checks

```text
pants --no-pantsd export-codegen //package/compose-from-slint/cli:lint
pants --no-pantsd export-codegen //package/compose-from-slint/cli:test
```

`compile-test` is a small Gradle Android module of its own.
Its `generateKotlin` task runs the generator on `OpenPill` and the four other examples,
compiles the output with the Kotlin compiler and Compose,
and runs one Robolectric test that draws `OpenPill`,
reads its one TalkBack button named "Open folder",
clicks it and changes `icon-only`.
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

## List views

A `ListView` is written as one `SlintListViewElement` call with a keyed row for every item of its model.
The row count is the model size as a number and each row reads its item at the row index,
so a list of a million rows never becomes a million objects.
Each row becomes its own remembered scope keyed by the model item,
with the item and its index as ordinary properties and a `SideEffect` that keeps a moved row's index current.
This is the keyed form the song-list audit names as fast as the handwritten list.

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
The runtime list and its scroll bar come from `compose-support`.
`compile-test` provides a small stand-in for them and draws `example/list_view.slint` and
`example/million_rows.slint`.
