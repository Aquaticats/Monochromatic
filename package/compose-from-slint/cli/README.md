# compose-from-slint

Writes Jetpack Compose Kotlin from a `.slint` window and stops,
with the file and line in the `.slint`
file,
at everything it cannot write.
It knows no app:
it reads any `.slint` file with Slint's own compiler (`i-slint-compiler`,
exact-pinned
in the repository's Rust dependency catalog to the release the desktop player is built with).

## What it writes

One Kotlin file for the selected window plus a `support/` folder of Kotlin support files copied into
the output once for all windows of an app.
Each component becomes a composable named from the `.slint` file and one state class holding its
properties (`Prop`),
callbacks (`Cb`),
item instances and the bindings the compiler lowered.
Each item is placed by a `SlintCell` reading its compiler-solved geometry inside Compose's layout phase,
so a changed property makes only what reads it redraw.
What a screen reader hears (role,
name,
description,
value,
checked state and the declared actions)
is written from the compiler's accessibility properties.
Every generated file carries the GPL notice and the output exception of D213.

The supported subset of this first piece:

- elements:
  `Window`,
  `Rectangle`,
  `Text`,
  `Image`,
  `TouchArea`,
  `Empty` and user components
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
  user functions and callbacks
- what a screen reader hears through `accessible-role`,
  `accessible-label`,
  `accessible-description`,
  `accessible-value`,
  `accessible-checked` and the `accessible-action-*` callbacks

Everything else is refused with its file and line,
never skipped:

- layouts (`VerticalLayout`,
  `HorizontalLayout`,
  `GridLayout`,
  `FlexboxLayout`) and `ListView`,
  whose
  reading stage is settled in `doc/planning/at-which-stage-of-slints-compiler-the-generator-reads-a-slint-file.md`
- states,
  transitions and animations,
  two-way bindings and change callbacks
- `for` repeaters,
  popups,
  menus,
  timers,
  text input editing,
  focus,
  custom fonts,
  paths,
  embedded
  pictures and any element or function outside the list above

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
`tests/writing_a_window.rs` checks the output text of each and every refusal.

## Checks

```text
pants --no-pantsd export-codegen //package/compose-from-slint/cli:lint
pants --no-pantsd export-codegen //package/compose-from-slint/cli:test
```

The Kotlin output was not compiled here:
no Kotlin/Compose toolchain is installed on this machine.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-31;
no reviewer from another vendor has read it.
