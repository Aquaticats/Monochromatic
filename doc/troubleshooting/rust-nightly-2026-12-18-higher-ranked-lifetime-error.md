# rustc 1.102.0-nightly (781473635) rejects a boxed Send future over an RPITIT with higher-ranked lifetime error

Status:
unapproved and non-final.
Written on 2026-12-18 by a Pi run.
What was done and checked is in Verification;
the upstream filing decision is open to the project owner.
The Git wrapper's fix was committed separately as `4d5e10976ce`.
This page records the compiler regression and the upstream evidence searched.

## Symptom

`rustc 1.102.0-nightly (781473635 2026-12-17)` (toolchain `nightly-2026-12-18`,
commit `78147363537551730187a46a130ed2bc2b08a8bd`) refuses the Git wrapper
(`package/git-policy/cli`) with `error: higher-ranked lifetime error` at
`return Box::pin(async move { ... })` sites whose functions return
`Pin<Box<dyn Future<Output = ...> + Send + 'a>>`.
The note says:

```text
could not prove `Pin<Box<{async block}>>: CoerceUnsized<Pin<Box<dyn Future<...> + Send>>>`
```

The same source compiles cleanly with
`rustc 1.102.0-nightly (09a4ad6b6 2026-12-16)` (toolchain `nightly-2026-12-17`,
commit `09a4ad6b65feb4e363c5625faf96a1e53db026b5`).

The minimal surface shape is an async helper that awaits a trait method returning
`impl Future<Output = T> + Send`,
where the trait implementation's `Self` type carries
a lifetime or generic parameter,
and an outer function boxes an async block that reaches
that helper into `Pin<Box<dyn Future<Output = ...> + Send + 'a>>`.

Error variants appear on the same code:
the default compiler gives `higher-ranked lifetime error` with the `CoerceUnsized` note,
while `-Znext-solver=no` gives `error: implementation of Start is not general enough`
with `Start would have to be implemented for the type Run<'0>, for any lifetime '0 ...`.
An existing upstream report,
rust-lang/rust#167796
([title and body](https://github.com/rust-lang/rust/issues/167796#:~:text=Send%20RPITIT%20that%20awaits%20another%20trait%27s%20RPITIT)),
shows another surface shape of the same regression:
a `Send` RPITIT that awaits another trait's `Send` RPITIT directly fails with
`error: S does not live long enough`;
dropping `+ Send` from the outer RPIT makes it compile there.

### Android native crate: `jni` 0.22.5

Added on 2026-12-18 by a Pi run;
unapproved and non-final.

`mise run //package/music-player/android-app:lint:clippy` fails on the update with
`error[E0478]: lifetime bound not satisfied` in `jni-0.22.5/src/refs/cast.rs:217`;
`error[E0311]: the parameter type `T` may not live long enough` in `jni-0.22.5/src/refs/reference.rs:449`;
and `error[E0309]: the parameter type `T` may not live long enough` in `jni-0.22.5/src/refs/auto.rs:288`.
The failure is in the dependency crate,
not in `musicplayer-native`'s own code.

## Root cause

The nightly commits differ by the bors rollup PR #167731.
`gh api repos/rust-lang/rust/compare/09a4ad6b6...781473635` reports 47 commits in that range.
Only rust-lang/rust#166951,
[Consider parent implied bounds for opaque implied bounds](https://github.com/rust-lang/rust/pull/166951#:~:text=Consider%20parent%20implied%20bounds%20for%20opaque%20implied%20bounds),
changes inferred outlives for opaque types and RPITITs.
The other outlives-related PR in the rollup,
#167521,
is gated behind
`-Zassumptions-on-binders=min_coroutines`:
the option defaults to disabled at
`compiler/rustc_session/src/options.rs:2515-2518`
([source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_session/src/options.rs#L2515-L2518)):

```rust
assumptions_on_binders: AssumptionsOnBinders = (AssumptionsOnBinders::Disabled,
    parse_assumptions_on_binders, [TRACKED],
    "allow deducing higher-ranked outlives assumptions from all binders (`for<'a>`), or only \
     coroutine-witness binders with `min_coroutines`; implies `-Znext-solver=globally`"),
```

and its changed arm asserts that flag at
`compiler/rustc_infer/src/infer/outlives/obligations.rs:337-338`
([source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_infer/src/infer/outlives/obligations.rs#L337-L351)):

```rust
PlaceholderTyOutlives(ty, region) => {
    assert!(self.tcx.assumptions_on_binders_min_coroutines());
```

The reproduction fails without any `-Z` flag,
so #167521 is not the cause.

PR #166951 changes the inferred-outlives path in these places.
At `09a4ad6b6`,
`inferred_outlives_of` had no opaque or RPITIT arm
(`compiler/rustc_hir_analysis/src/outlives/mod.rs:16-19`,
[source](https://github.com/rust-lang/rust/blob/09a4ad6b65feb4e363c5625faf96a1e53db026b5/compiler/rustc_hir_analysis/src/outlives/mod.rs#L16-L19)):

```rust
DefKind::Struct | DefKind::Enum | DefKind::Union => {
```

At `781473635`,
it answers for opaque types and forwards an RPITIT's synthetic associated
type to its opaque (`compiler/rustc_hir_analysis/src/outlives/mod.rs:16-25`,
[source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_hir_analysis/src/outlives/mod.rs#L16-L25)):

```rust
DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::OpaqueTy => {
    let crate_map = tcx.inferred_outlives_crate(());
    crate_map.clauses.get(&item_def_id.to_def_id()).copied().unwrap_or(&[])
}
DefKind::AssocTy
    if let Some(ty::ImplTraitInTraitData::Trait { opaque_def_id, .. }) =
        tcx.opt_rpitit_info(item_def_id.to_def_id()) =>
{
    tcx.inferred_outlives_of(opaque_def_id)
}
```

At `09a4ad6b6`,
the synthesized RPITIT associated type was explicitly given an empty list
at `compiler/rustc_ty_utils/src/assoc.rs:283-285`
([source](https://github.com/rust-lang/rust/blob/09a4ad6b65feb4e363c5625faf96a1e53db026b5/compiler/rustc_ty_utils/src/assoc.rs#L283-L285)):

```rust
// There are no inferred outlives for the synthesized associated type.
trait_assoc_ty.inferred_outlives_of(&[]);
```

At `781473635`,
that override is gone
(`compiler/rustc_ty_utils/src/assoc.rs:277-283`,
[source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_ty_utils/src/assoc.rs#L277-L283)),
and a new loop computes inferred outlives for every opaque item in
`compiler/rustc_hir_analysis/src/outlives/implicit_infer.rs:94-248`
([source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_hir_analysis/src/outlives/implicit_infer.rs#L94-L248)).
The loop takes the opaque's parent item and derives required clauses from the parent's
`assumed_wf_types` and explicit generics
(`implicit_infer.rs:122-167`):

```rust
for def_id in tcx.hir_crate_items(()).opaques() {
    // We need to calculate opaque type implied bounds "globally" because
    // when we have a function like
    // `fn foo<'a, 'b>(&'a &'b ()) -> impl Trait<'a, 'b> {}`, the opaque
    // `impl Trait<'a, 'b>` is in `assumed_wf_types` itself so we need
    // to be careful of cycles.
...
    // Add the clauses from assumed_wf_types of the parent.
    let parent = match tcx.opaque_ty_origin(def_id) {
        hir::OpaqueTyOrigin::FnReturn { parent, .. }
        | hir::OpaqueTyOrigin::AsyncFn { parent, .. }
        | hir::OpaqueTyOrigin::TyAlias { parent, .. } => parent.expect_local(),
    };
    let assumed_wf_types = tcx.assumed_wf_types(parent).iter().map(|&(ty, span)| {
        (
            fold_regions(tcx, ty, |region, _| {
                region_map.get(&region).copied().unwrap_or(region)
            }),
            span,
        )
    });
    for (ty, span) in assumed_wf_types {
        insert_required_clauses_to_be_wf(
            tcx,
            ty,
            span,
            &global_inferred_outlives,
            &mut item_required_clauses,
            &mut explicit_map,
        );
    }
```

It keeps every clause whose type arguments and regions are captured by the opaque and stores
the result for the opaque (`implicit_infer.rs:215-247`):

```rust
                // ...which captured regions it is known to outlive
                for sub in identity_args.iter().filter_map(GenericArg::as_region) {
                    // If the sup and sub args are the same, or the outlives
                    // relationship doesn't hold, nothing to do
                    if sup == sub.into() || !relation.contains(sup, sub.into()) {
                        continue;
                    }
                    // If the sup GenericArg contains only captured args...
                    let sup_captured = sup
                        .walk()
                        .filter_map(ty::GenericArg::as_region)
                        .all(|r| r.is_static() || region_map.values().contains(&r));
                    // ...and the sub region is captured...
                    let sub_captured = region_map.values().contains(&sub);
                    if sup_captured && sub_captured {
                        // ...then this is an an implied bound on the opaque
                        captured_item_required_clauses
                            .entry(ty::OutlivesClause(sup, sub))
                            .or_insert(tcx.def_span(def_id));
                    }
                }
            }

            let item_clauses_len = global_inferred_outlives
                .get(&def_id.to_def_id())
                .map_or(0, |c| c.as_ref().skip_binder().len());
            if captured_item_required_clauses.len() > item_clauses_len {
                clauses_added.push(rustc_hir::OwnerId { def_id });
                global_inferred_outlives.insert(
                    def_id.to_def_id(),
                    ty::EarlyBinder::bind_iter(captured_item_required_clauses),
                );
            }
```

The PR also treats a late-bound region as a free region while computing those clauses
(`compiler/rustc_hir_analysis/src/outlives/utils.rs:157-158`,
[source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_hir_analysis/src/outlives/utils.rs#L157-L158)):

```rust
// These occur when computing implied outlives for RPITs/RPITITs.
ty::ReLateParam(..) => true,
```

The trait method `Start::start(&mut self) -> impl Future<Output = u8> + Send` is lowered to an
RPITIT opaque whose parent is that method;
its parent's assumed well-formed types include the
`&mut Self` receiver.
The new loop therefore records inferred outlives clauses on the returned
opaque future that relate `Self` to the receiver's late-bound lifetime,
where `09a4ad6b6` recorded
none.
In the reproduction,
`Self` is `Run<'a>`,
a type carrying a lifetime;
in rust-lang/rust#167796,
`Self` is `Wrap<S>`,
a type carrying a generic parameter.
When the outer async function returns
its future as `Pin<Box<dyn Future<Output = u8> + Send + 'a>>`,
the coercion check must prove `Send`
for the async block and the opaque future it awaits.
The added implied outlives clauses make that
proof fail in the higher-ranked lifetime check:
`could not prove Pin<Box<{async block}>>: CoerceUnsized<Pin<Box<dyn Future<Output = u8> + Send>>>`.
The behaviour of the probes matches this reading:
a concrete owned `Self` with no lifetime compiles on `nightly-2026-12-18`,
and adding `S: 'static` to `Wrap<S>` in the #167796 reproduction makes it compile on `nightly-2026-12-18`.

A hypothesis considered during diagnosis was that PR #167521 (min-coroutines placeholder outlives)
caused this regression.
That reading is wrong:
its changed arm asserts
`assumptions_on_binders_min_coroutines()` (`obligations.rs:337-338`),
the option defaults to
`AssumptionsOnBinders::Disabled` (`options.rs:2515-2518`),
and the reproduction fails with no
`-Z` flag.

### The `jni` 0.22.5 surface

The same new opaque and RPITIT inferred-outlives clauses require explicit bounds on three
`Reference` implementations in `jni` 0.22.5 because each implements the trait's RPITIT method
`lookup_class<'caller>(...) -> Result<impl Deref<Target = Global<JClass<'static>>> + 'caller>`:

- `src/refs/reference.rs:431`:
  `unsafe impl<T> Reference for &T where T: Reference` needs its elided lifetime named;
  the added bound is `T: Reference + 'a`.
- `src/refs/auto.rs:270`:
  `unsafe impl<'local, T> Reference for Auto<'local, T>` adds the bound:
  `T: Reference + Into<JObject<'local>> + 'local`.
- `src/refs/cast.rs:202`:
  `unsafe impl<'any, 'from, To: Reference> Reference for Cast<'any, 'from, To>` adds the bound:
  `'any: 'from`,
  which its `PhantomData<&'from JObject<'any>>` already requires.

The three bounds are already implied by those type definitions,
so the patch changes no runtime behavior.
The published `jni` crate has no newer release:
the crates.io release list checked on 2026-12-18 through `gh api repos/jni-rs/jni-rs/releases`
has `v0.22.5` (2026-12-15) as the latest,
and `gh api repos/jni-rs/jni-rs/commits?per_page=20` shows no fix after it on `master`.

## Verification

Toolchains under test,
read from `rustc --version --verbose`:

- `nightly-2026-12-18`:
  `rustc 1.102.0-nightly (781473635 2026-12-17)`,
  commit `78147363537551730187a46a130ed2bc2b08a8bd`.
- `nightly-2026-12-17`:
  `rustc 1.102.0-nightly (09a4ad6b6 2026-12-16)`,
  commit `09a4ad6b65feb4e363c5625faf96a1e53db026b5`.
- `stable`:
  `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.

The harness is a scratch crate.
Its `Cargo.toml` only names the package and library path:

```toml
# Cargo.toml
[package]
name = "repro"
version = "0.0.0"
edition = "2021"

[lib]
path = "src/lib.rs"
```

Its `src/lib.rs`:

```rust
// repro.rs
use std::future::Future;
use std::pin::Pin;

pub trait Start {
    fn start(&mut self) -> impl Future<Output = u8> + Send;
}

pub async fn retry<S: Start>(s: &mut S) -> u8 {
    s.start().await
}

pub struct Run<'a>(&'a ());

impl Start for Run<'_> {
    async fn start(&mut self) -> u8 {
        let _ = self.0;
        0
    }
}

pub async fn run(x: &()) -> u8 {
    let mut r = Run(x);
    retry(&mut r).await
}

pub trait Runner {
    fn go<'a>(&'a self) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>>;
}

pub struct App<'a>(&'a ());

impl Runner for App<'_> {
    fn go<'a>(&'a self) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>> {
        return Box::pin(async move { run(self.0).await });
    }
}
```

Run it with both compilers named by their installed paths,
because chromapm puts its own `rustc`
first on `PATH` and its `RUSTUP_TOOLCHAIN` overrides `rustup run`:

```sh
RUSTC_18="$(rustup which --toolchain nightly-2026-12-18 rustc)"
RUSTC_17="$(rustup which --toolchain nightly-2026-12-17 rustc)"
CARGO_18="$(rustup which --toolchain nightly-2026-12-18 cargo)"
CARGO_17="$(rustup which --toolchain nightly-2026-12-17 cargo)"
mkdir -p out-18 out-17
"$RUSTC_18" --edition 2021 --crate-type lib repro.rs --out-dir out-18
"$RUSTC_17" --edition 2021 --crate-type lib repro.rs --out-dir out-17
RUSTC="$RUSTC_18" "$CARGO_18" check --offline --target-dir target-18
RUSTC="$RUSTC_17" "$CARGO_17" check --offline --target-dir target-17
```

### Patterns that fail

On `nightly-2026-12-18`,
default solver:

```text
error: higher-ranked lifetime error
  --> src/lib.rs:35:16
   |
35 |         return Box::pin(async move { run(self.0).await });
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: could not prove `Pin<Box<{async block@src/lib.rs:35:25: 35:35}>>: CoerceUnsized<Pin<Box<dyn Future<Output = u8> + Send>>>`
```

with `cargo check` exit status 101,
and the same message from direct `rustc` at `repro.rs:35`.
On `nightly-2026-12-18`,
`-Znext-solver=no`,
a second variant:

```text
error: implementation of `Start` is not general enough
  --> small.rs:34:16
   |
34 |         return Box::pin(async move { run(self.0).await });
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ implementation of `Start` is not general enough
   |
   = note: `Start` would have to be implemented for the type `Run<'0>`, for any lifetime `'0`...
   = note: ...but `Start` is actually implemented for the type `Run<'1>`, for some specific lifetime `'1`
```

The #167796 reproduction,
which returns a `Send` RPITIT directly instead of boxing the outer
function,
fails on `nightly-2026-12-18` with:

```text
error: `S` does not live long enough
  --> issue167796.rs:22:5
   |
22 |     fn get<'a>(&'a self) -> impl Future<Output = ()> + Send {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

### Patterns that work cleanly

On `nightly-2026-12-17`,
the harness compiles with direct `rustc` and with `cargo check`
(exit status 0).
On `stable 1.100.1`,
the harness compiles with direct `rustc` (exit status 0).
On `nightly-2026-12-18`,
the boxed-helper workaround in `Verified workarounds` compiles with
direct `rustc` (exit status 0),
and it compiles on `nightly-2026-12-17` as well.
On `nightly-2026-12-18`,
the #167796 reproduction compiles when `S: Sync + 'static` replaces
`S: Sync` in its impl blocks.

## Verified workarounds

### Box the awaited helper as a declared `Send` future

Change the unboxed async helper:

```rust
pub async fn retry<S: Start>(s: &mut S) -> u8 {
    s.start().await
}
```

to a function that boxes the async block and declares the future `Send`:

```rust
pub fn retry<'a, S: Start + Send + 'a>(
    s: &'a mut S,
) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>> {
    return Box::pin(async move { s.start().await });
}
```

The harness with this change compiles on both `nightly-2026-12-18` and `nightly-2026-12-17`.
This is the shape landed in the repository for `retry_refused_awaiting_start` in commit
`4d5e10976ce`
(`package/starting-and-watching-programs/core-rust/src/a_start_that_is_tried_again_and_output_that_outlives_the_command/start_retry.rs`),
with `T: Send + 'a` and `Start: RefusableAwaitingStart<T> + Send + 'a` bounds.

Tradeoffs:

- Each call allocates and pins a boxed future and erases its concrete type behind `dyn Future`.
- The helper now requires the output type `T: Send` and `Start: Send`,
  plus the explicit borrow
  lifetime `'a`;
  callers must be able to name the same `Send` and lifetime bounds.
- Runtime behaviour and retry scheduling are unchanged;
  the change only changes the future's
  representation and bounds.

### Explicit lifetime bounds in vendored `jni` 0.22.5

The Android native crate carried the patched source at `package/music-player/android-app/rust/vendor/jni-0.22.5/`,
with the complete difference from the published crate in
`package/music-player/android-app/rust/vendor/jni-0.22.5-lifetime-bounds.patch`
(adding the three bounds listed in `The jni 0.22.5 surface`),
and mapped crates.io `jni` to it with `[patch.crates-io]` in `package/music-player/android-app/rust/Cargo.toml`.
With the patch,
`mise run //package/music-player/android-app:lint:clippy` exited 0 for both ABIs on `nightly-2026-12-18`.

Removed on 2026-12-20:
`rust-lang/rust#167808` (commit `50ef560131c90bef7c03ca5b59908d5bea6a1cfb`,
merged 2026-12-18T15:50:29Z in rollup `#167810`) reverted `#166951`.
On `nightly-2026-12-19` (`rustc 1.103.0-nightly (f80689d74 2026-12-18)`),
published crates.io `jni` 0.22.5 compiles without the three explicit lifetime bounds,
so `package/music-player/android-app/rust/vendor/` and `[patch.crates-io]` were deleted.

Tradeoffs while the workaround stood:

- The repository carried a copy of `jni` 0.22.5 until the nightly revert landed;
  its daily update no longer moved `jni` while the patch table stood.
- The three bounds added no runtime requirement beyond the well-formedness of the reference types;
  the compiled code and JNI behavior stayed unchanged.

## What does not work

- **`-Znext-solver=no`.**
  The code still fails on `nightly-2026-12-18`;
  only the wording changes to
  `implementation of Start is not general enough` (shown in Verification).
  The regression is not
  specific to the default solver's diagnosis.
- **Adding `S: Send` alone to the unboxed async helper.**
  On `nightly-2026-12-18`,
  changing `retry<S: Start>` to `retry<S: Start + Send>` still gives `higher-ranked lifetime error` at the
  same `Box::pin` site.
  A trait bound on `S` does not replace the declared boxed future that cuts
  through the opaque RPITIT future.
- **Pinning the toolchain to `nightly-2026-12-17`.**
  That would compile the old helper,
  but it conflicts with the owner's recorded direction,
  "Rust nightly should always be latest" and
  "Move anyway,
  fix forward" in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1353-1355`.
  The project keeps the newer nightly and fixes the code forward.
- **Pinning `jni` back or waiting for a newer release.**
  `jni` 0.22.5 was already the latest release on 2026-12-18;
  pinning the toolchain back conflicts with the owner's recorded direction in `What does not work`,
  so the package mapped `jni` to the patched vendored copy on `nightly-2026-12-18`.
  The revert in `rust-lang/rust#167808` removed the need for the vendored copy on `nightly-2026-12-19`.
- **No compiler fix was prototyped.**
  A compiler change would touch the inferred-outlives code
  named in Root cause,
  and a prototype would require building a patched rustc.
  The auto-prototype step is not triggered here because constraint 4 of the upstream filing check fails (see
  `Upstream filing decision`);
  the consumer-side boxed-helper workaround is the verified change.

## Upstream filing decision

`.out-of-scope/` was checked before drafting:
none of its files exempts rust-lang/rust or rustc
from upstream filing.

### Duplicate search

Searches on 2026-12-18 through `gh search issues` and `gh api search/issues` over rust-lang/rust,
open and closed,
with terms drawn from the symptom and root cause:

- `"higher-ranked lifetime error"` created after 2026-12-16 returned no issue.
- `CoerceUnsized` created after 2026-12-16 returned #167752,
  an ICE about broken MIR in the next
  solver on a recursive async function with an outlives bound,
  which does not match this symptom.
- `RPITIT Send` created after 2026-12-16 returned rust-lang/rust#167796,
  `S does not live long enough: Send RPITIT that awaits another trait's RPITIT (regression in nightly-2026-12-18)`.
- Issue #167796 was read in full,
  including its body,
  comments and timeline.
  It was opened 2026-12-18T07:26:24Z,
  was open with no comments when checked,
  and carries `regression-from-stable-to-nightly`,
  `I-prioritize`,
  and `needs-triage`.
  Its reproduction is the direct RPITIT form;
  it lacks this Box `pin` reproduction,
  the source trace to PR #166951,
  and the verified boxed-helper workaround.
- Older related reports,
  #130113 (`Bogus "implementation of ..." is not general enough with RPITIT + async`)
  and #157339 (`higher-ranked-assumptions ... when proving Send for AFIT/RPITIT future constrained by HRTB`),
  were read:
  #130113 predates this regression and shows a different reproduction;
  #157339 requires the `-Zassumptions-on-binders` feature.
  Neither is this duplicate.

The result is a duplicate of #167796,
so no second issue is drafted.
The additive comment draft kept at the end of this section carries only the new material.

### Work in progress check

Searches on 2026-12-18:

- `gh pr list --repo rust-lang/rust --state all --search "implicit_infer.rs"` returned #166951 as
  merged and older PRs;
  no fix PR claimed #167796.
- `gh search prs --repo rust-lang/rust --state open --updated '>2026-12-17'` returned open PRs
  with no title naming #167796 or this outlives path.
- `gh api 'repos/rust-lang/rust/commits?path=compiler/rustc_hir_analysis/src/outlives/implicit_infer.rs&per_page=10'`
  returned PR #166951's commits `5d80d23aac` and `0448072d0c` from 2026-12-16,
  and older commits.
- `gh search issues --repo rust-lang/rust 167796` returned only #167796 itself.

No claimed or in-progress fix was found.

### Trust-system and intake check

The live repository at commit `781473635` was searched for a trust list or blocklist:
`VOUCHED`,
`.github/VOUCHED.toml`,
`.github/vouch.toml`,
and `.github/triagebot.toml` do not exist;
`triagebot.toml` exists and has no trust list;
code searches for `VOUCHED`,
`trust blocklist`,
and `AI-assisted` returned no matching file.
The filer should re-check the live repository on the day of posting.

`CONTRIBUTING.md:32-38` at commit `781473635`
([source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/CONTRIBUTING.md#L32-L38))
says:

```text
## LLM policy

We have a policy for how LLMs are allowed to be used in contributions to `rust-lang/rust`.
You can read it [on Forge][LLM policy].
```

The
[LLM usage policy](https://forge.rust-lang.org/policies/llm-usage.html#:~:text=Comments%20that%20are%20originally%20created%20by%20an%20LLM%20posted%20from%20a%20personal%20user%20account.)
lists under `Banned`:

```text
Comments that are originally created by an LLM posted from a personal user account.
```

and explains that quoted LLM content does not make a comment allowable when the comment cannot
stand on its own without it.
The regression template at
`.github/ISSUE_TEMPLATE/regression.md:11`
([source](https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/.github/ISSUE_TEMPLATE/regression.md?plain=1#L11))
says:

```text
Please do not post LLM generated text in issues. LLM text must be clearly quoted, and the issue must stand on its own even if the quote is removed.
```

`blank_issues_enabled: true` is set in `.github/ISSUE_TEMPLATE/config.yml`.
Automation observed on #167796:
rustbot added `regression-from-stable-to-nightly`,
`I-prioritize`,
and `needs-triage`;
`triagebot.toml` defines `regression-*` and `llm-assisted`
label patterns.
No auto-close or trust-list workflow was found.

### The 6-constraint upstream-filing check

1. **Is it really upstream's fault?**
   Yes.
   This is a compiler regression:
   identical source compiles on `nightly-2026-12-17` and on
   stable `1.100.1`,
   and the behavior change is traced to PR #166951 in the only bors rollup
   between these nightlies.
   It is behaviour,
   not wording or an architectural restriction.
2. **Can upstream fix it?**
   Yes.
   The change is in rustc's inferred-outlives computation for opaque and RPITIT types
   (`implicit_infer.rs:94-248`,
   `outlives/mod.rs:16-25`,
   `rustc_ty_utils/src/assoc.rs:277-283`);
   reverting or narrowing that change is within the compiler's existing architecture.
3. **Are they supporting this use case?**
   Yes.
   Awaiting a stable `impl Future + Send` from an async trait implementation and boxing an
   async future as `Pin<Box<dyn Future + Send + 'a>>` is supported Rust;
   issue #167796 reports the
   same regression from a published crate (`zarr-virtual`),
   and the code uses no unstable feature.
4. **Would the repo welcome our contribution?**
   No for an agent-authored filing or comment.
   `CONTRIBUTING.md:32-36` points to the Forge LLM
   policy,
   which bans comments originally created by an LLM posted from a personal user account,
   including issue bodies;
   the regression template repeats the ban.
   A human-written report whose
   content stands on its own would be welcome,
   but this environment cannot truthfully provide a
   fully human-authored filing.
   This constraint fails.
5. **Will they likely fix it?**
   Plausible.
   #167796 is labelled `I-prioritize` and `regression-from-stable-to-nightly`,
   and PR #166951's author is active in the touched code.
   No maintainer has declined or marked the
   behavior a non-goal,
   and no fix PR was found yet;
   absence of a decline is not a fail.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Not run.
   No compiler fix was prototyped;
   the 1-5 gate is not met because constraint 4 fails,
   so the skill's auto-prototype step is not triggered.
   A candidate location for a maintainer is
   the new opaque/RPITIT inferred-outlives loop in `implicit_infer.rs:94-248` and the new arms in
   `outlives/mod.rs:16-25`;
   this is untested and is not presented as a verified patch.

### Risk to the poster and decision

Filing a comment here would put the project owner's GitHub account in front of rust-lang/rust
maintainers.
The repository has no trust-list file found,
but its LLM policy bans posts originally
created by an LLM and asks that the text stand on its own;
a post judged low-effort or
policy-violating can be closed and can affect how maintainers view the poster.
Constraint 4 fails,
and the filing decision is the owner's,
not this agent's.
The decision is therefore:
**do not file and do not comment**.
The draft under `Additive comment draft on rust-lang/rust#167796 (do not file as-is)` is kept
only as a record;
it is **not fileable as-is**.

### Readiness check

1. Reproduction on maintained lines:
   `nightly-2026-12-18` fails,
   `nightly-2026-12-17` passes,
   stable `1.100.1` passes;
   beta was not installed and was not tested.
2. Prior art:
   PR #166951 body,
   files,
   commits and comments,
   plus issues #167796,
   #130113,
   #157339 and #167757 were read;
   `#166951` is named in Root cause.
3. Intake:
   regression template,
   `config.yml`,
   `pull_request_template.md`,
   `CONTRIBUTING.md` and the Forge LLM policy were read.
   The draft is an additive comment,
   not a new issue;
   no template fields are invented.
   The issue form's version fields are known from the harness output.
4. Automation:
   rustbot labels observed on #167796 and `triagebot.toml` relabel rules were checked;
   no trust list or auto-close workflow was found.
5. Day-of searches:
   duplicate,
   work-in-progress and trust-system queries named under
   `Duplicate search`,
   `Work in progress check`,
   and `Trust-system and intake check` were run on
   2026-12-18,
   and #167796 was open with no comments.
6. Draft reproduction:
   the harness in `Verification` was run with both compilers named by path
   and with `cargo check`;
   outputs are in `Verification`.
7. Public minimal repository with CI workflow:
   not created.
   Publishing anything or creating a
   repository is forbidden by this run's brief,
   and the owner has not given permission for a
   reproduction repository;
   this item is blocked.
8. Verdict:
   not ready to file,
   with the blocker being constraint 4 (the repository's LLM policy)
   and the owner's decision over any public posting.
   No filing is recommended.

### Additive comment draft on rust-lang/rust#167796 (do not file as-is)

~~~md
Additional reproduction and cause trace for the nightly-2026-12-18 regression:

A smaller Box::pin form also fails on rustc 1.102.0-nightly (781473635 2026-12-17) and passes on nightly-2026-12-17 (09a4ad6b6):

```rust
use std::future::Future;
use std::pin::Pin;

pub trait Start {
    fn start(&mut self) -> impl Future<Output = u8> + Send;
}

pub async fn retry<S: Start>(s: &mut S) -> u8 {
    s.start().await
}

pub struct Run<'a>(&'a ());

impl Start for Run<'_> {
    async fn start(&mut self) -> u8 {
        let _ = self.0;
        0
    }
}

pub async fn run(x: &()) -> u8 {
    let mut r = Run(x);
    retry(&mut r).await
}

pub trait Runner {
    fn go<'a>(&'a self) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>>;
}

pub struct App<'a>(&'a ());

impl Runner for App<'_> {
    fn go<'a>(&'a self) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>> {
        return Box::pin(async move { run(self.0).await });
    }
}
```

Error on 781473635:
`error: higher-ranked lifetime error` at `return Box::pin(async move { run(self.0).await });`
with `could not prove Pin<Box<{async block}>>: CoerceUnsized<Pin<Box<dyn Future<Output = u8> + Send>>>`.
With `-Znext-solver=no` it still fails as `implementation of Start is not general enough`.

The only bors merge between 09a4ad6b6 and 781473635 is rollup #167731. In that rollup, PR
#166951 (https://github.com/rust-lang/rust/pull/166951) adds inferred outlives computation for
opaque types and RPITITs:
- compiler/rustc_hir_analysis/src/outlives/mod.rs:16-25 adds `DefKind::OpaqueTy` and RPITIT
  delegation to the opaque and returns inferred outlives for them:
  https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_hir_analysis/src/outlives/mod.rs#L16-L25
- compiler/rustc_ty_utils/src/assoc.rs:283-285 previously set `inferred_outlives_of(&[])` for the
  synthesized RPITIT associated type at 09a4ad6b6:
  https://github.com/rust-lang/rust/blob/09a4ad6b65feb4e363c5625faf96a1e53db026b5/compiler/rustc_ty_utils/src/assoc.rs#L283-L285
  and that override is gone at 781473635:
  https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_ty_utils/src/assoc.rs#L277-L283
- compiler/rustc_hir_analysis/src/outlives/implicit_infer.rs:94-248 computes clauses from the
  parent's assumed well-formed types and stores those captured by the opaque:
  https://github.com/rust-lang/rust/blob/78147363537551730187a46a130ed2bc2b08a8bd/compiler/rustc_hir_analysis/src/outlives/implicit_infer.rs#L94-L248
PR #167521 in the same rollup is gated behind `-Zassumptions-on-binders=min_coroutines`
(default Disabled at compiler/rustc_session/src/options.rs:2515-2518), so it does not run here.

Verified workaround on both nightlies: box the helper future and declare it Send:

```rust
pub fn retry<'a, S: Start + Send + 'a>(
    s: &'a mut S,
) -> Pin<Box<dyn Future<Output = u8> + Send + 'a>> {
    return Box::pin(async move { s.start().await });
}
```

On 781473635, adding `S: Send` to the unboxed helper does not fix it.
~~~

## One line for each issue

- rust-lang/rust#167796:
  regression report for nightly-2026-12-18;
  `rust-lang/rust#167808` reverted `#166951` for `nightly-2026-12-19`,
  while `#167796` remains open awaiting a regression test;
  no owner decision or
  hold for it was found in `doc/decision`,
  `doc/handover/questions-for-the-owner.md`,
  or package READMEs;
  no upstream comment was posted.
