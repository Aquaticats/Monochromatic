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
Searches of `slint-ui/slint` issues and pull requests on 2026-12-24 for
`font loading slow`,
`fontique startup`,
`fontconfig startup` and `time to first frame` returned nothing.
