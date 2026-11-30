# The slot-state driver's round with its build inside, outside, and inside a bigger machine

Unapproved and non-final.
This folder is one measurement round's evidence, written by an agent.
The owner declares the work complete.

## What this round measured, and what it is not

The proposal `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`
asks what a guest round costs, in minutes on the clock,
with the wrapper's test binaries built inside the rented machine,
built in a container on this machine while the machine is created and prepared,
and built inside a bigger rented machine.
The owner's correction of 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built: not answered, and corrected")
said the earlier round "didn't even try allocating bigger machines on OVH"
and that the rule "implied penalizing non-concurrency".
Two consequences carry into this round, open to the owner's veto:
bigger machines are measured,
and every driver is measured at once rather than one driver at a time.

This round is one of eighteen that measured one driver each.
It measured the `slot-state-and-move-refusal` driver
(`package/git-policy/cli/e2e/slot-state-and-move-refusal-guest.ts`)
in three arms, each twice, in the brief's order:

- `inside-standing`:
  the driver's own steps on a `b3-8-flex` machine,
  the driver's own build of its one test target inside the guest at its own two jobs,
  then the driver's own arm;
- `outside-standing`:
  the same target built in a container on this machine while the machine was created and prepared,
  pushed in,
  and the arm started from the pushed binary at the path the container reported;
- `inside-b3-16-flex`:
  the same build inside a `b3-16-flex` machine at four jobs,
  which is the job count that size gives this build by the rule of the proposal's part
  "A larger size, building inside at more jobs".

One machine was alive at a time.
It is not a ranking of the routes and it recommends nothing:
a round that ranks the routes from every round's figures runs after this one.
It changed no source file — no driver, no `mvm`, no package.
Its own scripts are an experiment of this round and lived in its scratch folder;
every command is written out below so a reader can repeat an arm without them.

## The tree this round read

The worktree was made from `main` at `a0c3186926` (`2026-11-29T19:34:16-05:00`).
The driver it measured is blob `c674808f3e` of
`package/git-policy/cli/e2e/slot-state-and-move-refusal-guest.ts`,
and its build is blob `95bc6c7d71` of
`package/git-policy/cli/e2e/slot-state-guest-build.ts`.
`origin/main` was `ca5413de6c` when the round ended,
and each commit of this branch names the commit of its own branch it was made on.

## The driver as it stands, against the page's read of it

The proposal's part "A guest build's job count, and one set of guest steps"
and its list that begins "one line for each of the eighteen drivers"
read `main` at `9e13d87bbd`.
Against the file as it stands, three things hold and one differs.

They hold:

- the crate path is the page's,
  `/opt/git-policy-cli-slot-state` (`e2e/slot-state-guest-build.ts:23`, `CRATE_DIR`);
- the build words are the page's,
  `cargo build --release --test native_binary --locked --features test-only-switches -j 2`
  (`e2e/slot-state-guest-build.ts:102`),
  the driver's own two jobs and no cap besides;
- the arm's own command is the page's,
  `cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture
  --status-level all --filterset "test(zfs_slot_state_guest)"`
  (`e2e/slot-state-and-move-refusal-guest.ts:244`).

What differs is where those words live and what the arm must print.
The build moved out of the driver into `e2e/slot-state-guest-build.ts`,
whose header says the driver's arm reads the paths from there so neither file names one twice.
The driver now expects 21 marker lines (`:76`),
among them the pair
`REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands`
and `REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone`;
`package/git-policy/cli/e2e/README.md`, "The slot-state arm",
records the single line the older list held and that the arm's removal assertion changed in `b5fda7dced`.

The driver has no `--guest-image` flag —
its flags are the step word, `--name`, `--log-dir` and `--keep-guest` —
so the image is the recipe's own default for the backend,
the catalogue's `Ubuntu 24.04`
(`package/git-policy/cli/e2e/README.md`, "The backend a guest driver drives"),
and this round could not name another.

## What each arm's arm starts, and what stops a pushed binary from being started that way

The driver's own arm line is `cargo nextest run ...` (`:244`),
which is a compiler and nextest inside the guest:
the recipe's `prepare` installs Rust 1.100.0 and `cargo-nextest` 0.9.152 there,
and `cargo nextest run --release --test native_binary` builds whatever its target directory does not already hold,
at the fingerprints it computes.
So **as the driver stands, a binary built on another machine cannot be started by the arm's own command**:
nextest would rebuild that target in the guest,
the pushed file sitting under a target directory whose fingerprints name another compiler and another target
triple,
and the arm would carry the inside build anyway.
nextest's own answer for a build made elsewhere is `cargo nextest archive`,
which the proposal's part "The container build at more jobs" prices and this round did not run.

What the design does,
and what this round's outside arm ran,
is the test binary itself by the path the container's `cargo` reported:

```sh
# inside the guest, at the crate path the container built
/opt/git-policy-cli-slot-state/target/x86_64-unknown-linux-gnu/release/deps/native_binary-<hash> \
  --nocapture --test-threads=1 zfs_slot_state_guest
```

with the driver's own four variables and its own marker checks unchanged.
Two facts of this crate make that start work:

- the test binary names its wrapper at a path baked in at compile time
  (`env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`,
  `package/git-policy/cli/src/native/binary/binary_support_installed_name.rs:35`),
  so the wrapper the container built must sit where that text names it,
  which is why two artifacts are pushed and not one;
- `env!("CARGO_MANIFEST_DIR")` is the crate path,
  so the source tree must be at the same absolute path in the guest as in the container,
  which is the driver's own `/opt/git-policy-cli-slot-state`.

## What each route would keep and give up, run every day as the driver stands

**Inside on the size rounds name (`inside-standing`).**
Kept: nothing.
It is the driver as it stands:
one mise task, one size named in the environment (`MVM_OVH_FLAVOR=b3-8-flex`),
and the build inside the guest at the job count the driver's own file fixes.
Given up: the machine bills through the build,
which is the longest step after the preparation,
and a driver whose build outgrows its guest has to change its own job count or take a bigger size.

**Outside (`outside-standing`).**
Kept: a container image
(`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` here),
a build helper that knows each driver's crate path, target and features,
somewhere to keep the artifacts between the build and the push,
a slot that bounds how many such builds run at once,
a size named in the environment,
and a change to the driver:
its arm has to start the pushed binary instead of running `cargo nextest`,
and its build step has to stop building in the guest.
Given up: the guest's own compile is gone,
so a change to the crate's source reaches a guest only after a container build;
the artifacts sit under the container's target triple,
so anything that names `target/release/<binary>` has to name that directory instead;
and the route puts a compile on this machine,
which competes with whatever else this machine is doing
(each outside round's `container-facts.txt` records the load and free memory when its build ran).

**Inside on a bigger size (`inside-b3-16-flex`).**
Kept: nothing but the size named in the environment —
unless the job count is to change,
in which case it keeps a per-driver script or a change to the driver's file,
because a driver's build step fixes its job count and this arm ran the driver's own words with only the number
changed.
Given up: the bigger machine's hour,
and a preparation that runs on that machine's four vCPUs instead of two
(its own saving, not a cost).

## What was not measured, and why

- The driver's build at one job inside a guest of either size.
  The one-job peak is what the proposal's job-count rule divides the bigger size by;
  the derivation this round used instead is stated in the part on `inside-b3-16-flex` below.
- Any size between or above these two.
- The `cargo nextest archive` route.
- A guest that runs no compiler at all:
  the recipe's `prepare` installs Rust and `cargo-nextest` on every arm,
  and removing that is a change to the ZFS binding's recipe, another package's to make.
- The container image's own build:
  the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` stood in this account's `podman` store when
  this round first held a slot,
  so this round used it and built no image.
