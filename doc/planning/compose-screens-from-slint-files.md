# Screens written once: Compose screens for Android from Slint files

Written by Claude on 2026-12-31.
The owner decided that the generator is built and what it has to respect
([D211](../../package/music-player/design/decisions.md));
the rest of this page is a proposal the owner has not confirmed.

## What it is for

The music player's screens exist twice:
in Slint for the desktop and in Compose for Android.
A program reads the desktop's `.slint` files with Slint's own compiler
and writes the Kotlin that draws the same screens with Compose.
A change to a screen is then made once.

It does not replace the logic under the screens (queue,
pages,
session,
templates,
theme colors).
That is shared through Rust crates,
one piece at a time.

## What the owner decided

The words are in D211.
In short:

- Android gets Compose,
  not Slint itself,
  because of its stable TalkBack support.
- The generator is a package that knows no app.
- The `.slint` files may change to suit it,
  and the desktop keeps its look.
- Where a file names no color,
  Material 3's default takes its place,
  never Slint's.
- The license is the GPL with an exception for what the generator writes and for the code its output calls.

## What stands already

The owner's trial of 2026-12-31,
about 3,500 lines,
is the start:
a generator in Rust,
support code in Kotlin,
and Material 3 versions of Slint's buttons,
fields and menus.
Checked on a copy the same day:

- It builds,
  and writes the song list as the trial's own folder holds it,
  apart from one more empty element in each tip.
- Today's whole desktop window stops at one thing:
  the 38 pictures its files embed.
- It has no tests,
  and it never ran on a phone.

## What it is built from

- `i-slint-compiler`,
  Slint's compiler used as a library.
  This part of it is meant for Slint's own use and changes with each release,
  so its version is exactly the one the desktop app is built with,
  and both rise together.
- `spin_on`,
  because the compiler's reading function is asynchronous.
- `smol_str` and `itertools`,
  because the compiler's own data uses their types.
- On Android,
  Compose UI,
  Foundation and Material 3 at the versions the app has.

Nothing else is needed.
The program's options are read with `clap`,
as the repository's other Rust programs do.

## The pieces

1.  **The generator**,
    a command line program at `package/compose-from-slint/cli`.
    In:
    a `.slint` file,
    the window in it,
    a Kotlin package,
    an output folder.
    Out:
    one Kotlin file for the window,
    and the support files.
    What it cannot write stops it,
    with the file and line in the `.slint` file.
    There is no mode that goes on without it.
2.  **The support code**,
    Kotlin that every output needs:
    properties,
    layout,
    drawing,
    touch,
    keyboard,
    scrolling and what TalkBack hears.
    It lives in the generator's package and is copied into the output,
    so the two always fit together and an app has no second version to keep.
3.  **The Material 3 parts**,
    `.slint` files that stand in for Slint's own buttons,
    fields,
    menus and default colors.
    On Android a default color is asked of Compose while the app runs,
    so an app with its own theme gets its own colors.
    For the desktop the generator lists each place that names no color,
    because there Slint fills in its own.
4.  **The connection to the player**:
    a Gradle task that runs the generator while the app is built,
    as the one for UniFFI does today,
    so no generated file is committed.
    Each screen has a small `.slint` file of its own that names what the screen gets and answers.

## What has to change in the trial's code

- Its long lines are split into modules with the comments this repository asks for.
- `support/Layout.kt` was translated from Slint's source.
  It is written afresh,
  from how Slint's layouts behave and not from their code,
  by somebody who has not read either.
- Pictures that a file embeds.
- A long press reaches TalkBack as an action with a name.
- An element of a kind it does not know stops the run;
  today some gaps are only listed.

## How each step is checked

- For every kind of element and every property there is a small `.slint` file.
  Slint draws it,
  Compose draws the output,
  and the pictures are compared.
  The limit for a difference comes from measuring the same text drawn by both.
- What a screen reader gets is compared too:
  the same names,
  in the same order,
  each once.
- Each preview screen of the player is drawn by both,
  at 100%,
  130% and 200% text size,
  light and dark.
- A test holds how long the generator takes,
  and how much work a frame of a long list costs beside the handwritten list.
- Each screen is heard with TalkBack on an emulator before it replaces the handwritten one.

## The order

1.  The generator and its support code become packages with tests,
    drawing what the trial draws.
2.  The song list on the owner's phone,
    beside the handwritten one.
    If scrolling feels worse there and tuning does not mend it,
    the work stops here.
3.  The song list replaces the handwritten one in the player.
4.  Search,
    the folder names,
    Settings and its pages,
    File details,
    licenses,
    permissions.
5.  The controls,
    the menu and the messages.
6.  The whole window,
    with the fold.

Each screen lands by itself:
the generated one comes in,
the handwritten one and the tests of its inner parts go,
and the tests of what a listener does stay and must pass unchanged.

Before the generator takes a screen over,
its known faults in the `.slint` files are mended,
because Android would get them too:
text that follows the system's size (D205),
names on two lines (D207),
texts a screen reader meets twice,
and the places with Slint's own colors.

## What is open

- How much of the Android screen tests can stay.
  59 files,
  by the review's count,
  draw handwritten screens;
  nobody has sorted them.
- How many differences between the two apps the shared files have to carry,
  such as "Open" on Android and "Open folder" on the desktop.
  Each becomes a condition in a shared file,
  and many of them would undo the point.
- The words of the license exception.
