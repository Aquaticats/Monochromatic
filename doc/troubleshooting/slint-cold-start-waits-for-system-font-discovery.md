# Slint 1.19.1 on Linux shows its first window late because platform setup waits for system font discovery

## Symptom

A fresh Slint process takes hundreds of milliseconds to its first frame,
even with a small window and no work of its own.
There is no error message.
On a machine where `fc-list` lists 3205 fonts,
a Slint-only copy of the browser picker needed a median of 236 ms (99 to 479 ms).
Opening another window in the same process takes milliseconds.

## Root cause

Choosing the platform starts font discovery on a separate thread
([`internal/backends/selector/api.rs:283`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/selector/api.rs#L283)):

```rust
// internal/backends/selector/api.rs:283
        let _prefetch = i_slint_core::font_collection::prefetch();
```

The thread asks for every system font
([`internal/common/sharedfontique.rs:27`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/common/sharedfontique.rs#L27)):

```rust
// internal/common/sharedfontique.rs:27
        fontique::Collection::new(fontique::CollectionOptions { shared, system_fonts: !cfg!(miri) })
```

`fontique` 0.12.0 loads the whole fontconfig configuration
([`fontconfig.rs:616`](https://github.com/linebender/parley/blob/6e1143dda817360dd3a2a64f9133c6e5dfabd881/fontique/src/backend/fontconfig.rs#L616)),
then sorts the installed fonts once for each generic family
([`fontconfig.rs:689`](https://github.com/linebender/parley/blob/6e1143dda817360dd3a2a64f9133c6e5dfabd881/fontique/src/backend/fontconfig.rs#L689)):

```rust
// fontique/src/backend/fontconfig.rs:689
            let Ok(font_set) = config.font_sort(&pattern, true) else {
```

Setup on the main thread then waits for that thread to end
([`internal/core/font_collection.rs:62`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/font_collection.rs#L62)):

```rust
// internal/core/font_collection.rs:62
            let collection = worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
```

A system-call trace agrees:
the main thread stopped in one `futex` wait,
and it resumed within 5 ms of the font thread's last call.

An earlier reading blamed helper programs (`dbus-send`,
`gsettings`,
`fc-match`).
They come from `sctk-adwaita`,
which `winit` 0.30.13 uses only when the program draws its own title bar.
KWin offers to draw title bars,
so by that source they do not run there.
The nested session of this repository does not offer it,
and there they add to every window.

## Verification

Versions:
`slint` 1.19.1,
`fontique` 0.12.0,
`winit` 0.30.13,
KWin 6.8.4.

Harness:
a copy of the picker that prints a timestamp at each startup step,
run with `WAYLAND_DEBUG=1` inside a hidden KWin on a private bus:

```sh
# Shape of the command; the session script starts each arm in turn.
dbus-run-session --config-file=bus.conf -- \
  env XDG_CONFIG_HOME="$session/settings" XDG_CACHE_HOME="$session/cache" \
  kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket probe-0 --exit-with-session=<script>
```

### Slow

- System fonts,
  fresh process:
  median 236 ms,
  99 to 479 ms over 10 launches.

### Fast

- One supplied font,
  fresh process,
  alternated with the slow arm:
  median 48 ms,
  19 to 148 ms over 10 launches.
- System fonts,
  new window in a process that is already running:
  median 7.2 ms from request to the finished frame,
  slowest 37.6 ms over 39 windows,
  waits for a busy processor included.

The hidden KWin had a cache folder of its own.
Earlier runs of this page shared the desktop's cache folder,
which made KDE rebuild its application database again and again
([the KService record](kservice-rebuilds-its-database-again-and-again-when-programs-read-different-mimeapps-lists.md));
their figures (medians of 698 and 177 ms) are withdrawn.

### Measured with the interface font supplied

The workaround that hands Slint the interface font alone was built in the package,
measured,
and then taken out again:
the server's first window,
which it was for,
was not shown faster,
and no fewer files were read before a first window.
Below,
"present" is the package without it and "new" the package with it.

The present build and the new one,
started in turn inside a hidden KWin on this desktop on 2026-12-25,
with the desktop's own fontconfig settings and font cache and 3205 fonts.
The time runs from starting the program to the first frame with a buffer,
read from `WAYLAND_DEBUG` output.
Load average was 54 to 64,
and the `full avg10` of `/proc/pressure/io` was just under 20 at each session's start.

Picker on its own,
14 starts of each:

- present:
  median 83.2 ms,
  66.1 to 209.7;
- new:
  median 36.3 ms,
  28.0 to 79.9;
- new as a share of present,
  per pair:
  median 44.7 percent,
  17.2 to 89.1.

Server's first window,
11 starts of each,
one session:

- present:
  median 307.3 ms,
  224.5 to 562.2;
- new:
  median 337.8 ms,
  185.5 to 860.5;
- new as a share of present,
  per pair:
  median 112.1 percent,
  56.4 to 167.3.

**The server's first window was not faster in that session.**
The new server took a median of 258 ms to send its first Wayland message and the present one 30 ms,
and the present one then waited for its fonts.
The new program reads fontconfig's configuration on its main thread before it connects,
and in that session this took about as long as the whole load the present build waits for.
In the picker's session it took about 21 ms.
What makes it differ by that much is not established.
Under `strace` on a rented machine with 2536 fonts (three starts each,
another machine),
the new server reported its window at 56 ms in one run where the present one did at 86 ms,
and neither stalled.

Server's later windows,
33 of each:
present median 13.4 ms,
new median 10.0 ms.

Files opened before the first window,
by thread:

- Present build on this desktop:
  main thread 72,
  Slint's font thread 182 (165 of them fontconfig's configuration and caches),
  and the main thread waits for that thread.
- Both builds in the repository's nested compositor on a rented machine,
  where the programs draw their own title bar and start `dbus-send`,
  `gsettings` and `fc-match` (153 files between them in each build):
  present main thread 55 and font thread 75;
  new main thread 132 (69 of them configuration and caches) and loading thread 81.

So the change opened more files before the first window,
and the main thread's own path held about as many as before:
it saved processor time,
and on a slow disk it may save nothing.

The first window looked as the present build's:
screen pictures of the two builds were equal byte for byte,
light and dark,
for a Latin link,
a link in several scripts,
and browser names in several scripts
(rented machine,
nested compositor,
Ubuntu's fonts,
not this desktop's).
On this desktop,
both builds open only the two files of Adwaita Sans from the system's font folders
before a first window of a Latin link,
which is the family fontconfig sorts first for `system-ui` here.
The timings and the counts of files were taken before the branch with the client of the picker server was merged.
After that merge,
pictures of the picker without a server were again equal byte for byte to those of that branch without this change,
light and dark,
in the same three cases.

### What else the first start waits for

From one start of the present picker under `strace` in KWin,
load average about 160;
`strace` inflates the parts with many system calls,
so take the shares as rough.
Of 2693 ms to the first frame:

- loading the program and its libraries,
  up to the first D-Bus connection:
  16 percent;
- asking the desktop portal for the color scheme:
  4 percent;
- setting up the window system:
  19 percent;
- waiting for the font thread:
  16 percent;
- building the window,
  with finding the browsers and starting accessibility:
  32 percent;
- drawing and handing over the first frame:
  12 percent.

Nothing of this was changed;
the trace was taken to say where the time goes.

## Verified workarounds

### Keep one process running

Fonts load once,
and later windows skip discovery.
Tradeoffs:
the first window is still slow,
and the process holds memory while idle
(24 MB resident,
5.6 MB of it private,
in the probe).

### Hand Slint the interface font alone and load every font beside it

`package/browser-selector/desktop-app` had this and does not keep it.
It stood in `src/fonts_of_picker_windows.rs`,
with the calls into fontconfig in `src/interface_font_through_fontconfig_on_linux.rs`
and `src/fontconfig_calls_on_linux.rs`.
The code and its tests are in the history:
`git log --all --grep='takes the interface font out'` finds the commit that removed them,
and reverting that commit brings them back.

1. Before anything starts Slint,
   ask fontconfig which fonts stand for `system-ui`,
   with the calls `fontique` makes and in its order:
   `FcInitLoadConfig`,
   `FcConfigBuildFonts`,
   a pattern holding only the family,
   `FcConfigSubstitute`,
   then `FcFontSort` with trimming.
   The first font's family is the one Slint draws text from when the markup names none.
   A second sort,
   of that family and without trimming,
   names its files,
   up to the first font of another family.
2. Make a shared `fontique` collection without system fonts,
   register those files,
   set the family as `SystemUi` and `SansSerif`,
   and hand it to Slint with `set_shared_collection`.
3. Load the system collection on a thread that nothing waits for.
4. Before a window is made or given a text,
   look up every character in the interface font's face for each weight the markup uses,
   the ellipsis included.
   A missing one waits for the thread and puts the system collection in place.
   A later window puts it in place once it is loaded.

No public call puts the system's fonts in place after the start.
`set_shared_collection` refuses once Slint's context exists
([`font_collection.rs:48`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/font_collection.rs#L48-L52)),
and `shared_collection()` hands out a clone
([`lib.rs:793`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/api/rs/slint/lib.rs#L793-L798)).
`load_system_fonts` on that clone changes the clone alone
([`collection/mod.rs:282`](https://github.com/linebender/parley/blob/6e1143dda817360dd3a2a64f9133c6e5dfabd881/fontique/src/collection/mod.rs#L282-L284)):

```rust
// fontique/src/collection/mod.rs:282
    pub fn load_system_fonts(&mut self) {
        self.system = Some(System::new());
    }
```

`system` is a field of each clone,
and the part clones share holds no system fonts
([`collection/mod.rs:847`](https://github.com/linebender/parley/blob/6e1143dda817360dd3a2a64f9133c6e5dfabd881/fontique/src/collection/mod.rs#L847-L853)):

```rust
// fontique/src/collection/mod.rs:847
struct Shared {
    #[allow(unused)]
    version: AtomicCounter,
    #[cfg(feature = "std")]
    #[allow(unused)]
    data: Mutex<CommonData>,
}
```

So the picker replaces `collection` and `source_cache` inside Slint's context,
through `slint::private_unstable_api::ensure_context()`.

What guarded it,
in the package's tests:

- a unit test compares the interface font's face for each weight with the one a load of every system font chooses;
- a unit test looks up each character of a link in eleven scripts both ways,
  and names a script no font of the machine has;
- session tests require that Slint held only the interface font when the first window was made,
  and that the first window's picture equals a later window's,
  which has every font.

On a rented machine each of three deliberate breakages failed tests:
the old order of starting,
a first window that waits for the fonts,
and a glyph check that always says yes.

Tradeoffs:

- It uses Slint's private API,
  and `fontique` 0.12 behind a feature Slint marks unstable,
  so a Slint upgrade can stop the build.
  An upgrade that changes which family Slint draws from fails the unit test
  that compares the interface font with every system font.
- fontconfig's configuration is read twice,
  by the match and by the loading thread,
  so more files are opened before the first window.
- The loading thread starts before the first window.
  Started after it,
  fewer files would be opened before the window,
  and a first window needing other fonts would be slower than before,
  because the load would no longer overlap the start of the window system.
  That order was reasoned from the source and not built.
- A first window holding a character the interface font lacks waits for every font,
  after the match.
- Fonts a `.slint` file imports would be dropped by the replacement;
  the picker imports none.
- With `SLINT_DEFAULT_FONT` or `SLINT_FONT_PATH` set,
  or no interface font found,
  nothing changes.
- Linux only.

What would settle whether to bring it back:
another session with the server on a quieter disk.
If fontconfig's configuration is then still most of the cost,
the next candidate is the answer kept from the last start
(the family and its files,
checked against the modification times of fontconfig's configuration files and folders),
which was not built.

### Supply the fonts

With the `unstable-fontique-012` feature,
call this before anything creates the Slint platform:

```rust
// Before the first Slint component or context.
use slint::fontique_012::fontique;
let mut collection =
    fontique::Collection::new(fontique::CollectionOptions { shared: true, system_fonts: false });
let fonts = collection.register_fonts(fontique::Blob::new(std::sync::Arc::new(font_bytes)), None);
collection.set_generic_families(fontique::GenericFamily::SansSerif, fonts.iter().map(|font| font.0));
slint::fontique_012::set_shared_collection(collection)?;
```

Tradeoffs:
text outside the supplied fonts has no fallback,
the feature is marked unstable and tied to one `fontique` version,
and one fresh start of ten came within 20 ms.

## What does not work

- Pointing `FONTCONFIG_FILE` at a file that names one font folder.
  The font thread still read the system fontconfig files and font folders.
- Relying on Slint's background discovery.
  It overlaps other setup work,
  but setup still waits for it to end.
- Asking `fc-match system-ui` which font Slint draws with.
  fontconfig reads `-` in a pattern as the start of a point size
  ([Font Names](https://www.freedesktop.org/software/fontconfig/fontconfig-user.html#:~:text=characters%20in%20family%20names%20must%20be%20preceded)),
  so it matches a family named `system`.
  On this machine it answers Noto Sans,
  and Slint draws Adwaita Sans.
- One `FcFontMatch` in place of the sort.
  A match is another question than the one `fontique` asks,
  and it cost more.
  Medians of 25 runs of a C probe on this machine,
  load average about 118:
  loading the configuration and the font lists took 11.2 ms;
  with one match added,
  22.2 ms;
  with one trimmed sort added instead,
  16.7 ms;
  with the eight sorts `fontique` makes,
  49.4 ms.
- Giving the shared collection the system's fonts later through public calls.
  The reasons are in the workaround above.

## Upstream filing decision

Nothing to file.

1. Upstream's fault:
   no.
   Slint documents the way to skip discovery
   ([`api/rs/slint/lib.rs:802`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/api/rs/slint/lib.rs#L802)),
   and already moved discovery to a background thread.
2. Upstream can fix it:
   the documented call is the remedy.
3. Supported use case:
   yes,
   by the same documentation.
4. Contribution welcome:
   not checked,
   because the first constraint fails.
5. Likely to be fixed:
   not applicable.
6. Prototype:
   not applicable;
   the documented call was measured instead.

`.out-of-scope/` has no Slint entry.
Searches of `slint-ui/slint` issues and pull requests on 2026-12-24 for `font loading slow`,
`fontique startup`,
`fontconfig startup` and `time to first frame` returned nothing.

### A shared `fontique` collection's clones do not see `load_system_fonts`

Nothing to file.
The option promises that "any changes to the collection will be visible to all clones"
([`collection/mod.rs:38`](https://github.com/linebender/parley/blob/6e1143dda817360dd3a2a64f9133c6e5dfabd881/fontique/src/collection/mod.rs#L38-L40)),
and loading the system's fonts is a change the clones do not see,
as the workaround above shows.

Searched on 2026-12-25 with `gh search issues` and `gh search prs` on `linebender/parley` for `load_system_fonts`,
`load_system_fonts clone`,
`shared collection system fonts` and `CollectionOptions shared`:
no report of it.
[Pull request 1042](https://github.com/linebender/parley/pull/1042),
"fontique:
Rework `Collection` sharing",
was open and removes `CollectionOptions::shared` and `make_shared`;
its text says changes to a collection no longer propagate to its clones.

1. Upstream's fault:
   yes,
   the documented promise does not hold for this method at 6e1143dd.
2. Upstream can fix it:
   yes.
3. Supported use case:
   yes,
   both the option and the method are public.
4. Contribution welcome:
   not checked,
   because the fifth constraint fails.
5. Likely to be fixed:
   no,
   the open rework removes the promise instead.
6. Prototype:
   not made,
   for the same reason.

`.out-of-scope/` has no entry for `parley` or `fontique`.
A comment on the pull request would add nothing to it.
