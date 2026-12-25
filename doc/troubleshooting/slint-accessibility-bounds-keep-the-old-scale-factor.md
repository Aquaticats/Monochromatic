# Slint 1.19.1 keeps accessibility bounds at the old scale factor after a scale change, so a driver clicks wrong places

Tool under test:
Slint 1.19.1 with the winit backend (`i-slint-backend-winit` 1.19.1,
AccessKit 0.25.2),
read through the `a11y` command of `monochromatic-nested-wayland-session` 0.7.1.

## Symptom

A window's scale factor changes,
the app redraws at the new scale,
and its accessibility tree still reports some or all elements where they were.
The bounds are physical pixels,
so after a change from scale 1 to scale 2 a kept element reads half as far from the corner and half as large.

In the music player's main window at 1280 by 800 logical pixels,
after `scale 2`:

- `Search music` and `Settings` still read `1168,4,48,48` and `1224,4,48,48`,
  and the window itself `0,0,1280,800`.
- `Play` and `Open folder` read twice their former bounds,
  as they should.

In a window whose logical layout does not depend on the scale,
nothing changes at all.
Read bounds that are old,
and `click`,
which takes logical points,
lands somewhere else.

## Root cause

Bounds are computed in physical pixels
([`accesskit.rs`, lines 786 to 793](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L786-L793)):

```rust
// internal/backends/winit/accesskit.rs
let physical_origin = (absolute_origin * scale_factor).cast::<f64>();
let physical_size = (geometry.size * scale_factor).cast::<f64>();
node.set_bounds(accesskit::Rect {
```

After the first tree,
a node is built again only when a Slint property it read has changed
([lines 252 to 263](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L252-L263)):

```rust
// internal/backends/winit/accesskit.rs, rebuild_tree_of_dirty_nodes
cached_node
    .tracker
    .as_ref()
    .evaluate_if_dirty(|| {
        let scale_factor = ScaleFactor::new(window.scale_factor());
```

A new scale factor is handed to the window and nothing more is done for accessibility
([`winitwindowadapter.rs`, lines 1788 to 1800](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/winitwindowadapter.rs#L1788-L1800)):

```rust
// internal/backends/winit/winitwindowadapter.rs
WinitWindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer } => {
    if std::env::var("SLINT_SCALE_FACTOR").is_err() {
        self.window().dispatch_event_with_result(
```

So a node is rebuilt after a scale change only when something else about it changed.
Why `Play` and `Open folder` were rebuilt in the music player and `Settings` was not,
was not traced.

## Verification

Version under test:
the crates.io release 1.19.1,
whose `accesskit.rs` and `winitwindowadapter.rs` are byte for byte those of tag `v1.19.1`,
commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0`.

A probe with one label at a fixed place:

```toml
# Cargo.toml
[package]
name = "scale-bounds-probe"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
slint = { version = "=1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-software", "accessibility", "compat-1-2"] }

[workspace]
```

```rust
// src/main.rs
//! Probe: a window whose logical layout does not depend on the scale factor.
slint::slint! {
    export component Probe inherits Window {
        Text { x: 40px; y: 20px; width: 200px; height: 30px; text: "fixed label"; }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    return Probe::new()?.run();
}
```

```sh
# shell, in the probe's folder, after cargo build
run="$(mktemp --directory "${XDG_RUNTIME_DIR:?}/probe.XXXXXX")"
env --ignore-environment PATH="$PATH" HOME="$run" XDG_RUNTIME_DIR="$run" NO_COLOR=1 \
  monochromatic-nested-wayland-session --headless --size 400x300 --socket "$run/control.sock" \
  --accessibility -- "$PWD/target/debug/scale-bounds-probe" > "$run/session.log" 2>&1
# shell, in a second terminal, with run set to the same folder
ask() { printf '%s\n' "$*" | socat -t 30 - "UNIX-CONNECT:$run/control.sock"; }
ask a11y | tr ';' '\n'
ask scale 2
sleep 3
ask a11y | tr ';' '\n'
ask quit
```

Fails,
unpatched,
in the `ask a11y` after `ask scale 2`
(a picture taken then is 800 by 600,
so the app had redrawn):

```text
# reply of ask a11y at scale 2, states left out
role=frame bounds=0,0,400,300
role=label name=fixed%20label bounds=40,20,200,30
```

Works,
with the patch from [Verified workarounds](#verified-workarounds):

```text
# reply of ask a11y at scale 2, states left out
role=frame bounds=0,0,800,600
role=label name=fixed%20label bounds=80,40,400,60
```

At scale 1 both builds read `0,0,400,300` and `40,20,200,30`.

## Verified workarounds

**Read bounds at the scale the session started with.**
Start the session with the `--scale` that is wanted and take coordinates before any `scale` command,
divided by that scale.
Tradeoff:
a test of a scale change cannot use the tree to find elements after the change;
it has to use the picture.

**Patch the backend** (verified on the probe,
not applied to any app of this repository):

```diff
# internal/backends/winit/winitwindowadapter.rs, the ScaleFactorChanged arm
     // TODO: otherwise send a resize event or try to keep the logical size the same.
+
+    // Accessibility bounds are physical pixels, and only nodes whose properties
+    // changed are rebuilt, so a new scale factor needs the whole tree again.
+    #[cfg(enable_accesskit)]
+    if let Some(adapter_cell) = self.accesskit_adapter() {
+        if let Ok(mut adapter) = adapter_cell.try_borrow_mut() {
+            adapter.reload_tree();
+        }
+    }
 }
```

Verified by copying the published `i-slint-backend-winit` 1.19.1 crate to a scratch folder,
applying the change and building the probe with
`[patch.crates-io] i-slint-backend-winit = { path = "../i-slint-backend-winit" }`.
Tradeoffs:
the whole tree is built again at each scale change,
which costs time in a window with many elements;
the change was not built against Slint's `master` and its test suite was not run.

## What does not work

- Waiting longer:
  the music player's tree read four seconds after `scale 2` still held the old bounds.

## Upstream filing decision

Not filed.
The draft in this section is kept and is **not ready to file**.

`.out-of-scope/` was checked:
no exemption covers Slint.

Duplicate and work-in-progress search on 2026-12-24,
`gh search issues --repo slint-ui/slint --include-prs` for `reload_tree`,
`ScaleFactorChanged accesskit`,
`accessibility HiDPI bounds` and `a11y scale factor`,
and `gh pr list --state all --search ScaleFactorChanged`:
no report of this.
Open pull request [15740](https://github.com/slint-ui/slint/pull/15740),
"Repaint the whole window when only the scale factor changes",
changes drawing and not the accessibility tree.
On `master` at `1c70a2ec47` the `ScaleFactorChanged` arm still has no reload.
No branch name matching `access`,
`a11y`,
`scale` or `dpi` held a change to it.

1. Upstream's fault:
   yes,
   Slint computes the bounds and decides when to compute them again.
2. Upstream can fix it:
   yes.
3. Supported use:
   yes,
   the winit backend both serves AccessKit and handles scale changes.
4. Contributions welcome:
   `CONTRIBUTING.md` invites issues and pull requests,
   names AI coding assistants,
   and asks that a contributor wrote the contribution themself and accepts MIT-0.
   A filing should say what an agent wrote.
5. Likely to be fixed:
   nothing found against it.
6. Prototype:
   yes,
   verified against the unpatched build.

Trust or blocklist system:
no file named for vouching or blocking on `master`.
Automation:
a new issue gets the label `need triaging`,
and an hourly workflow has Claude give it an area label and a type.

Readiness items not run:
a public reproduction repository with a workflow that fails on the assertion
(it needs a repository in the poster's account,
which this work was not asked to create),
and a build of the patch on `master`.
Filing puts the poster's name on a report an agent wrote;
a maintainer who judges it low-effort may close it or block the account.
Whether to file is the poster's decision.

~~~markdown
## Bug Description

After the window's scale factor changes, the AccessKit tree of the winit backend keeps the old physical bounds for every node whose Slint properties did not change. Tools that use the bounds then point at the wrong places.

[Bounds are physical pixels](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L786-L793), [nodes are rebuilt only when dirty](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L252-L263), and [the scale change does not reload the tree](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/winitwindowadapter.rs#L1788-L1800).

Expected: after scale 1 to 2 the label of the reproduction reports `80,40,400,60`. Actual: it keeps `40,20,200,30`.

A change that fixes the probe: call `reload_tree()` on the AccessKit adapter in the `ScaleFactorChanged` arm.

Written with an AI agent; the reproduction, source reading and prototype were run by the agent.

## Reproducible Code (if applicable)

```slint
export component TestCase inherits Window {
    Text { x: 40px; y: 20px; width: 200px; height: 30px; text: "fixed label"; }
}
```

## Environment Details

- Slint Version: 1.19.1
- Platform/OS: Linux, Wayland (a headless Smithay compositor of our own)
- Programming Language: Rust
- Backend/Renderer: winit, software
~~~

---

**Written by Claude** on 2026-12-24 and not yet accepted by the owner.
