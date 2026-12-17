# below 0.9.0 from crates.io differs from GitHub v0.11.0 during global installation

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/src/toolchain/install_cargo.rs` is now `package/chromapm/cli/src/toolchain/install_cargo.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/observe.rs` is now `package/chromapm/cli/src/toolchain/observe.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/observe/what_the_file_system_holds.rs` is now `package/chromapm/cli/src/toolchain/observe/what_the_file_system_holds.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

Note 2026-12-15T18:59:01-05:00:
the machine-global plan and lock this record names as `toolchain.plan.jsonc` and
`toolchain.lock.json` are now `chromapm.plan.jsonc` and `chromapm.lock.json`,
and the toolchain tasks are now `mise run chromapm:update:global`,
`mise run chromapm:list:global` and `mise run chromapm:install:global`
(renamed 2026-12-14 in `f6f0e0ef8b`);
the quoted plan lines and the commands recorded from past runs keep the names they had.

## Version selection at 2026-11-03T01:38:01-05:00

The requested installation uses the machine-global mpm toolchain.
After the crates.io attempt,
the user requested the GitHub version instead.
The final declaration selects GitHub release `v0.11.0`,
commit `6d62fc1f705385dfa71474e7c984b34c868ad089`.
Installation and interactive live-view verification passed.

The personal plan and generated lock stay in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/`.
No personal tool inventory is committed to this repository.

## Symptom

`mise run toolchain:update:global -- cargo:below` resolved `cargo:below@latest` to `0.9.0`.
The crates.io sparse-index response also ended at `0.9.0`,
with checksum `38e9f87936bc2fa6beb9519855fe343fa6e002b457b5e8b6e6e82ca68bc0ea61`.
GitHub's latest release API returned `v0.11.0` and an empty assets array.

With `BINSTALL_DISABLE_STRATEGIES=compile`,
cargo-binstall `1.26.2` reported:

```text
# cargo-binstall diagnostic, propagated by mpm-shadow
For crate below: Fallback to cargo-install is disabled
```

Allowing compilation under the default nightly reached an older dependency:

```text
# rustc diagnostic while compiling the crates.io below 0.9.0 dependency tree
error[E0635]: unknown feature `stdsimd`
  --> ahash-0.8.0/src/lib.rs:48:42
```

The stable-compiler retry was stopped when the user selected GitHub's release.
Its outcome is unknown.

## Root cause and scope

The crates.io request selects the registry's release,
not GitHub's latest tag.
The separately fetched registry index and GitHub release responses demonstrate the version difference.
Neither queried GitHub release (`v0.9.0` or `v0.11.0`) had binary assets.
The disabled compilation fallback therefore left the original installation unsuccessful.
No cause beyond the quoted compiler diagnostic is assigned to the nightly dependency failure.

The existing Git route is owned by `package/mpm-shadow/cli/src/toolchain/install_cargo.rs`.
Its `install_cargo_git` function passes the revision and package to Cargo:

```rust
// package/mpm-shadow/cli/src/toolchain/install_cargo.rs:117
let request: RunRequest = ctx.request("cargo", &["install", "--git", &url, "--rev", &revision, "--root", &install_text, &package]);
```

## Selected installation

The machine-global plan's `cargo:below` entry now uses:

```jsonc
// Machine-global toolchain.plan.jsonc, inside tools
"cargo:below": {
  "packageId": "below",
  "request": "git:https://github.com/facebookincubator/below@6d62fc1f705385dfa71474e7c984b34c868ad089",
  "route": "cargo-git",
  "bins": ["below"],
  "os": ["linux"]
}
```

The comment beside the declaration explains the release pin.
`mise run toolchain:update:global -- cargo:below` generated the lock.
The Git route compiles source because GitHub publishes no binary for this release;
it does not run cargo-binstall.
Future release upgrades require changing the selected commit.

## Verification

The initial `mise run toolchain:list:global` reported every existing tool in sync.
Both targeted updates retained all unrelated lock rows.
The GitHub build uses installed stable Rust `1.98.0`,
with `RUSTUP_TOOLCHAIN=stable` and `CARGO_BUILD_JOBS=2`.
Build limits are `CPUQuota=200%`,
`MemoryMax=8G`,
`TasksMax=256`,
and `IOWeight=10`.
Scratch files use a private directory under `${HOME}/temp/agent`.

The failing catalog consists of the disabled-fallback attempt,
the nightly compilation diagnostic,
and the clang and incomplete-install cases documented in this file.

The successful installation reported `1 installed, 61 unchanged, 0 failed`.
`mise run toolchain:list:global` then reported `62 tools in sync with toolchain.lock.json`.
Cargo's installation record identifies `below 0.11.0` and the selected GitHub commit.
`command -v below` resolves to the global toolchain's `exposure/below`,
and `below --help` succeeds.

The installed executable's `live --interval-s 1` ran in a terminal with a disposable configuration.
The header displayed `0.11.0`,
CPU measurements changed after the first sample,
and memory,
process,
and cgroup rows populated.
Sending `q` exited with status `0`.
The logs included an expected missing-history file in the empty disposable store
and `WARN bpf error channel disconnected`.
This verifies the live interface and ordinary sampling;
it does not verify eBPF exit statistics or recording as a privileged service.

## What does not work

- `cargo:below@latest` does not select GitHub `v0.11.0`.
- Disabling compilation does not install `below 0.9.0` on this machine.
- The stopped stable build proves no remedy for the nightly failure.

## Clang compatibility at 2026-11-03T01:45:58-05:00

The GitHub release's Rust dependencies compiled,
but its eBPF build failed with host clang `23.1.4`:

```text
# below v0.11.0 build-script diagnostic
exitstat.bpf.c:140:39: error: incompatible pointer types initializing 'const struct mm_struct___pre62 *'
exitstat.bpf.c:145:40: error: incompatible pointer types initializing 'const struct mm_struct___post62 *'
```

The complete diagnostics identify `-Wincompatible-pointer-types`.
Upstream issue `facebookincubator/below#8275` reports the same statements and diagnostic with clang `22`.
The issue comments point to pull request `8280`;
the repository's commit history contains the explicit-cast fix as `1fa6d036eb8fb9acd3a79c2eb393f1e2f5bd9448`.
That fix is absent from release commit `6d62fc1f705385dfa71474e7c984b34c868ad089`.
No upstream source was edited locally.

The [release source at lines 130 to 150][below-exitstat] contains the failing assignments:

```c
// below/src/bpf/exitstat.bpf.c:140 and :145, GitHub v0.11.0
const struct mm_struct___pre62 *mms = mm;
const struct mm_struct___post62 *mms = mm;
```

`agent-browser read` of the commit-pinned selection returned both quoted statements.

A direct compilation of the release's existing `exitstat.bpf.c`,
using the installed libbpf headers and the build script's BPF arguments,
still failed with `CCC_OVERRIDE_OPTIONS=+-std=gnu17`.
The same compilation passed with `CCC_OVERRIDE_OPTIONS=+-Wno-error=incompatible-pointer-types`.
The pointer diagnostics remained visible as warnings.
This is a compiler compatibility option scoped to the installation command;
the tradeoff is accepting these implicit conversions in the tagged release.

The resumed install uses:

```sh
# From the repository root, after preparing a private scratch directory under ${HOME}/temp/agent.
systemd-run --user --scope \
  --property=CPUQuota=200% --property=MemoryMax=8G \
  --property=TasksMax=256 --property=IOWeight=10 \
  env TMPDIR="${HOME}/temp/agent/below-install-jJBQNI" \
  CARGO_BUILD_JOBS=2 RUSTUP_TOOLCHAIN=stable \
  CCC_OVERRIDE_OPTIONS=+-Wno-error=incompatible-pointer-types \
  mise run chromapm:install:global -- --frozen-lockfile
```

## Failed-install directory at 2026-11-03T01:45:58-05:00

The first GitHub build left its destination with empty `.crates.toml` and `.crates2.json` files,
and no executable.
An immediate retry returned success with `62 unchanged`,
but also printed `toolchain install: unresolved bins: below`.
`command -v below` returned failure.

`package/mpm-shadow/cli/src/toolchain/observe.rs:220` sends the `CargoGit` route to directory observation.
The observation at lines `185` and `190` accepts a matching directory without checking the executable:

```rust
// package/mpm-shadow/cli/src/toolchain/observe.rs:185
if entry.path().is_dir() && !name.starts_with('.') {
    names.push(name);
}
```

```rust
// package/mpm-shadow/cli/src/toolchain/observe.rs:190
if names.contains(&tool.version) {
    return Some(tool.version.clone());
}
```

Both snippets are `version_directory_names` and `observe_version_directory`,
now in `package/mpm-shadow/cli/src/toolchain/observe/what_the_file_system_holds.rs`
(the split of `observe.rs` moved them on 2026-11-27;
the paths above are the record of where they were).

After listing the destination,
the incomplete directory was moved into the private scratch directory as `failed-git-root`.
The next installation launched Cargo again.
This recovery preserves the failed records;
it does not repair the toolchain's general incomplete-install detection.

## The row left the machine-wide plan at 2026-11-28T18:46:58-05:00

Written 2026-11-28T19:09:26-05:00.
The machine-wide toolchain plan was restored on 2026-11-28 from a copy of the old installation,
and its row for `below` did not install.
With cargo's Git fetch working,
the build script failed at the pinned revision with the diagnostic the section
"Clang compatibility at 2026-11-03T01:45:58-05:00" records:

```text
# below v0.11.0 build-script diagnostic, 2026-11-28
./src/bpf/exitstat.bpf.c:140:39: error: incompatible pointer types initializing 'const struct mm_struct___pre62 *' with an expression of type 'const struct mm_struct *' [-Wincompatible-pointer-types]
./src/bpf/exitstat.bpf.c:145:40: error: incompatible pointer types initializing 'const struct mm_struct___post62 *' with an expression of type 'const struct mm_struct *' [-Wincompatible-pointer-types]
```

The cause is that the toolchain tool applies nothing of the selected installation this record describes:
it sets no `CCC_OVERRIDE_OPTIONS` and builds with the toolchain the machine selects,
because a plan row has no place to state a build's environment or its toolchain.
The row's comment named both,
and a comment is all it was.

The newest upstream revision was tried in a scratch root,
with and without upstream's lock file,
and did not build either:
it failed in a dependency's generated bindings,
not in the eBPF sources.
The system's package repositories hold no `below`.

The owner typed "Remove `below`."
at about 2026-11-28T18:46-05:00,
and,
shown afterwards that the row's comment had recorded this build recipe,
chose "Stay removed (Recommended)" at about 2026-11-28T19:00-05:00.
The decision record is `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`.

The lines taken out of `~/.config/monochromatic-dev/toolchain/toolchain.plan.jsonc`,
kept here because the session's scratch expires:

```jsonc
// ~/.config/monochromatic-dev/toolchain/toolchain.plan.jsonc, removed 2026-11-28T18:46:58-05:00
    // GitHub v0.11.0, requested 2026-11-03; crates.io still publishes 0.9.0.
    // Pin the release commit because this release has no prebuilt assets.
    // Rebuild on clang 23: CCC_OVERRIDE_OPTIONS=+-Wno-error=incompatible-pointer-types.
    // Verified install uses RUSTUP_TOOLCHAIN=stable; see doc/troubleshooting/below-global-install.md.
    "cargo:below": {
      "packageId": "below",
      "request": "git:https://github.com/facebookincubator/below@6d62fc1f705385dfa71474e7c984b34c868ad089",
      "route": "cargo-git",
      "bins": ["below"],
      "os": ["linux"]
    },
```

To have `below` again,
the toolchain tool first needs a way for a row to state a build's environment and toolchain;
then the row goes back with the recipe as data.

## Upstream filing decision

- The clang incompatibility is already tracked and fixed in upstream source.
  The registry publication difference and the abandoned nightly build remain separate observations.
- No additional upstream fix is proposed.
- Source installation is the path documented by below's fetched README.
- Contribution-policy review is not needed for this local installation record.
- No claim about maintainer willingness is made.
- No upstream patch was prototyped because the matching explicit-cast fix already exists.

There is no upstream filing artifact or external message.

[below-exitstat]: https://github.com/facebookincubator/below/blob/6d62fc1f705385dfa71474e7c984b34c868ad089/below/src/bpf/exitstat.bpf.c#L130-L150
