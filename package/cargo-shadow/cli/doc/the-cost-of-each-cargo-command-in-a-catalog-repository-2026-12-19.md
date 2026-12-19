# What cargo-shadow adds to each cargo command in a catalog repository at 2026-12-19T03:38:25-05:00

Status:
unapproved and non-final.
This record reports what was measured and checked,
and the open limits.

## What was measured

The no-op build of the repository crate `package/xml-edit/core-rust`
(`cargo build --manifest-path package/xml-edit/core-rust/Cargo.toml` from the worktree root)
ran through the installed shadow before the change and through a release build of this branch after it,
interleaved with the real cargo and with a byte-identical copy of each shadow as a same-binary control.
The crate has no registry dependencies,
so every run used a disposable `CARGO_HOME`,
`CARGO_BUILD_BUILD_DIR` and `CARGO_TARGET_DIR` under the run's scratch folder,
with `CARGO_NET_OFFLINE=true`.
The installed shadow was `0.1.5-alpha.57`,
frozen as a launcher and executable copy because the shared toolchain `current` link changed while the work was done.
The real cargo was `.cache/chromapm-bin/cargo` (`nightly-2026-12-19`),
the same real cargo the shadow starts;
calling `rustup which cargo` here answered the older default `nightly-x86_64-unknown-linux-gnu`,
whose compiler made each alternating build dirty.
The after build was `package/cargo-shadow/cli/target/release/cargo-shadow`.

The arms were interleaved in rotating order.
Each run started the command from the worktree root,
and each arm's exit status was checked to be zero.
The measurement was made twice:

- Warm,
  with `CARGO_SHADOW_TRUST_BASE` pinned to the same commit for every run,
  so the stamp and remembered policy pass were current.
  Three warm-up runs per arm preceded twenty rounds.
- Natural,
  without `CARGO_SHADOW_TRUST_BASE`,
  so the trust base came from the repository's `origin/main` as usual.
  Two warm-up runs per arm preceded fifteen rounds.
  No run in this set printed a full-check line (`snapshotted` or `comparing lockfiles`).

Each ratio is the median of the per-round ratios,
with the minimum to maximum range in parentheses.

## Warm stamp, pinned base, before

- Before shadow:
  median 143.97 ms,
  range 68.77 to 255.37 ms.
- Real cargo:
  median 10.20 ms,
  range 9.59 to 11.97 ms.
- Same-binary control:
  median 149.92 ms,
  range 120.51 to 257.08 ms.
- Before shadow over real cargo:
  14.081 (6.985 to 25.774).
- Before shadow over control:
  0.998 (0.268 to 1.714).
- Control over real cargo:
  14.327 (10.964 to 26.111).

## Warm stamp, pinned base, after

- After shadow:
  median 22.81 ms,
  range 21.40 to 24.29 ms.
- Real cargo:
  median 9.57 ms,
  range 8.79 to 10.73 ms.
- Same-binary control:
  median 22.89 ms,
  range 21.25 to 25.39 ms.
- After shadow over real cargo:
  2.404 (2.143 to 2.578).
- After shadow over control:
  0.991 (0.902 to 1.123).
- Control over real cargo:
  2.341 (2.160 to 2.727).

## Natural base, before

- Before shadow:
  median 185.34 ms,
  range 163.87 to 283.64 ms.
- Real cargo:
  median 10.34 ms,
  range 9.27 to 33.55 ms.
- Same-binary control:
  median 187.51 ms,
  range 155.12 to 1135.16 ms.
- Before shadow over real cargo:
  17.846 (5.713 to 30.602).
- Before shadow over control:
  0.997 (0.156 to 1.730).
- Control over real cargo:
  17.692 (8.250 to 114.375).

## Natural base, after

- After shadow:
  median 23.18 ms,
  range 20.84 to 24.60 ms.
- Real cargo:
  median 10.01 ms,
  range 8.73 to 12.02 ms.
- Same-binary control:
  median 22.92 ms,
  range 20.80 to 25.30 ms.
- After shadow over real cargo:
  2.321 (2.047 to 2.650).
- After shadow over control:
  1.000 (0.909 to 1.113).
- Control over real cargo:
  2.324 (2.033 to 2.470).

## Splitting the shadow's time by step

An execution trace of the warm fast path on the installed shadow listed,
in order:

1. The launcher exec of the shadow binary:
   about 6 ms.
2. Entering the private Cargo namespace when `CARGO_SHADOW_PRIVATE_CARGO_STATE` is set:
   about 20 to 30 ms,
   split across `unshare` and `setpriv`.
3. One `git check-ignore --quiet -- package/xml-edit/core-rust` child,
   started by `prepare` through `is_git_ignored`:
   under the tracer it ran from 07.787 to about 08.08,
   about 300 ms,
   and the repository's Git wrapper spawned the real `/usr/bin/git` at 08.046.
   Without the tracer,
   a direct `git check-ignore` took 138 to 245 ms on this host.
4. The user's cargo started at 08.086.
   No cargo call was made by the install step:
   the stamp was fresh and the remembered policy pass existed.

The lock check itself on this fast path reads `rust-catalog.toml`,
hashes the recorded lockfile and manifest entries in `is_fresh`,
checks one `.ok` file in `.cache/cargo-shadow/verified/`,
and returns.
Its time is within a few milliseconds,
smaller than the launcher and private-namespace start.
The added time measured before is the Git wrapper's answer to the ignore guard,
not the stamp or lockfile comparison.

A fresh trust base took the full policy recheck instead.
Before the change,
the trace of that path showed the same check-ignore call,
then one control-group discovery and sweep (two `systemctl` questions),
a scoped `git var GIT_CONFIG_SYSTEM`,
a scoped `git show <base>:./package/xml-edit/core-rust/Cargo.lock`,
and a scoped `cargo metadata --locked --offline --format-version 1` to rewrite the stamp,
each scoped child launched through `systemd-run`.
On five fresh base commits each for the before and after binaries,
interleaved with the real cargo in the same rounds:

- Before shadow:
  median 602.60 ms (590.16 to 799.17),
  five of five full checks.
- After shadow:
  median 352.18 ms (227.70 to 438.84),
  four of five full checks.
- A second set on five further fresh commits,
  all ten runs full checks:
  before 586.50 ms (571.43 to 592.29),
  after 351.50 ms (339.84 to 371.69),
  real cargo 9.33 ms (8.91 to 12.83);
  before over real 62.892 (44.990 to 64.763),
  after over real 36.645 (27.405 to 40.735).

The after full check spends no check-ignore child and no stamp-rewriting `cargo metadata` child;
what remains is the scoped base lockfile read,
the journal and verification work,
and,
when the Git program changes,
its cached system-configuration question.

## What changed

- `prepare` asks Git whether a crate directory is ignored only when that crate's lockfile stamp is not fresh.
  The stamp already names the lockfile and every manifest;
  while those are unchanged,
  the crate's accepted status as a repository crate is reused.
  When the lockfile or a manifest changes,
  the stamp is stale and the guard runs before the full install step.
- `run_install_step` keeps the existing stamp instead of spending `cargo metadata` to rewrite it when the stamp was
  fresh and still matches the lockfile after the pass.
  A stale lockfile updated by the pass makes the stamp stale,
  so it is written as before.

## Choices and what each one gives up

- Chosen:
  reuse the fresh stamp (the lockfile and manifest identities and digests,
  paired with the remembered policy pass keyed by settings,
  mode and resolved base) to skip both the Git ignore guard and the stamp rewrite.
  It gives up noticing a change to Git's ignore rules for a crate whose lockfile and manifests are unchanged until one of those recorded files changes.
  That limit is recorded beside the existing `.cargo/config.toml` `[patch]` and unrecorded-manifest limits in the README's fast path section.
  Policy checks still run for every new base or changed settings.
- Not chosen:
  a separate ignore-verdict cache keyed only on the crate path.
  It would give up correctness when `.gitignore`,
  `.git/info/exclude`,
  the index or Git configuration changes.
- Not chosen:
  removing the ignore guard.
  A staged copy under an ignored directory would again be treated as a repository lockfile and have versions nobody added checked against the policy.
- Not chosen:
  keying the remembered policy pass on the lockfile,
  manifests and catalog alone without the base commit.
  That gives up the README guarantee that a base which moves is a different base.
- Not built:
  skipping the base lockfile read when the live lockfile has no registry versions.
  It would shorten the full recheck for dependency-free crates,
  and does not affect the per-command fast path this measurement is about.

## Limits and open work

- The measured crate is tiny and dependency-free,
  so the real cargo no-op baseline is about 10 ms and the ratios are larger than they would be for a no-op build of about 120 ms.
  The absolute added time fell from about 134 ms to about 13 ms on the warm fast path.
- All runs had `CARGO_SHADOW_PRIVATE_CARGO_STATE` set by the Pi run,
  so the after and before shadow arms both include the private namespace start.
- The full-check numbers include the run's system-manager stand-ins and the repository's Git wrapper on `PATH`;
  absolute times move with host load,
  which is why each ratio comes from interleaved arms in the same round.
- The measurement did not cover a lockfile stale at the start of the run.
  The install step's own tests cover a stale lockfile being updated,
  and the new guard test covers the stamp becoming stale when a manifest or lockfile changes.
