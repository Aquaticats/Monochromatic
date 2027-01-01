# Item 5 of the ZFS sweep guest arm: the unloaded-key state the run can reach

Status:
unapproved and non-final.
Only the project owner declares completion.

What this records:
one round of issue 6474,
the three ZFS constructions that would keep the key step's coverage here,
why each of them is refused,
what item 5 proves instead,
and the one rented OVH guest that ran the arm and every other check.
It answers to the owner's decision,
which is `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
in its section `ZFS sweep guest arm item 5`.
It answers to one finding as well,
which is `the-zfs-holder-scan-sweep-and-unmount-guest-children-take-spawn-owned-2026-12-10.md`,
in its section `The sweep arm's item 5, and the two refusals that decide it`.

## The shape the decision asked for, and why three constructions are refused

The decision kept the configured checkout mounted at `/root/sweep-checkout`,
so plan step 19's private-propagation check passes,
and put the unloaded-key encrypted dataset in the clone lineage,
so the arm would keep real `step=key-unavailable` coverage.
The arm's origin check accepts one snapshot of the configured checkout,
and a clone's key comes from its origin,
so the checkout dataset carries the key the clone is made under.
Three constructions would build that state,
and the guest refused all three before any code moved:

```text
PROBE pool=created
PROBE ===== P1: a clone of a plain checkout snapshot inside an encrypted container
PROBE p1-clone-properties origin	probe866/step8/monochromatic-git-checkout@git-worktree-clone-origin-p1 encryption	off keystatus	- encryptionroot	- mountpoint	legacy setuid	off devices	off
PROBE p1-container-properties encryption	off
PROBE ===== P2: a clone asking for encryption=on from a plain snapshot
PROBE p2-said: cannot create 'probe866/step8/monochromatic-git-worktree-clone-datasets/p2': 'encryption' is readonly
PROBE p2-exists=absent
PROBE ===== P3: the configured checkout itself carries the key, and the clone's key is its own
PROBE p3-clone-properties origin	probe866/step8/monochromatic-git-checkout@git-worktree-clone-origin-p3 encryption	aes-256-gcm keystatus	available encryptionroot	probe866/step8/monochromatic-git-checkout mountpoint	legacy setuid	off devices	off canmount	on
PROBE p3-unloading-the-mounted-checkouts-key-said: Key unload error: 'probe866/step8/monochromatic-git-checkout' is busy.
PROBE ===== P4: change-key gives the clone a wrapping key of its own
PROBE p4-said: Key change error: Keys cannot be changed on clones.
PROBE p4-unload-said: Key unload error: Keys must be unloaded for encryption root of 'probe866/step8/monochromatic-git-worktree-clone-datasets/two' (probe866/step8/monochromatic-git-checkout).
```

Those answers are `keep/guest-raw/probe-constructions.log`.
Read in order,
the four answers say:

- a clone of a plain checkout snapshot is unencrypted,
  so it carries no key to unload,
  and its row reads `encryption off` and `keystatus -`;
- a clone cannot be made encrypted on its own,
  because it takes `encryption` from its origin,
  which ZFS answers with `'encryption' is readonly`;
- an encrypted checkout's clone inherits the checkout's encryption root,
  so its key is available exactly while the checkout's is;
- a clone cannot be given a key of its own,
  which ZFS answers with `Keys cannot be changed on clones.`,
  and its key cannot be unloaded apart from its origin's,
  which a mounted dataset cannot be,
  which ZFS answers with `is busy`.

So `step=key-unavailable` is unreachable while the propagation step admits a run,
because three facts hold at once:

- a run is admitted only where the configured checkout dataset is mounted,
- a mounted encrypted dataset's key cannot be unloaded,
- and no clone carries a key of its own.

The refusal is a property of the shipped order,
not of the arm's fixture.
The two refusals of 2026-12-10 are what such a run still answers:
`source refused` while the mount row stands,
and `point refused` once it is gone.

## What item 5 proves now

Item 5 runs against an encrypted checkout dataset of its own,
which is `git-policy-cli-store/step8-encrypted/monochromatic-git-checkout`,
mounted at `/root/sweep-encrypted-checkout`,
with a container beside it,
and a clone of the checkout's origin snapshot at the slot.
It builds the state a machine with an encrypted home is in before a key load:
the dataset stands,
its key does not,
and nothing is mounted at its path.
Then it measures these facts,
in this order:

- `zfs get keystatus` answers `unavailable` for that dataset;
- `zfs mount` of that dataset is refused,
  so nothing can stand at its path while the key is unloaded;
- one sweep refuses,
  its propagation line names that checkout,
  and that line says it changed nothing under it;
- the run's exit status is the handler's refused status,
  it prints no line about the clone,
  and the clone is not mounted;
- a key load and a mount put the checkout back,
  and the same sweep attaches the clone at the slot.

The key check itself stays covered where it is reachable.
The sweep's own control is the one in `sweep_clone_check_tests.rs`,
and it is called `an_unloaded_key_is_reported_apart_from_the_identity_checks`,
which drives `verify` with a clone whose keystatus is `unavailable`,
and which holds the refusal's step and its sentence.
The doctor's guest arm reads the same ZFS state from the report's side,
which is `binary_zfs_doctor_route_guest_tests.rs`'s `breaks_unloaded_key`.
The production checks are unchanged,
because this round touched no production file:
the arm's own test file,
the driver's marker list and the e2e README are the whole of its change,
and the sweep's order,
its refusals and its receipts stand as `SPEC.md` states them.

The driver's expected marker list names the line the arm now prints,
which is `SWEEP refusal item=5 step=checkout-propagation key=unloaded`,
in place of the `step=key-unavailable` line,
and the item-5 bullet of `e2e/README.md` says what the arm proves.

## The guest

One machine was rented through `mvm`'s OVHcloud backend,
and its name carries the round's own prefix.
Its toolchain log is `keep/guest-raw/toolchain.log`:

- `sw-zfs-1`,
  Ubuntu 24.04,
  booting kernel `6.8.0-136-generic`,
  with four vCPUs and 8000 MiB of memory;
- OpenZFS 2.4.4,
  which the arm's own compatibility line reports as module release text `2.4.4-1`;
- the repository's pinned toolchain,
  which is `nightly-2026-12-11`,
  with `rustc 1.102.0-nightly (e25a27c33 2026-12-10)`,
  `cargo 1.102.0-nightly (17f7fa48a 2026-12-05)`,
  `rustfmt 1.12.0-nightly (e25a27c333 2026-12-10)`,
  `clippy 0.1.102 (e25a27c333)`,
  and `cargo-nextest 0.9.152`.

Its creation took 81 s,
and its preparation took 1177 s.

## The build, and the baseline red

The arm was built in the guest from the pushed snapshot of this worktree,
with `CARGO_BUILD_JOBS=1`,
`cargo build --release --tests --locked`,
and `--features test-only-switches`,
which took 82 m 28 s.
It ran from `2026-12-11T17:07:59+00:00` to `2026-12-11T18:30:29+00:00`,
and its log is `keep/guest-raw/build.log`.
It ran against the tree as this round found it,
which is the state the finding of 2026-12-10 records,
and the arm's item 5 refused at its first assertion,
with the propagation refusal that finding names:

```text
thread 'zfs_sweep_guest::the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch' (165135) panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs:1329:13:
the sweep printed no line about git-policy-cli-store/step8-encrypted/monochromatic-git-worktree-clone-datasets/two: monochromatic-git-policy-cli zfs-root: the start-time ZFS compatibility gate is compatible: target x86_64, module release text 2.4.4-1, kernel type information 6101041 bytes (header 24), module type information 579806 bytes (header 24), so the loaded module's declared layout and request numbers match this build and raw requests may be made
checkout propagation: source refused: the mount table's row takes its bytes from `git-policy-cli-store/step8/monochromatic-git-checkout` and the checkout dataset is `git-policy-cli-store/step8-encrypted/monochromatic-git-checkout`. mount 4294969457 (table 356) of /root/sweep-checkout; the mounts beneath it were never read, and this run changed nothing under the checkout
```

That log is `keep/guest-raw/sweep-arm-baseline.log`.

## The arm, green, after this round's change

The changed file was installed into the guest's own tree,
the crate and its test target were rebuilt in 4 m 42 s,
and the arm ran again through the runner,
with the environment the driver's own script exports:

```text
        PASS [   0.014s] (1/2) monochromatic-git-policy-cli::native_binary zfs_sweep_guest::a_clones_line_is_found_by_its_whole_name_and_never_by_a_longer_name_that_holds_it
        PASS [ 450.119s] (2/2) monochromatic-git-policy-cli::native_binary zfs_sweep_guest::the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch
     Summary [ 450.147s] 2 tests run: 2 passed (1 slow), 1583 skipped
```

That log is `keep/guest-raw/sweep-arm.log`.
All 30 expected lines of `e2e/adoption-guest-arms/adoption-fixture.ts` were found,
which this round's own check read out of the fixture itself rather than from a copy,
and no line begins with `SKIP`.
Its record is `keep/guest-raw/markers.log`.
Item 5's own lines are these:

```text
SWEEP refusal item=5 step=checkout-propagation key=unloaded
SWEEP attached item=5 slot=two mount-row=374 365 0:50 / /root/sweep-encrypted-checkout/.claude/worktrees/two rw,nosuid,nodev,relatime - zfs git-policy-cli-store/step8-encrypted/monochromatic-git-worktree-clone-datasets/two rw,xattr,noacl,casesensitive
```

The refusal itself was measured by hand in the same guest,
by building that state and running the built wrapper through the installed name,
because the arm asserts the sentence's words instead of printing them:

```text
checkout propagation: point refused: the descriptor's mount is at / and the checkout is /root/sweep-encrypted-checkout. mount 4294967325 (table 28) of /root/sweep-encrypted-checkout; the mounts beneath it were never read, and this run changed nothing under the checkout
```

That run exited `2`,
which is the handler's refused status,
and `zfs get keystatus` of its checkout answered `unavailable`.
Its record is `keep/guest-raw/measure-item-5-refusal.log`.

## The runner's bound, and the guest-side profile

The repository's runner profile bounds every test in it,
with `slow-timeout = { period = "60s", terminate-after = 5 }`,
and it is `.config/nextest.toml`,
which is 300 s,
and the finding of 2026-12-10 measured this arm at 563.22 s on a guest of this size,
where the runner ended it with `TIMEOUT`.
This round therefore ran the arm through the same runner,
with a guest-side copy of that profile whose bound is 30 minutes,
which changes no file in the repository,
and the arm finished on its own inside that bound.
The copy is `keep/guest-scripts/sweep-nextest.toml`.
That run left the repository's bound unchanged.
The follow-up used the committed profile.

### The standard sweep command on 2026-12-11T15:36:36-05:00

Codex checked the arm on a disposable OVHcloud guest from commit `6edc4da9ce`.
This evidence is unapproved and non-final.
The guest ran Ubuntu on `6.8.0-136-generic` with OpenZFS `2.4.4-1`.
The ordinary `sweep` step built the `native_binary` target and its wrapper with the locked Rust nightly,
`nightly-2026-12-11`,
then ran the sweep through `cargo-nextest 0.9.152`.
No temporary profile was installed.

The release build ended successfully in 13 minutes 5 seconds on that guest.
The build now selects the target every arm runs.
Its two-hour ceiling covers the recorded cold builds that passed forty minutes.
The test profile gives the full sweep fifteen one-minute periods.
The five-period default still applies to other tests.
These are bounds on the test machines.
They change no wait in a person's `git worktree add`.

Nextest reported `2 tests run: 2 passed (1 slow), 1583 skipped`.
The test of whole clone names and the test of attachment and refusals both ran.
The latter finished in 260.881 seconds.
That sample fits the old test bound too.
The reason to change it is the recorded timeout and the longer successful runs.
Codex also matched all 30 distinct strings checked by the guest script against its full log,
including these lines in order.

```text
# guest-sweep.log from the adoption guest
SWEEP refusal item=5 step=checkout-propagation key=unloaded
SWEEP attached item=5 slot=two
```

The second line is the prefix before the mount row.
The arm checked that refusal left the clone and request alone before the key was loaded.
It then verified the mount after recovery.
The guest script wrote `DONE=0`.
The driver destroyed the guest and a separate listing found no machine with the run's prefix.
This run exercised the sweep on a file-backed test pool.
It did not qualify the workstation's kernel or run a migration.

### How to read the key finding on 2026-12-11T15:56:55-05:00

Codex ran the root gate and the public `doctor` command on an encrypted checkout in a disposable guest.
The checkout and its sibling container inherited a key from their common parent.
With the key unloaded,
`boot-reconcile` exited 2 before listing any clone.
Without the layout file the mounted-dataset search had no match.
With the file it reported `checkout propagation: point refused`.
The mount check comes first in both cases.

The uncovered checkout path had no Git repository.
Another repository on a non-ZFS filesystem skipped the ZFS report.
A Git repository on another mounted dataset in the same pool reached the report.
Without explicit names it could not find the layout.
With `cloneMounts.checkout`,
`cloneMounts.checkoutDataset` and `cloneMounts.parent` configured,
`doctor` identified the unavailable encryption root and the absent checkout mount separately.
After loading the key,
mounting the checkout and running the gate again,
the key,
checkout mount,
checkout record and readiness checks passed.
The [setup runbook](../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md)
gives the configuration and the property read for a machine with no other accessible repository.
This check covered startup with an empty container.
The sweep arm supplies the evidence for a real clone.
No workstation settings were changed.
The route remains unapproved.

## The other checks, on the guest

Each of these ran in the guest,
in the tree the arm ran from,
which is the tree this worktree holds byte for byte.
Its record is `keep/guest-raw/checks.log` and `keep/guest-raw/guards.log`:

- `cargo fmt --check` exits 0,
  with the repository's root `rustfmt.toml` pushed into the guest's tree,
  because the pushed snapshot holds only the crates a build reads;
- `cargo check --locked --offline --all-targets` exits 0,
  in 8 m 13 s;
- `cargo clippy --locked --offline --all-targets -- --deny warnings` exits 0,
  in 3 m 38 s;
- the `test_children_owned_tests` guard runs 4 tests and 4 pass;
- the `every_test_wait_is_bounded_tests` guard runs 20 tests and 20 pass.

## The linter on this machine

`monochromatic-lint` was asked for the files this round edited.
It answers one error,
which is `rust/file-order-in-folder` on `src/lib.rs`,
a file this round does not touch and which stood before its change.
No finding names a line this round added,
and the two records this round writes are clean under the same linter.
Its record is `keep/lint-after-all.jsonl`.

## What this round did not do

- The key step is not proved by a guest arm.
  No fixture reaches it while the propagation step admits a run,
  for the reasons above,
  so it stays the crate's control's and the doctor arm's.
  A run whose propagation step came after the keys would reach it,
  and that is a change to the shipped order rather than to an arm,
  so it is the owner's to decide and no part of this round,
  and the owner chose to retain the mount check first at `2026-12-11T15:07:24-05:00`.
  See [the recorded order](../../../../doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md).
- The original guest run used a temporary profile.
  The standard command now passes with the committed profile,
  as recorded in "The standard sweep command on 2026-12-11T15:36:36-05:00".
- The wait guard runs green here,
  and the finding the round of 2026-12-10 recorded in it is repaired in this tree.
- The linter's `src/lib.rs` error stood before this round,
  and it stands after it.

## The machine, and that nothing of this round is left

One machine was rented and one was destroyed,
and both acts name the round's own prefix `sw-`:

- `mise exec -- node e2e/mount-git-worktree-clone-datasets-guest.ts create`,
  with `--backend ovh --name sw-zfs-1`;
- the same driver's `destroy`,
  with the same words.

`mise exec -- mvm list --backend ovh` after the destroy reports two machines,
which are `fr-run-1` and `sk-run-1`,
and neither of them begins this round's prefix.
`mise exec -- mvm list --backend ovh --prefix sw-` answers that no VM begins it.
Both listings are `keep/listing-after-destroy.txt` and `keep/listing-of-the-round-prefix.txt`.
The round started no process and no `systemd-run` unit that outlives it,
and every guest command ran inside a `systemd-run --user --scope` of its own.
