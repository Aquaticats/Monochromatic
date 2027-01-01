# Screens written once: Compose screens for Android from Slint files

Written by Claude on 2026-12-31.
The owner decided that the generator is built and what it has to respect
([D211](../../package/music-player/design/decisions.md));
on the same day the owner chose this plan with the whole window in it:
"Generate the whole window too.
The end goal is complete unification."
(D213).

## What it is for

The music player's screens exist twice:
in Slint for the desktop and in Compose for Android.
The `.slint` files become the one place where a screen is written,
with everything that either app can do.
A program reads them with Slint's own compiler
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
- The end is complete unification,
  and it is a superset:
  "This doesn't mean go with desktop or android assumptions or build a subset;
  we build a superset and gracefully degrade."
- The generator is a package that knows no app.
- The `.slint` files may change to suit it,
  and the desktop keeps its look.
- Where a file names no color,
  Material 3's default takes its place,
  never Slint's.
- The license is the GPL with an exception for what the generator writes and for the code its output calls.
  D213 has its words.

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
- Today's whole desktop window stops at 38 embedded pictures.
  All of them are Slint's own:
  the arrows of its scroll bars and its logo.
  The player's icons are drawn as shapes and come through.
  With Slint's defaults gone,
  as decided,
  nothing is left that needs embedded pictures.
- It has no tests,
  and it never ran on a phone.
- Its support code knows the actions that raise and lower a value and the row that has the focus inside a list,
  but hands neither to TalkBack.
- Its list keeps every row alive when a file uses Slint's `ListView`,
  as the Licenses page does for its long text.
  The song list and the folder names are not touched by this,
  because their files build only the rows in view.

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
    an output folder,
    the folder with the Material 3 parts,
    and the names of components the app draws itself.
    All of these are options;
    no environment variable steers it.
    Out:
    one Kotlin file for the window,
    and the support files,
    once for all windows of an app.
    What it cannot write stops it,
    with the file and line in the `.slint` file.
    There is no mode that writes output past a refusal;
    `--list-what-is-missing` writes nothing and prints every refusal once,
    for counting what a screen still needs,
    as
    [what each player screen still needs](what-each-player-screen-still-needs-from-the-compose-generator.md)
    records.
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
    From the start it has room for what only a phone needs:
    the insets of the system bars and of the keyboard on screen,
    which key that keyboard shows,
    text that is still being composed,
    the strip beside a fold,
    and a mirrored layout for right-to-left languages.
    The place in a list,
    the focus and typed text survive a turned or unfolded phone and a new text size.
    A `ListView` builds only the rows in view.
3.  **The Material 3 parts**,
    `.slint` files that stand in for Slint's own buttons,
    fields,
    menus and default colors.
    On Android a default color is asked of Compose while the app runs,
    so an app with its own theme gets its own colors.
    For the desktop a check of the `.slint` sources lists each place that names no color,
    because there Slint fills in its own,
    and after its compiler ran nothing tells the two apart.
4.  The connection to the player:
    a Gradle task that runs the generator while the app is built,
    as the one for UniFFI does today,
    so no generated file is committed.
    The task names every file the output comes from,
    so an edit in a shared file always reaches the phone.
    Each screen has a small `.slint` file of its own that names what the screen gets and answers.
    What the desktop's Rust code tells a screen,
    Android's code has to tell it too:
    where each row starts,
    how many lines a name takes,
    the colors made from the accent,
    the size of each text.
    A screen that is not told something stops with its name;
    it never shows the sample values of the file.
    The colors come from the crate both apps share.
    The text sizes come from Android,
    in one place only.
    The font stays the phone's own,
    as today.
    An adapter carries the app's keyboard map over to the generated screen and back.

## A superset, and how it degrades

A shared screen asks what the device offers and never which system it runs on.
One shared file holds those answers,
and each app fills them in:

- the fold and where it crosses the window
- a finger,
  a pointer that hovers,
  a keyboard,
  a keyboard on screen and the room it takes
- the edges that bars of the system cover
- how far a back gesture has gone
- the size of each text,
  less motion,
  the direction of reading
- a screen reader's own list of actions

Less motion is asked in two places,
and an app has to answer them apart.
Slint switches off every animation when its own preference says reduced,
short fades included,
and a generated screen does the same when `HostAnswers.reducedMotion` is true
(measured with Slint 1.19.1 on 2026-12-31).
D172 wants only the big movements gone.
So the desktop leaves Slint at no preference and sets the window's own `reduced-motion`,
by which the `.slint` files shorten the big movements (`src/system_motion.rs`).
The Android app fills that same property,
from the settings the handwritten screens read today,
and answers `HostAnswers.reducedMotion` with true only where D172 takes the small animations away as well:
when the system's animator animations are switched off.

An answer that says "not here" takes that part away and leaves the rest of the screen whole.
So the desktop's files gain what only Android has today:
text that keeps clear of a fold,
insets,
the back gesture's movement,
the mirrored layout.
Android gains what only the desktop has:
marks of the keyboard's shortcuts when a keyboard is attached,
tips under a mouse or a pen,
a scroll bar to drag.
A capability the desktop's system does not report yet,
such as the fold,
is tested there by a made-up answer.

A difference between the two apps that no device explains is listed before its screen moves,
with both ways side by side,
and the owner decides those that a listener would notice.

## What has to change in the trial's code

- Its long lines are split into modules with the comments this repository asks for.
- Every support file says where it comes from.
  Slint's crates are offered under the GPL version 3,
  Slint's royalty-free license or a paid one,
  and under no other,
  so a translated piece cannot simply be kept with a notice.
- `support/Layout.kt` was translated from Slint's source.
  It is written afresh,
  from how Slint's layouts behave and not from their code,
  by somebody who has not read either.
- A long press reaches TalkBack as an action with a name;
  the `.slint` file gives the name.
- Raising and lowering a value,
  headings and the focused row of a list reach TalkBack.
- `FlexboxLayout`,
  which the trial does not know:
  no screen used it then.
- An element can carry a name for tests,
  because Android's tests find what they press by one.
- An element of a kind it does not know stops the run;
  today some gaps are only listed.

## How each step is checked

- For every kind of element and every property there is a small `.slint` file.
  Slint draws it,
  Compose draws the output,
  and the pictures are compared.
  Both use the same font,
  and places and sizes are compared as numbers beside the pictures,
  so a wrong size cannot hide behind the small differences between two ways to draw letters.
  Pressed,
  focused,
  hovered and held are drawn too.
- What a screen reader gets is compared too:
  names,
  order,
  roles,
  states,
  actions and headings,
  each text once.
- Each preview screen of the player is drawn by both,
  at 100%,
  130% and 200% text size,
  light and dark.
- A test holds how long the generator takes,
  how many rows a list keeps alive,
  and how much work a frame of a long list costs beside the handwritten list.
  How long Kotlin's compiler needs for the output is measured with the first screen.
- Each screen is heard with TalkBack on an emulator before it replaces the handwritten one.

## The order

1.  The song list on the owner's phone,
    beside the handwritten one,
    built from the trial's code as it is.
    The frames of the same fling are measured in both as well.
    If scrolling feels worse and tuning does not mend it,
the work stops here,
before anything is built on it.
Passed on 2026-12-31:
the owner tried both lists on a Pixel 6 and answered "Both are fine."
On the emulator a frame of the generated list took up to twice as long,
so its cost stays something to bring down.
2.  The generator and its support code become packages with tests,
    drawing what the trial draws.
3.  The song list replaces the handwritten one in the player,
    with the fold,
    the keyboard and the kept place.
    Its menu and the messages stay handwritten;
    the list only calls them.
4.  Search,
    the folder names,
    Settings and its pages,
    File details,
    licenses,
    permissions.
5.  The template editor,
    which is the hardest page with a text field.
6.  The controls,
    the menu and the messages.

7.  The whole window:
    the panes,
    the way between them and the fold come from the shared files too.
    Until then Android's handwritten frame holds the generated screens.
    The shared window holds what each app's frame can do today,
the back gesture that follows the finger and the desktop's keyboard map among it.
It builds only the arrangement that shows;
the desktop keeps both alive today,
which costs twice.

When the last step is done,
no screen is written by hand on Android.
The end is complete unification,
so the logic under the screens goes the same way beside this,
through the shared crates.

Each screen lands by itself:
the generated one comes in,
and the handwritten one and the tests of its inner parts go.
The tests of what a listener does stay.
Where one has to change,
because a word or a name for tests differs,
the change says why.

Before a screen moves,
its `.slint` file lets layouts place things.
On 2026-12-31 the files held 759 typed positions,
212 typed heights and 61 layouts,
and the owner asked:
"Are we not using flexbox correctly?"
The owner's answer to the numbers:
"Yes so use flexbox preperly."
(D214).
A flexbox of Slint becomes the `FlexBox` of Compose,
and a row or a column becomes a layout of the generator's support code that shares out space as Slint does,
so both grow with their text;
a typed position stays one,
and that is what kept the trial's output from looking like ordinary Compose.
The long lists are no exception:
Slint's `ListView` measures its rows as it draws them,
as the `LazyColumn` of Compose does.

Before the generator takes a screen over,
its known faults in the `.slint` files are mended,
because Android would get them too:
text that follows the system's size (D205),
names on two lines (D207),
texts a screen reader meets twice,
and the places with Slint's own colors.

## What the generator reads

The early document of Slint's compiler,
which still holds every component,
layout and name as written:
[how it reads a file and what each layout becomes](at-which-stage-of-slints-compiler-the-generator-reads-a-slint-file.md).

## What is open

- How much of the Android screen tests can stay.
  59 files,
  by the review's count,
  draw handwritten screens;
  nobody has sorted them.

What each player screen still needs from the generator,
piece by piece and with the counts,
is recorded in
[what each player screen still needs](what-each-player-screen-still-needs-from-the-compose-generator.md)
and its
[CSV](what-each-player-screen-still-needs-from-the-compose-generator.csv).

The differences between the two apps are listed in three records and settled in D215 to D217.


## Who looked at it

A model from another vendor read the plan against the trial and both apps on 2026-12-31.
Its points on long lists,
the fold,
the keyboard on screen,
TalkBack's actions,
colors,
tests and the build are in this page.
Its claim that Slint's crates are also offered under the MIT license is wrong:
the manifests of `i-slint-core`,
`i-slint-compiler` and `i-slint-common` 1.19.1 name three licenses,
and MIT is not among them.
