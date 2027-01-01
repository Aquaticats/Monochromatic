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
  `ListView`,
  `Flickable`,
  `TextInput` and `PopupWindow`
- two-way bindings and change callbacks,
  spring easings,
  angle interpolation and states that change another element's property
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


## Animations, states and timers

`animate` blocks become `bindAnimated` on the written property with a `SlintAnimationSpec` built from the
evaluated `duration`,
`delay`,
`easing`,
`iteration-count` and `direction`,
and every animation is disabled
while `SlintMotionRuntime.reducedMotion` is true.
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

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-31;
no reviewer from another vendor has read it.
