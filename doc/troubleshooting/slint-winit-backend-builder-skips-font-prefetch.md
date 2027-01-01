# Slint 1.19.1's winit backend builder starts system font discovery on the calling thread

## Symptom

A Slint program that builds `i_slint_backend_winit::Backend` with `Backend::builder().build()` and
installs it with `slint::platform::set_platform` reads every system font on its main thread.
Slint's `BackendSelector` starts the same discovery on a background thread before it builds the
backend,
so its main thread only waits for that thread.
In the Browser Selector server,
building the winit backend directly to keep the window-settings
hook without X11 moved that discovery onto the main thread.
The first link after login then cost about 2 to 3 ms more processor time on the main thread:
five rounds on a rented machine without a graphics card measured a ratio of 0.325 to 0.349
against an empty Slint window before Wayland alone and 0.388 to 0.438 after.

## Root cause

`i_slint_backend_winit::Backend::builder().build()` builds the winit backend and its event loop
without calling Slint's font prefetch:

```rust
// internal/backends/winit/lib.rs:407-427, Slint v1.19.1
    pub fn build(self) -> Result<Backend, PlatformError> {
        #[allow(unused_mut)]
        let mut event_loop_builder =
            self.event_loop_builder.unwrap_or_else(winit::event_loop::EventLoop::with_user_event);
        ...
        let shared_data = Rc::new(SharedBackendData::new(
            event_loop_builder,
            self.renderer_name,
            self.requested_graphics_api.clone(),
            self.allow_fallback,
        )?);
```

The link is
[internal/backends/winit/lib.rs lines 407 to 427](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/lib.rs#L407-L427).

`slint::platform::set_platform` then creates Slint's context,
which calls
`font_collection::take_or_create()` and discovers every system font on the calling thread:

```rust
// internal/core/platform.rs:255-272, Slint v1.19.1
pub fn set_platform(platform: Box<dyn Platform + 'static>) -> Result<(), SetPlatformError> {
    crate::context::GLOBAL_CONTEXT.with(|instance| {
        ...
        drop(crate::SlintContext::new(platform));
```

The link is
[internal/core/platform.rs lines 255 to 272](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/platform.rs#L255-L272).

```rust
// internal/core/context.rs:227-232, Slint v1.19.1
    fn on_platform(
        platform_context: core::pin::Pin<Rc<PlatformContext>>,
        timers: crate::timers::TimerListRc,
    ) -> Self {
        #[cfg(feature = "shared-parley")]
        let collection = crate::font_collection::take_or_create();
```

The link is
[internal/core/context.rs lines 227 to 232](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/context.rs#L227-L232).

`take_or_create` joins a pending prefetch thread when one exists and otherwise calls
`sharedfontique::create_collection(true)` on the current thread:

```rust
// internal/core/font_collection.rs:58-75, Slint v1.19.1
pub(crate) fn take_or_create() -> sharedfontique::Collection {
    #[cfg(feature = "std")]
    match PENDING.take() {
        Some(Pending::Prefetching(worker)) => {
            let collection = worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            return sharedfontique::init_collection(collection, true);
        }
        ...
    }
    sharedfontique::create_collection(true)
}
```

The link is
[internal/core/font_collection.rs lines 58 to 75](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/font_collection.rs#L58-L75).

`BackendSelector::select_internal` is the path that spawns the prefetch thread first:

```rust
// internal/backends/selector/api.rs:276-283, Slint v1.19.1
    fn select_internal(&mut self) -> Result<(), PlatformError> {
        self.selected = true;
        if i_slint_core::SlintContext::current().is_some() {
            return Err(PlatformError::SetPlatformError(
                i_slint_core::platform::SetPlatformError::AlreadySet,
            ));
        }
        let _prefetch = i_slint_core::font_collection::prefetch();
```

The link is
[internal/backends/selector/api.rs lines 276 to 283](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/selector/api.rs#L276-L283).

`prefetch` spawns the thread named `slint-font-collection`;
its guard keeps the pending
collection until `set_platform` takes it:

```rust
// internal/core/font_collection.rs:30-42, Slint v1.19.1
#[must_use = "the prefetched collection is discarded when the guard is dropped"]
pub fn prefetch() -> Option<PrefetchGuard> {
    #[cfg(all(feature = "std", feature = "shared-parley", not(target_family = "wasm")))]
    if crate::SlintContext::current().is_none() && PENDING.with_borrow(Option::is_none) {
        let worker = std::thread::Builder::new()
            .name("slint-font-collection".into())
            .spawn(|| sharedfontique::system_collection(true))
            .ok()?;
        PENDING.set(Some(Pending::Prefetching(worker)));
        return Some(PrefetchGuard { _not_send: core::marker::PhantomData });
    }
    None
}
```

The link is
[internal/core/font_collection.rs lines 30 to 42](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/font_collection.rs#L30-L42).

An earlier reading expected the same difference in the picker-on-its-own path.
That path calls `slint::private_unstable_api::ensure_context()`,
which reaches
`i_slint_core::with_global_context`;
that function starts `font_collection::prefetch()` itself
([context.rs line 583](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/context.rs#L583)),
so it already prefetches without the winit backend builder.
Only the server's `serve` path installs the platform with `set_platform` instead.

## Verification

Versions:
`slint` 1.19.1,
`i-slint-backend-winit` 1.19.1,
`i-slint-core` 1.19.1,
`fontique` 0.12.0,
`winit` 0.30.13,
Slint commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0` (tag v1.19.1).

The small probe is
[`slint-winit-backend-builder-skips-font-prefetch-probe.rs`](slint-winit-backend-builder-skips-font-prefetch-probe.rs).
It installs Slint's winit backend in one of three modes and exits before making a window:

- `builder`:
  `Backend::builder().build()` then `set_platform`;
- `builder-prefetch`:
  the same with `i_slint_core::font_collection::prefetch()` held until
  `set_platform`;
- `selector`:
  `slint::BackendSelector::new().backend_name("winit".into()).select()`.

It was built as an example in a scratch worktree of `package/browser-selector/desktop-app`
with that package's locked Slint 1.19.1 dependencies:

```sh
mkdir -p package/browser-selector/desktop-app/examples
cp doc/troubleshooting/slint-winit-backend-builder-skips-font-prefetch-probe.rs \
  package/browser-selector/desktop-app/examples/font_prefetch_probe.rs
cargo build --release --example font_prefetch_probe
```

Each mode ran in a fresh process under `valgrind --tool=callgrind --separate-threads=yes`
inside the repository's headless nested Wayland compositor,
with the probe as its hosted client.
Counting instructions per thread gave:

- `builder`:
  main thread 59,904,082 instructions,
  second thread 195,063 instructions.
  `libfontconfig`'s sorting path took 5,044,024 instructions on the main thread,
  and the main thread is the largest of the three totals.
- `builder-prefetch`:
  main thread 18,365,130 instructions,
  font thread 41,530,399 instructions,
  third thread 194,912 instructions.
- `selector`:
  main thread 18,546,365 instructions,
  font thread 41,680,442 instructions,
  third thread 194,907 instructions.

In `builder`,
the main thread carries about 41.5 million more instructions than in either
prefetched mode,
while the process totals stay near 60 million instructions.
The prefetched modes move the font discovery to the second thread;
the work does not vanish.
Wall time also overlaps it with the backend build instead of adding it after it.

The server itself showed the same split under `callgrind` in a headless nested Wayland session,
with total instructions per thread on the `serve` startup path:

- old server (`92ef353c49d`):
  main thread 37,111,912 instructions,
  font thread 41,660,880 instructions.
- server built for Wayland alone (`73c9e075b26`,
  with the client-file keeper call omitted for
  this run because `valgrind` 3.22.0 gets SIGSEGV in that thread's `rustix` auxv read):
  main thread 77,614,900 instructions,
  with `libfontconfig`'s sorting path at 5,043,520 instructions and `libexpat` at 2,401,548
  instructions on the main thread;
  the font thread is gone.

The Browser Selector speed test also measured five rounds on one rented machine without a
graphics card:

- before Wayland alone (`92ef353c49d`):
  first link ratio 0.323,
  0.332 and 0.354 in three rounds;
  the earlier review run measured 0.325 to 0.349 over five rounds;
- after Wayland alone (`73c9e075b26`):
  0.405,
  0.417,
  0.419 and 0.440 in four rounds;
  the earlier review run measured 0.388 to 0.438 over five rounds;
- putting back only X11 features:
  0.412;
- putting back only the removed start checks and socket naming:
  0.412;
- putting back only the font prefetch with the winit backend built directly:
  0.333.

### The count test, the bound and the wait

The count test `font_thread_of_the_server::the_server_reads_fonts_off_its_main_thread`
in `package/browser-selector/desktop-app/tests/picker_in_a_nested_wayland_session`
traces the server's start with `strace` and counts which thread opens fontconfig's configuration,
its cache and installed font files.
With the prefetch line deleted in a rented machine's checkout,
the main thread opened 80 such files and the test failed;
with the line present the test passed and another thread opened them all.
The time bound `MOST_TIMES_FIRST_LINK` is 0.5115 again,
above every measured mended run (0.296 to 0.361 on the rented machine),
and it remains a guard against a first link that costs more than before Wayland alone;
the speed test's figure adds the threads that still exist when the first picture is shown,
so it leaves Slint's font thread that has ended by then out,
and the count test holds the font work.

Release builds in a hidden KWin measured the wall time a person waits for the first link,
from just before the client starts until KWin took the window's first picture,
with the prefetch and with the same line deleted,
in alternating turns in one session;
each round ran each build twice,
and one warm-up round was discarded.
The last five counted rounds,
each in milliseconds,
were these on this computer with 3,205 font faces:

- round 1:
  with the mend 86.90 and 219.56,
  without it 78.54 and 157.66;
- round 2:
  with the mend 140.76 and 198.09,
  without it 161.78 and 163.57;
- round 3:
  with the mend 184.04 and 130.18,
  without it 219.66 and 66.89;
- round 4:
  with the mend 184.35 and 134.30,
  without it 182.80 and 168.27;
- round 5:
  with the mend 104.12 and 85.16,
  without it 181.60 and 103.62.

The medians were 137.53 ms with the mend and 162.68 ms without it;
the ranges were 85.16 to 219.56 ms (slowest over fastest 2.58) and 66.89 to 219.66 ms (3.28).
The computer was heavily loaded (load average 48),
so its turns spread wide.

The last five counted rounds on the rented Beam machine with 8 font faces,
each in milliseconds:

- round 1:
  with the mend 41.45 and 42.76,
  without it 43.31 and 43.65;
- round 2:
  with the mend 43.65 and 43.06,
  without it 44.82 and 43.31;
- round 3:
  with the mend 41.96 and 42.99,
  without it 43.79 and 42.58;
- round 4:
  with the mend 42.57 and 42.76,
  without it 42.24 and 42.15;
- round 5:
  with the mend 43.33 and 40.99,
  without it 43.89 and 41.67.

The medians were 42.76 ms with the mend and 43.31 ms without it;
the ranges were 40.99 to 43.65 ms (slowest over fastest 1.06) and 41.67 to 44.82 ms (1.08).
The rented machine's 8 fonts cost so little that its two arms nearly agree.
The Browser Selector speed test with the mend on that rented machine gave first-link ratio 0.334,
under the bound 0.5115,
and running-server ratio 0.065,
under 0.114.
The full record is [the wait](../audit/browser-selector-how-long-a-person-waits-for-the-first-link-2027-01-01.md).

## Verified workarounds

Start the same prefetch in the Browser Selector server before it builds the winit backend,
and keep the guard until `set_platform` has consumed it
(`package/browser-selector/desktop-app/src/focus_permission_through_winit_on_linux.rs:160-209`):

```rust
let _prefetch = i_slint_core::font_collection::prefetch();
let backend = Backend::builder()
    .with_window_attributes_hook(move |attributes| {
        return with_permission(attributes, next_for_hook.borrow_mut().take());
    })
    .build()?;
slint::platform::set_platform(Box::new(backend))
    .map_err(slint::PlatformError::SetPlatformError)?;
```

The guard binding must be named (`let _prefetch = ...`),
not `let _ = ...`:
dropping the guard at once discards the prefetched collection and makes the main thread discover
fonts again.

Tradeoffs:

- It uses `i_slint_core`'s public module `font_collection` from the internal crate,
  so a Slint upgrade can move or remove that function;
  the package pins `i-slint-core` to the same `=1.19.1` release as `slint`
  (`package/browser-selector/desktop-app/Cargo.toml:52-54`).
- Font discovery still costs the same total processor time on the process,
  now on the
  background thread that overlaps the backend build;
  the thread that opens the first window
  waits instead of working.
- If Slint's context already exists,
  `prefetch()` returns nothing and nothing changes.

## What does not work

- Keeping the old `slint::BackendSelector` with its window-settings hook needs
  `unstable-winit-030`,
  which turns X11 on in `i-slint-backend-winit`;
  that is forbidden by
  [the no X11 decision](../decision/no-x11.md).
- Relying on `ensure_context()` to prefetch on the server path does not work:
  `set_platform` creates the context first,
  so `ensure_context()` finds an existing context
  and starts no prefetch.
- Adding the old X11 features back without the prefetch left the first link at 0.412.

## Upstream filing decision

Nothing to file.
Slint already starts the prefetch on its `BackendSelector` path,
and `Backend::builder()` is
the lower-level path the Browser Selector chose to keep its window-settings hook without X11;
the consumer can call the public `i_slint_core::font_collection::prefetch()` at its own boundary.

**Written by Claude**,
unapproved and non-final:
measured the probe and the server on rented
machines,
checked the source lines at Slint v1.19.1,
and open remains any Slint API move that
changes the private crate boundary.
