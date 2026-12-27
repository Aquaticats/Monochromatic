# monochromatic-reading-a-shells-screen

Starts a shell on a pseudo-terminal for a test and reads the emulated screen a person would see.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A shell hook test types into a real interactive shell on a controlling terminal,
and only the screen rows show what a person sees there.
This crate starts that shell,
feeds every output byte to an `alacritty_terminal` screen,
answers what the shell asks its terminal,
and lets a test wait for rows,
wrap marks,
cursor position and a marker file.

## What it holds

- `ShellToStart`:
  the program,
  its arguments,
  its complete environment,
  its working folder and its screen size in columns and rows.
- `start_shell`:
  opens a fresh pseudo-terminal,
  starts the program in its own session with the terminal as its controlling terminal,
  and returns a `ScreenSession`.
- `ScreenSession`:
  sends text and a line ending in Enter,
  sends a signal to the shell,
  reads the screen,
  waits until the screen or a file holds something,
  collects bytes for a fixed span,
  and finishes the shell cleanly when the test ends.
  Dropping it kills and reaps a shell a failed test left running.
- `ScreenSnapshot`:
  every row's text,
  which rows continue in the next one,
  the cursor's row and column,
  and helpers joining the rows with or without their line breaks.
- `row_is_dimmed`:
  whether any cell of a row carries the terminal's dim attribute.

The listener answers device attributes and cursor position through `Event::PtyWrite`,
colors through `Event::ColorRequest`,
and the text area size through `Event::TextAreaSizeRequest`.

## What it does not hold

The disposable home,
Git repositories,
configuration files,
hooks and prompts belong to the tool whose tests use this crate.
Only the shell session and its screen stand here.

## How a crate uses it

Add it as a Unix development dependency:

```toml
# package/<name>/<crate>/Cargo.toml
[target.'cfg(unix)'.dev-dependencies]
monochromatic-reading-a-shells-screen = { path = "../../reading-a-shells-screen/core-rust", version = "=0.1.0-alpha.1" }
```

## Tests

The package's own tests start a real bash on a pseudo-terminal and check:
a wrapped row and its wrap mark,
a wide character,
a scroll,
and the terminal's answer to ESC[6n.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
