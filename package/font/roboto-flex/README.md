# font-roboto-flex

Roboto Flex,
the variable font the programs of this repository draw their text with.
It is one file,
unchanged,
with its license.

## Files

- `android-res/font/roboto_flex.ttf`:
  Roboto Flex 3.200 with its axes,
  including `opsz`,
  `wght`,
  `GRAD`,
  `wdth` and `slnt`.
  The name uses an underscore,
  the spelling Android resources use for the Kotlin name
  `R.font.roboto_flex`.
- `roboto-flex-license.txt`:
  the SIL Open Font License 1.1 text that travels with the font.

The font stays whole in Git:
the exception `/package/font/roboto-flex/android-res/font/*` in `.gitattributes` keeps it out of Git LFS
([which files Git LFS keeps](../../../doc/decision/which-files-git-lfs-keeps.md)).
A checkout that downloads no Git LFS must still compile the font in,
so a pointer in place of this file would ship a program without its font.
Do not subset it,
rename its family or change its bytes:
the music player's bold title sets `GRAD` on this 3.200 file
(D218 in [`package/music-player/design/decisions.md`](../../music-player/design/decisions.md)).

## A Rust program

Include the file where the program is built;
the program needs no dependency or build step:

```rust
// package/system-monitor/app/src/own_fonts.rs
pub const FOR_TEXT: &[u8] = include_bytes!("../../../font/roboto-flex/android-res/font/roboto_flex.ttf");
```

The relative path starts at the source file's folder.
A Slint window registers the family with one import line and then asks for `"Roboto Flex"`:

```slint
// package/music-player/desktop-app/ui/app_window.slint
import "../../../font/roboto-flex/android-res/font/roboto_flex.ttf";
```

## An Android app

Register the resource folder in the app's `build.gradle.kts` with one line inside its `sourceSets` block:

```kotlin
// package/music-player/android-app/app/build.gradle.kts
getByName("main").res.srcDir("../../../font/roboto-flex/android-res")
```

The font is then the resource `R.font.roboto_flex`.
Compose takes it as `Font(R.font.roboto_flex)` inside a `FontFamily`,
and sets a variable axis with `FontVariation.Settings`.
Add `../../font/roboto-flex/**` to `workspace_invalidation_sources` in
`package/music-player/android-app/BUILD` so Pants rebuilds when the font changes.

## Status

Unapproved and non-final;
written by Claude on 2026-12-31.
What is done:
the font and its license moved here from `package/system-monitor/app/font/`,
the system monitor includes the font from here,
and its license notice and README name this path.
What is checked:
the system monitor's tests pass and its window looks the same before and after the move.
What is open:
the two music players take the font in their own work;
they are not changed here.
