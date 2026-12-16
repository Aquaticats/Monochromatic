# Owner answers of 2026-12-11 on the Git wrapper and shadow packages

Recorded `2026-12-11T11:24:16-05:00` during the owner review of post-split Git wrapper and shadow package questions.

## ZFS sweep guest arm item 5 (`binary_zfs_sweep_guest_tests.rs`, Round 858)

The owner noted verbatim:
"This isn't actually a design decision because it doesn't impact the general experience of end users.
Make this decision on your own and note that."

Decision taken by the session:
adopt Option B,
keeping the configured plain checkout mounted at `/root/sweep-checkout` so plan step 19's private-propagation check passes,
and putting the unloaded-key encrypted dataset in the clone lineage so the guest arm preserves both shipped propagation enforcement and real `step=key-unavailable` coverage.
Reference record:
`package/git-policy/cli/doc/the-zfs-holder-scan-sweep-and-unmount-guest-children-take-spawn-owned-2026-12-10.md`.

Measured on `2026-12-11` by round 866:
ZFS refuses Option B's second half,
because a clone always takes its origin's encryption root,
`zfs clone -o encryption=on` is answered `'encryption' is readonly`,
`zfs change-key` on a clone is answered `Keys cannot be changed on clones.`,
and a mounted encrypted dataset's key cannot be unloaded,
so the key step is unreachable while the propagation step admits a run.
What item 5 proves instead,
and why the key step stays the crate's own control's,
is `package/git-policy/cli/doc/zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md`.

### Check the checkout mount before inspecting any clone

Recorded `2026-12-11T15:07:24-05:00`.
The owner chose to keep the mount check first.
The sweep checks the mount and its private propagation before reading clone properties.
An unloaded key prevents the encrypted checkout from mounting.
The sweep reports the mount problem and leaves the clone alone.
`doctor` can identify the missing key.
Reading clone keys first would inspect a clone before proving the checkout was mounted.

The guest test covers refusal without changes and attachment after the key is loaded again.
The separate key check keeps its direct test.
The decision settles the order.
It does not approve a release or a checkout migration.

## Crates.io publishing of the five lifted crates and alpha releases

The owner reaffirmed the standing release policy (`doc/planning/crates-io-footprint.md`,
answers of `2026-11-07T02:03:01-05:00`):
only `rc` and stable releases publish to crates.io,
and `-alpha.N` releases never publish to crates.io.
The Git wrapper has not been declared stable,
and there is no reason to declare it stable now,
so all five lifted crates (`disposable-test-folders`,
`dependent-version-bump-check`,
`fix-packages-after-copying-a-folder`,
`parallel-work-within-a-budget`,
`starting-and-watching-programs`) keep `publish = false`,
and no crates.io release is dispatched for alpha wrapper or shadow packages.

## Delivered orphaned owed index records (issue 6657)

The owner chose (`2026-12-11T11:24:16-05:00`) and confirmed the mechanism (`2026-12-11T11:27:44-05:00`):
settle automatically inside commit-service recovery and sweep (keeping `doctor` strictly read-only),
renaming to the settled name when `landed_commit` is an ancestor of the branch ref and the named index file is absent,
with repository config opt-out `keepOrphanedOwedIndexRecords: true` in `monochromatic-git-policy-cli.config.jsonc`.
Context:
when a checkout moves or a worktree disappears after its landing is already an ancestor of the branch ref and the named index file is absent,
leaving the owed index record forever produces permanent `doctor` noise;
settling inside the commit service preserves `SPEC.md`'s single-settler rule and `doctor`'s read-only invariant,
while the JSONC config opt-out keeps the behavior within the 2026-11-12 safety rule.

## `pnpm-shadow` shebang-less executable handling (issue 6759)

The owner chose (`2026-12-11T11:27:44-05:00`):
refuse with exit 126 (`Exec format error` / `ENOEXEC`) on both start paths,
and document it in `package/pnpm-shadow/cli/README.md`.
Both ordinary verbs (`exec` path,
avoiding implicit `/bin/sh` fallback) and lone `--version` or `--help` (`status` path) refuse an executable `pnpm` file lacking a `#!` header with status `126`.

## `pnpm-shadow` manifest-editing verbs (issue 6758 follow-up)

The owner chose (`2026-12-11T11:27:44-05:00`):
check catalog specifiers and warn on `pkg`,
`set-script`,
and `patch-commit`.
`pipeline` remains in `INSTALL_CLASS_VERBS` as merged in `44cb90bb7f`.

Note `2026-12-11T11:56:25-05:00`:
the round that implemented this put the three in a new `MANIFEST_EDITING_VERBS` beside `INSTALL_CLASS_VERBS`,
because that constant is documented as the verbs that resolve or change dependencies,
which these three do not;
`src/verb.rs` and `package/pnpm-shadow/cli/README.md` carry the lists.
That round also added pnpm's own alias `ss` for `set-script`,
as every list in that file carries the aliases `pnpm --help` names.
The alias is the round's pick and not the owner's,
and the owner's veto of it stands open.

## `mpm-shadow` asset-less latest GitHub releases (issue 6935)

The owner chose (`2026-12-11T11:27:44-05:00`):
fall back to the newest older non-prerelease GitHub release that carries assets for the requested platforms,
printing a warning naming the skipped asset-less release.
When `releases/latest` carries no assets (such as `watchexec v2.9.0` after its cancelled macOS job,
`doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`),
`mpm-shadow` scans recent non-draft non-prerelease releases until one provides matching platform assets,
and warns naming the skipped empty release.

## `mpm-shadow` Node.js `linux-x64-musl` publisher host (issue 6919)

The owner chose (`2026-12-11T11:27:44-05:00`):
use `nodejs.org/dist` exclusively for `linux-x64-musl`,
and `unofficial-builds.nodejs.org` for `linux-arm64-musl`.
Each platform resolves both its archive URL and its `SHASUMS256.txt` digest strictly from its designated publisher (`doc/troubleshooting/node-checksum-files-list-different-bytes-per-host.md`).

## `git-policy-cli` `sshd` hidden-process exemption during worktree removal

The owner chose (`2026-12-11T11:30:48-05:00`):
add `sshd` to `PROGRAMS_WHOSE_HIDDEN_PROCESSES_DO_NOT_KEEP_A_WORKTREE` beside `kscreenlocker_g`.
Worktree removal goes past an unreadable-cwd `sshd` process owned by the same account and names `sshd` in its notice.

## `cargo-shadow` catalog-root crate support (repository-wide commands and shim install step)

The owner chose (`2026-12-11T11:30:48-05:00`) both independent extensions:

- Include the catalog root (`.`) in `cargo-shadow install`,
  `cargo-shadow update`,
  and `cargo-shadow verify` when it holds `Cargo.toml` and `Cargo.lock`,
  and update `package/cargo-shadow/cli/README.md`.
- Enforce the catalog policy in the shim's install step for a crate at the catalog root (`.`),
  covering all four workspace and root layouts and removing the skip warning.

## `oxlint 1.97.0` `**/uses` symlink-walk upstream reproduction

The owner noted (`2026-12-11T11:30:48-05:00`):
do all non-public preparation automatically and ask separately for each individual public-facing action.
Creating the public reproduction repository is approved;
filing the upstream `oxlint` issue remains held pending explicit approval of that individual public-facing step.

## `AGENTS.md` `ASK` rule tightening

The owner approved (`2026-12-11T11:30:48-05:00`) tightening `ASK` in `AGENTS.md` so internal test or fixture choices with no end-user effect are decided and noted autonomously rather than queued as owner questions.

## Cargo lockfile timeouts and redirected streams at 2026-12-11T20:43:28-05:00

Codex recorded these answers from the question tool.
The implementation and verification record remains non-final.

### Read the base lockfile only when Git can answer

For issue 6555 the owner chose the existing unreadable-file behavior for both timeouts.
A timeout in `git show` or the follow-up `git ls-tree` means the base lockfile could not be read.
An ordinary Cargo invocation warns and runs with `--locked`.
The build can proceed without the comparison of release age and trust.
An explicit `cargo-shadow install --frozen-lockfile` or `cargo-shadow update` fails.

Only a confirmed absence at the base makes every version count as new in this comparison.
This avoids rejecting a build over unchanged versions when a slow read times out.
The answer leaves the time limit,
the route check and the handling of a missing base revision alone.
It settles the lockfile part of question 3 in
[the Git call proposal](../planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md).

### Keep the terminal attached during a search

For issue 6868 the owner kept the behavior introduced at `ad3b75f85d`.
In `rg pattern 2>messages` the tool runs as a child with standard output still on the terminal.
The shadow counts the redirected standard error through a pipe and caps it at 8 MiB.
With the redirection reversed the same rule applies to standard output.
This preserves terminal rendering and leaves terminal output unbounded.
It costs a child process and one copy through a pipe for the redirected stream.
Piping both streams would take the terminal from the program.
Running it directly when standard output is a terminal would leave the log unbounded.

### Explain the path search when pnpm is missing

For issue 6867 the owner kept two independent choices.
The message names the shadow's own executable and explains which entry to keep
and where to put the real `pnpm`.
That repeats an entry on each failure.
The diagnostic omits folders with no `pnpm` entry and says so.
It keeps the entries that can be repaired visible at the cost of a list shorter than `PATH`.
