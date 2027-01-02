# The guest fixture the live requests run in

A live request opens `/dev/zfs`,
and this repository's host pool `zpcachyos` must never be touched by a test.
Every live test in this crate therefore builds its own file-backed encrypted pool inside a throwaway `mvm` guest,
and the guest is disposable:
the recipe creates it,
prepares it,
runs the suites and destroys it.

The plan names this recipe in
[`doc/planning/cli-git-zfs-worktree-implementation-plan.md`](../../../../doc/planning/cli-git-zfs-worktree-implementation-plan.md),
step 2 ("The reproducible guest fixture,
as an `mvm` recipe"),
and the measurements it repeats are in
[`doc/planning/cli-git-zfs-measurements-owed-before-acceptance.md`](../../../../doc/planning/cli-git-zfs-measurements-owed-before-acceptance.md).

## Running it

```sh
# package/zfs/request-to-openzfs-kernel-device: run from anywhere in the repository
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- all --backend ovh
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- create --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- prepare --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- run --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- record --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- destroy --backend ovh --name my-guest
# the step 3 arm (the wrapper's eight ZFS controls), on a guest `create` and `prepare` left ready:
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- wrapper --backend ovh --name my-guest
# the same arm on a machine this one call makes, prepares and destroys, so the name must be free:
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- arm --backend ovh --name another-guest
# the step 4 attach arm, on the same guest:
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-attach-pool --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-attach-arm --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-gate-arm --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-gate-version-arm --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-gate-change-arm --backend ovh --name my-guest
# the step 16 snapshot-batch arm, on the same guest:
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-batch-pool --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-batch-arm --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-batch-teardown --backend ovh --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-batch-record --backend ovh --name my-guest
```

The step 7 arm of `doc/planning/cli-git-zfs-worktree-implementation-plan.md`
(the intent property,
the receipts and the readiness record) has no step here:
dispatch `.github/workflows/git-wrapper-zfs-worktree-tests.yml` with `suite-only=mount_protocol_arm_tests`,
and its share makes the encrypted pool,
starts a real `zfs-zed` with one test zedlet and runs the tests.

- `create` makes the guest with `mvm`,
  on the backend this run names (see "The backend the guest is made on"),
  and refuses a name `mvm list` already reports,
  so a run never takes over a guest another run holds.
  A create that the bound kills,
  and one that fails after its provider was asked for a machine,
  both destroy that machine by the name the run asked for,
  on the same backend,
  and read the listing until it no longer shows the name
  (see "A create that fails leaves no machine").
- `prepare` checks the guest runs the plan's kernel release,
  stops and masks the image's unattended-upgrade services and timers,
  waits for the `dpkg` lock they may still hold,
  installs only missing packages and the guest's Ubuntu headers package only where its archive carries one,
  builds the running release's kernel headers from kernel.org's tarball when the guest has no Ubuntu headers or the kernel exposes no BTF,
  makes a read-only module directory writable with a tmpfs,
  gives OpenZFS configure an empty `Module.symvers` and the `fs/block_dev.c` link kernel 6.18 moved to `block/bdev.c`,
  builds OpenZFS 2.4.4 from the release tarball (with `KBUILD_MODPOST_WARN=1` on the kernel.org path),
  copies the kernel's own BTF into the kernel build directory where the kernel exposes it,
  loads that module (see "`prepare` in a guest that is already prepared"),
  gives `/dev/zfs` mode `0666` for the delegated account,
  creates the two BTF files the layout check reads where the kernel exposes no BTF,
  and uses the mvm dev-tools image's Rust and `cargo-nextest` when its manifest names the recipe's releases,
  otherwise installs them.
  Its downloads are checked against the sha256 in this
  recipe (`zfs-2.4.4.tar.gz` against OpenZFS's signed `sha256.asc`,
  `rustup-init` against the digest of the rustup release the recipe pins,
  and the kernel.org tarball against the release's digest in `sha256sums.asc`).
  `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test.unit` runs its stand-in check,
  `e2e/prepare-the-ubuntu-guest.check.ts`,
  which covers matching,
  other-release and absent markers
  and both root and account builds.
- `prepare-zfs` performs the same OpenZFS preparation for an already built executable.
  It skips the Rust installation and the template checks for Cargo and nextest.
  The workflow's joined lost-event and mount-protocol shares prepare their fresh runner themselves;
  use `prepare-zfs` for a guest you run by hand,
  and for the `zfs-add-*` arms run with `--add-tests-build-dir`.
  Use `prepare` when the guest will build a crate.
- `run` pushes the crate,
  builds it inside the guest,
  runs the live suites as root,
  then hands the tree to the guest's `ubuntu` account and runs the delegated arms as
  that account.
  Each suite must pass.
  It must print no skip line from a live arm,
  and a `MEASUREMENT` line only a live arm writes,
  so a run whose arms skipped fails instead of reporting a green suite.
  The root suite excludes the delegated arms and the account suite runs only them,
  each as the account the arm needs.
- `wrapper` runs the step 3 arm of the plan
  ([`doc/planning/cli-git-zfs-worktree-implementation-plan.md`](../../../../doc/planning/cli-git-zfs-worktree-implementation-plan.md),
  step 3):
  it pushes the wrapper's packages and builds their tests inside the guest,
  makes a pool of its own,
  runs the wrapper's ZFS clone controls and its disk measurement,
  runs H1 gate 7,
  destroys that pool,
  and pulls the logs back.
  `arm` runs `create`,
  `prepare` and `wrapper` in order.
- `record` writes the versions and teardown state to the log directory and pulls the suite logs.
- `destroy` requests deletion by name and records the backend listing.
  Check that this is your guest before running it.
- `all` creates and prepares the guest,
  runs the binding suites and records their logs.
  A failed suite still gets a recording attempt.
  A failed recording cannot replace the original failure.

Both `arm` and `all` release the guest after a successful creation even if a later step fails.
An occupied name or unreadable listing stops both commands before deletion.
The creation step handles its own partial request.
If the provider refuses cleanup,
the error names the retained guest.
The [ownership check][guest-claim] uses a private backend.
`--keep-guest` leaves the created guest running for inspection until you destroy it.
`--log-dir <dir>` moves the logs (default `target/e2e-logs` under this package),
and `--crate <dir>` names the crate to push.

Nothing runs as root on this host,
and the host's `/dev/zfs` is never opened by a test:
the fixture variables are set only inside the guest,
and each live test also refuses to run unless the machine's hostname is the guest's.

## The backend the guest is made on

The recipe takes its backend from one place,
`e2e/guest-backend.ts`,
which reads what `mvm` itself reads:
`--backend`,
then the `MVM_BACKEND` environment variable.
A run that names neither is refused there,
before any step reaches a guest:
`no backend named: the guest recipe drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those`.
The owner decided on 2026-11-28 that a guest starts only when its backend is named
([the record](../../../../doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md#the-guest-recipe-refuses-to-start-when-no-backend-is-named-refuse-to-start-recommended)),
so neither a local guest nor a rented machine can start by omission.

No task of this package names a backend:
the `e2e` task's command is the recipe alone,
so the run's own word decides and nothing decides for it.
Pants hands the run's own environment to that command,
so the variable a run exports reaches the recipe,
and the recipe's own command line wins over it.
Both runs below therefore make one machine on OVHcloud,
which is where this project's guests run since 2026-11-28:

```sh
# package/zfs/request-to-openzfs-kernel-device: the word in the environment, reaching the recipe through the task
MVM_BACKEND=ovh pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- create --name my-guest
# package/zfs/request-to-openzfs-kernel-device: the same machine, named on the recipe's own command line
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- create --backend ovh --name my-guest
```

A step whose subject is a reboot or a power cut is not among the examples:
those steps refuse on `ovh` (the paragraph below names them),
and the local guest they would need is one no round makes since 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`).

`mvm` itself now refuses a command that names no backend,
by the same rule and nearly the same words as this recipe:
`no backend named: mvm drives beam, beam-container, gcloud, gcloud-run, hetzner, libvirt, auto, ovh, podman, and MVM_BACKEND or --backend must name one of those`.
This recipe's own check reads `mvm`'s resolver out of `package/mvm/cli/src/backend/registry.ts`
and holds that it declares no default kind of its own
and refuses the run this recipe refuses.
The owner's answer named this recipe;
extending it to the command itself was the coordinating session's pick,
taken with the owner's veto open
(`src/backend/registry.ts`,
`resolveBackendKind`).

The module holds what each backend answers for the facts a guest step meets:

- the guest's hostname,
  which is the name the run gave on `libvirt`
  and `mvm-<name>` on `ovh`,
  `beam` and `gcloud`
  (`OVHcloud turns an instance name into its hostname`);
  `auto` reads the concrete provider `mvm` recorded for the machine and answers the name the run gave for a
  libvirt machine and `mvm-<name>` for a cloud machine;
- what runs a command as root,
  which is nothing on `libvirt`,
  whose guest agent is root,
  and `sudo --non-interactive --` on `ovh`,
  `gcloud` and `auto`,
  whose commands run over SSH or through a provider as the image's account;
- where `mvm push` puts a file and where the guest reads it,
  which is the guest's `/mnt/shared` share on `libvirt`
  and the account's home (`~`) on `ovh`;
- whether a step may reboot the guest or cut its power,
  which `ovh`,
  `gcloud` and `auto` cannot do at all:
  `mvm` never stops,
  pauses,
  shelves or resumes an instance on them.

Each backend names the image a run that says nothing is made from:
`libvirt` takes `mvm`'s own Ubuntu 26.04 template,
`ovh` takes the catalogue's `Ubuntu 24.04`,
the release the recipe was first written for,
and `gcloud` and `auto` take the Ubuntu image `mvm` defaults to for the provider they land on
(Google Cloud's `ubuntu-2604-lts-amd64` family for the cloud step),
the release GitHub's machines run the suite on
(the record's `defaultGuestImage`,
read by a driver's `create` with no change of its own).
`--guest-image <name>` names an image in a cloud backend's own catalogue,
which `prepare` still installs and builds against;
`--image <template>` is the libvirt custom template,
which `prepare` only asserts;
`--vcpus <count>` and `--memory <gib>` are the two floors `mvm create` takes,
forwarded for a backend that has no named catalogue size.
`zfs-add-suite` keeps those two words for its guests;
its archive machine takes its own measured size,
`ARCHIVE_MACHINE_VCPUS` and `ARCHIVE_MACHINE_MEMORY_GIB` in
[`building-the-add-tests-on-a-rented-machine.ts`](building-the-add-tests-on-a-rented-machine.ts),
chosen from two measured builds of the archive part with one waiting agent at 5 USD an hour
(the measurement is beside the constant).
`--delete-after <duration>` is forwarded to `mvm create`,
which has Google Cloud delete the machine after that time and refuses it on other providers.
`zfs-add-suite` gives each of its guests at Google Cloud such an end by itself,
the sum of the bounds of the steps that guest runs,
so a run that is killed leaves no machine standing.
`--kernel-release <release>` names the kernel the prepared guest must boot,
and defaults to the release the guest answers with,
printed before anything is built against it.

The steps whose subject is a reboot or a power cut refuse on a backend without that,
by name,
before the run creates anything:
`zfs-add`,
`zfs-add-boot-*` and `zfs-add-power-*`.

The folder the host's files land in is `/mnt/shared` on every backend:
`mvm create` mounts a libvirt guest's share there,
and a backend that mounts none has the folder made once,
as root,
owned by the account every `scp` and `ssh` runs as
(`makesThePushedFolder`).
Every push goes into it and every pulled log comes out of it,
so a step's scripts are the same on every backend.

A run on `ovh` costs money by the second until the machine is deleted,
so the round that makes one lists the project before the create,
makes one machine at a time,
destroys it by its name (never `--all`,
which deletes other rounds' machines),
and ends with a listing that shows none of its own.
The recipe's `destroy` step does the first half of that;
the listing is the round's.

The first runs of this kind,
2026-11-28,
made `b3-16` in `BHS5` from the image `Ubuntu 24.04`
(the size `mvm`'s own README names as an example of a larger flavour;
the guest's own processor count and memory were not read before it was destroyed) (the recipe's own run,
and then a wrapper driver's through its Pants target with `MVM_BACKEND=ovh`,
which the task passed on then and passes on now:
the tasks named `libvirt` for one round of that branch and name none since,
so a run of one on OVHcloud names `MVM_BACKEND=ovh` in the environment the task's command inherits
or `--backend ovh` on the recipe's or the driver's own command line),
prepared one (kernel `6.8.0-136-generic`,
OpenZFS 2.4.4 built in the guest),
ran the step 4 attach arm on the first (6 passed,
teardown clean) and a wrapper driver's guest arm on the second,
and destroyed each by its name.
Its timings and what it refused first are in `package/git-policy/cli/e2e/README.md`,
"The recipe's first OVHcloud run".
The run is unapproved and non-final.

[guest-claim]: ../../../../doc/troubleshooting/zfs-guest-arm-requests-deletion-after-refusing-a-name.md

## A create that fails leaves no machine

A create asks a provider for a whole machine,
and OVHcloud bills one until it is deleted,
so the project's standing bounds say each machine is deleted by the run that made it
([`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`](../../../../doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md),
"A standing yes for billed runs").
`mvm`'s own create deletes what it made when it fails,
but a create this recipe kills never reaches that code.
One did:
an `mvm create` of a `b3-8-flex` machine in the round of 2026-11-28 outlasted the 120 s bound that every host
command used to share,
the step ended in `spawnSync mvm ETIMEDOUT`,
and the machine the provider had already been asked for stood until that round destroyed it by hand
(issue 6701;
the error text is
[`gb-r1-create-killed-by-the-recipe-bound.txt`](../../../../doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-r1-create-killed-by-the-recipe-bound.txt)).

The create now runs under a bound of its own,
`CREATE_BOUNDS.createMs` in [`create-the-machine-step.ts`](create-the-machine-step.ts),
300 s and three times the slowest create this repository recorded:
88,129 ms on `ovh` for a `b3-8-flex` machine
([`gb-i2-inside-lock-steps.txt`](../../../../doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-i2-inside-lock-steps.txt)),
then 83,028 ms,
81,493 ms,
75 s,
68 s,
64,016 ms,
and 9,825 ms on `libvirt`.
What it rests on,
and what a bound half as long and twice as long would have done on those creates,
is in that constant's own comment.
The 120 s every other host command gets is unchanged.

Every way a create can fail after it started now ends in a removal:
the bound killing it,
the command exiting non-zero,
and the folder a cloud guest's pushed files land in failing once the machine exists.
The removal asks `mvm destroy` for the name the run asked for,
on the backend the run resolved,
and then reads the listing again every three seconds until it no longer shows that name,
for at most a minute (`CREATE_BOUNDS.listingMs` between the first read and the last):
each read is one host command under the bound those get,
so a listing that is merely slow is read rather than killed by the removal's own budget.
The step still ends in the create's own failure,
which now also says what became of the machine:
that `mvm` destroyed it and no listing shows it;
that no listing shows it though the destroy did not exit 0,
with the warning that a request the provider had not listed yet can appear later
and the command that reads the listing;
that a listing could not be read,
so whether the machine is there is unknown,
with the same command;
or exactly which name is left on which backend,
in which state the listing gave it,
and the one command that removes it.

A name the recipe cannot vouch for is refused before any command is started,
because the word `--all` would make the removal ask `mvm --backend ovh destroy --all`,
which deletes every machine that `mvm` owns on that backend
(`package/mvm/cli/src/index-parsers-cmds.ts`,
`destroyAllParser`).

A machine a provider is still building can refuse a delete it would take a minute later.
The removal asks for the destroy once and reads the listing for a minute,
because a second ask would need a state a listing alone does not prove,
and it names the command rather than guessing at the provider's build time.
What a real provider answers a delete of a building instance is not measured,
so the refusal the stand-in gives there says in itself that it is made up.

[`create-the-machine-step.check.ts`](create-the-machine-step.check.ts) and
[`what-a-failed-create-leaves.check.ts`](what-a-failed-create-leaves.check.ts)
hold the step and its removal on this host without a guest,
against [`fixture.stand-in-mvm.ts`](fixture.stand-in-mvm.ts),
once per state a create can end in:
a create its bound kills,
one that fails after the provider took it,
one whose folder step failed,
one that never asked for a machine,
a destroy a provider refuses while the machine is building,
a name a listing already holds,
a name that reads as an option,
a machine the provider lets go two reads later,
a listing that cannot be read,
and a create that works.
[`running-the-create-step.ts`](running-the-create-step.ts) writes each run's controls and drives the step,
with a `PATH` that holds the stand-in and the `node` its shebang needs and nothing else,
so a missing stand-in fails instead of reaching a real `mvm`.
`pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test.tooling` runs it with the other host-side checks,
and `pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:oxlint.paths -- <files>` lints the TypeScript beside this
crate by path.

## The home a check's subject is given

Issue 6716 records six folders named `stand-in-…` under the account's real mvm store,
`~/.local/share/mvm/vms`,
each holding one empty `shared` folder,
listed on 2026-11-29,
and dated between 14:10 and 20:14 on 2026-11-27.

The folder is `mvm`'s own,
not this recipe's:
`DATA_DIR` is `homedir()/.local/share/mvm`,
and `VMS_DIR` is its `vms` folder (`package/mvm/cli/src/config.ts`).
`mvm create` makes a machine's folder,
then the folder its share is mounted from (`package/mvm/cli/src/create.ts`,
`mkdir(vmDir)` and `mkdir(sharedDir)`).
`mvm push` makes that share folder too (`package/mvm/cli/src/file-transfer.ts`,
`mkdir(sharedDir)`).
A cloud backend makes its managed keypair under the same data directory (`package/mvm/cli/src/backend/ovh/ssh-key.ts`,
`mkdir(ovhDataDir())`).
This recipe's own code reaches none of those folders by itself:
`createTheMachine` runs `mvm`,
so a subject started with the account's home makes the account's store,
and a subject handed a home of its own makes the same folders there.

So every check of this folder hands its subject a home of the check's own,
through one module rather than a copy of the setting in each file:
[`fixture.the-home-a-check-writes-under.ts`](fixture.the-home-a-check-writes-under.ts).
`useTheHomeACheckWritesUnder` makes a folder under `target/check-homes/`,
or adopts the folder a run names in `CHECK_HOME`,
and points the process's `HOME`,
its four `XDG_` folders and its `TMPDIR` at folders inside it.
It also takes `DBUS_SESSION_BUS_ADDRESS` out of the environment:
a fixture's own home and runtime folder do not keep a program off the session bus of this machine,
so a subject that kept the address would ask this machine's user manager for a unit,
in the account's own session.
The recipe's steps reach `mvm` through `spawnSync` with no `env` of their own (`host-commands.ts`),
so the environment is handed over twice:
once to the process itself (`pointTheSubjectAtIt`),
which every subject inherits,
and once as a record the two module-step checks spread into the `sh` they start.

The helper removes the folder a check made for itself when the process ends with status 0,
keeps it after a red run for a reader,
and never removes a folder `CHECK_HOME` names.
At the start of a check it removes older folders of dead processes in the same place,
only for names this fixture writes (`<name>-<number>`) and never through a link.
It gives folders of its own tree their owner's write permission first,
and a failed removal prints one line without changing a green status.
The single checks with a place of their own use `useACheckFolder` from the same module.
[`the-check-fixture-removes-its-folders.check.ts`](the-check-fixture-removes-its-folders.check.ts)
holds these controls against a temporary target of its own.

[`the-home-a-check-writes-under.check.ts`](the-home-a-check-writes-under.check.ts)
holds the behaviour rather than the text.
Its first arm runs the recipe's own create step on `libvirt`,
against the stand-in `mvm` that records what a local create makes,
with a home standing in for the account's own.
It holds that the machine's folder and its `shared` folder appear under it,
which is the reading every later arm rests on:
a reading that never saw a write could not make it.
Its second arm points the same subject at the home the helper hands it.
It holds that the machine appears there,
and that nothing appeared under the home the check was started with.
Its third part runs every check of the package's `test:tooling` task,
each as a child with a home of its own and a `CHECK_HOME` folder of its own.
It holds that each ends 0,
makes no machine under the home it was started with,
and adopts the folder it was handed.
That part reads the task's own list,
so a check added to the task is covered without this file naming it.
It also reads the `test:gate-image` chain and holds that `test:tooling` builds no gate image,
that `test:gate-image` builds it and runs the gate image check,
and that the two tasks share no check.

What the reading is worth is measured,
not asserted.
This is that check,
run with a home of its own and with the helper call taken out of it:

```sh
# package/zfs/request-to-openzfs-kernel-device
HOME=<a folder of its own> node e2e/what-a-failed-create-leaves.check.ts
```

It leaves `vms/guest-a/shared` under that folder.
The same command with the call in place leaves nothing there,
and makes that folder under `target/check-homes/what-a-failed-create-leaves-<pid>/home/` instead.
Run that way the control fails,
with a claim that names the check and the folder it was handed.
It names the folder rather than the machine store for one reason:
every scenario of that check ends in a create its bound kills,
and in a removal that takes the machine it recorded,
so the machine's folder is gone by the time the check's run ends.
A check that kept the account's home is caught by the folder it never made.

The six folders in the account's home are left for the owner,
as issue 6716 asks.
Five of the six names are the word `stand-in-`,
a dash,
plus the file name of a guest driver:

- `start-probe-guest.ts`
- `settling-command-guest.ts`
- `removal-lineage-proof-guest.ts`
- `mount-git-worktree-clone-datasets-guest.ts`
- `zfs-step-22-measurements-guest.ts`

Each of those drivers was a TypeScript file in `package/git-policy/cli/e2e/` at that time;
their work is in Rust programs now,
the tasks `//package/git-policy/cli:e2e.start-probe`,
`//package/git-policy/cli:e2e.settling-command`,
`//package/git-policy/cli:e2e.removal-lineage-proof`,
`//package/git-policy/cli:e2e.mount-git-worktree-clone-datasets` and
`//package/git-policy/cli:e2e.zfs-step-22-measurements`,
and the driver sources are `package/git-policy/cli.e2e/src/bin/check_guest_start_probe.rs`,
`package/git-policy/cli.e2e/src/bin/check_guest_settling.rs`,
`package/git-policy/cli.e2e/src/bin/check_guest_removal_lineage.rs`,
`package/git-policy/cli.e2e/src/bin/check_guest_adoption.rs` and
`package/git-policy/cli.e2e/src/bin/measure_guest_zfs_step_22.rs`.
The sixth is `stand-in-failing-build`,
which names no file of that folder.
No check of this package names a machine after any of them,
and the word `stand-in` appears in no `BUILD` file of this repository but this one,
in a comment.
So the round that made them drove those drivers,
whose host side of a guest's shared folder was a join on `homedir()`
(`shared_file` in `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_host_shared_log.rs`).
That rests on the names,
on the seven-byte logs each `shared` folder holds,
and on those drivers' own code;
the round's script went with its scratch.
This folder's own suite writes nothing under a home it is given,
which is measured.
So the inference is about those drivers and their rounds,
not about this folder,
and it is recorded here because this is where the issue was filed against.

What was done and checked is above.
What is open is the six folders in the owner's home,
and the drivers of `package/git-policy/cli/e2e` that made them.

## `prepare` in a guest that is already prepared

`prepare` ends 0 in a guest it has already prepared,
and in a prepared guest whose arms have since made pools,
and it says so:
it removes nothing and inserts nothing,
so an imported pool and its mounts keep running.

It reads whether each module is loaded from its own `/sys/module` directory,
and the version each loaded one publishes from `/sys/module/zfs/version` and `/sys/module/spl/version`,
and
which one this recipe built from the version the installed file states
(`modinfo --field version /lib/modules/$(uname -r)/extra/zfs.ko`).
The same two readings are taken for `spl`.
Those readings leave four states:

- the built module is loaded:
  it says the guest already runs it,
  and changes nothing;
- nothing is loaded,
  as in a fresh guest:
  it inserts the built modules;
- another module is loaded and can be removed:
  it removes it,
  `zfs` first and then `spl`,
  inserts the built ones,
  and prints each removal;
- another module is loaded and will not go:
  it refuses,
  naming the version loaded,
  the version built and the file it came from,
  `modprobe`'s own words,
  the kernel's reference count,
  the ZFS datasets the kernel lists as mounted,
  the pools it lists as imported,
  and the two ways out:
  unmount those datasets and export or destroy those pools and run `prepare` again,
  or reboot the guest and run it again.

A mounted dataset is what holds the module.
With one dataset mounted the kernel counted one reference to `zfs`;
with a pool imported and nothing mounted it counted none,
and `modprobe --remove zfs` took the module out.
So the refusal reads the mount table at `/proc/self/mountinfo` and the pool listing at
`/proc/spl/kstat/zfs` from the kernel's own `/proc`,
and names both.

The version string is the whole identity,
so a module this recipe built from the tarball and then rebuilt reads as already there,
which is what a repeat `prepare` needs,
while a module of another release,
such as the distribution's `2.2.2`,
never does.
Every removal and every insert is checked,
so a module that would not go ends the step in those words instead of an `insmod` that meets a module already there
(issue 6638).

The module-changing gate arms check the module the recipe built.
The worktree add pool and tests follow the module choice made by `prepare`.
Pass the same `--image` to `prepare`,
`zfs-add-pool` and `zfs-add-arm` to use the package installed by the template.
Without `--image` these steps check the module built inside the guest.

`pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test.tooling` holds that step's
shell on the host without a guest,
against stand-in trees and stand-in `modinfo`,
`modprobe` and `insmod`,
and holds the template guest's step below the same way;
a guest run is what shows the real kernel answering.
[`doc/prepare-in-a-prepared-guest-2026-11-27.md`](../doc/prepare-in-a-prepared-guest-2026-11-27.md) records those runs,
with each exit and the lines each step printed.

## `prepare` in a guest made from the step 23 template

The [step 23 template][fixed-name] boots with its own hostname and has no `cloud-init`.
After checking the new guest's identity,
set its hostname and `/etc/hostname` inside the guest to the name passed to `create`.
Otherwise the hostname check stops `prepare` before it writes the first line of its log.

The wrapper build also needs `rustup` to select the compiler from the repository lock.
The template used for the [worktree checks][worktree-run] had Cargo and nextest but no `rustup`.
In that disposable guest Codex copied the host's `rustup` through the share to `/root/.cargo/bin`
and pointed the `cargo` and `rustc` links there at it.
The template image itself stayed unchanged.
Without the manager the build exited 127 with `rustup: command not found`.

[fixed-name]: ../../../../doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md
[worktree-run]: ../../../git-policy/cli/doc/checking-interrupted-zfs-adds-on-a-real-guest-2026-12-20.md

`prepare --image <template> --kernel-release <release>` runs `prepareFromTemplate`,
which loads the module the template installs and says which one it loaded,
then checks the template's userspace,
its module type information,
the release tree and the tools.
The load is the step in `e2e/load-the-template-module-step.ts`,
a smaller step than the built module's,
because the template builds nothing:
it installs `linux-cachyos-zfs`,
whose module files are zstd-compressed in `/lib/modules/$(uname -r)/extramodules/`,
so `modprobe zfs` is the route that loads them,
`insmod` cannot load those files at all,
and there is no `extra/zfs.ko` to compare against and nothing to remove.

It keeps `modprobe`'s own words and its status,
reads the version the file this template installs states
(`modinfo --field version zfs`,
and the file's own path from `modinfo --field filename zfs`),
and compares the loaded module with that file and with the OpenZFS release this recipe pins,
for both module files.
It reads before it loads,
so a file that cannot be read,
or that carries another release,
is refused with nothing loaded.
Those readings leave five states:

- the guest already runs the module the template installs:
  it says so and loads,
  removes and inserts nothing;
- nothing is loaded,
  as in a guest whose module was taken out:
  `modprobe zfs` loads it,
  and the step says which module it loaded and where it came from;
- the load fails:
  it refuses,
  naming `modprobe`'s own words,
  what is loaded now,
  the file the template installs and the release this recipe pins,
  and what to check before running the step again;
  a `modprobe` that exits 0 and loads nothing is refused the same way,
  because the version read after it would fail with no reason;
- the installed file states another release than the one this recipe pins,
  in either of the two files:
  it refuses before anything is loaded,
  naming both releases and the file;
- a module is loaded that is not the one the file states:
  it refuses,
  naming the version loaded,
  the version the file states,
  the release this recipe pins,
  and the two ways out:
  reboot the guest,
  which loads what the template ships,
  or take the other module out with `modprobe --remove`
  when nothing holds it,
  and run the step again.

A `modinfo` that cannot read the file is a refusal too,
so a template whose module files are gone ends in words rather than in a bare status,
and nothing is loaded.
A refusal after a `modprobe` that failed says what the guest is left running,
because the kernel may have loaded `spl` before refusing `zfs`.
The step removes nothing,
so a guest it refuses keeps whatever the template or an earlier step loaded,
and each refusal names what the guest is left running.
[`doc/prepare-in-a-prepared-guest-2026-11-27.md`](../doc/prepare-in-a-prepared-guest-2026-11-27.md)
records the guest runs,
issue 6644's own,
with the kernel release and the module release the template answered.

## What the guest carries

The guest is Ubuntu 26.04 LTS from `mvm`'s cached cloud image,
whose kernel is the image's own `linux-generic` release.
`prepare` reads that release from the guest,
prints it and builds against it,
so each run's log says which kernel it measured.
The design's measurements ran on `6.8.0-147-generic`,
and the recipe refused any other release until 2026-12-23.
Since then mvm bakes its Ubuntu image again whenever a pinned tool moves,
and each bake takes the kernel Ubuntu ships that day.
Only a prepared template (`--image`) still has to boot the release it was made for.

- OpenZFS userspace and module:
  `2.4.4`,
  built from `zfs-2.4.4.tar.gz` against Ubuntu's headers where the guest's archive carries them,
  or against kernel.org's source of the running release where it carries none or the kernel exposes no BTF.
  Both report `2.4.4-1`,
  the release the design pins.
- Git:
  Ubuntu's packaged Git.
  The measurements used `2.43.0`.
- `pahole`:
  Ubuntu's `dwarves`,
  for the layout comparison.
- Module BTF:
  Ubuntu's headers ship no `vmlinux`,
  and 6.8's `scripts/Makefile.modfinal` runs `pahole -J --btf_base vmlinux $@` for an
  out-of-tree module whenever `CONFIG_DEBUG_INFO_BTF_MODULES` is set (Ubuntu's is).
  Where the kernel exposes `/sys/kernel/btf/vmlinux`,
  `prepare` copies that file into the kernel build directory before the build,
  so the module carries `.BTF` and the kernel exposes it at `/sys/kernel/btf/zfs`.
  Where it exposes no BTF,
  as Beam's image of 2026-12-18 did not,
  `prepare` builds the module with DWARF,
  encodes its type information with `pahole --btf_encode_detached` against an empty 33-byte base,
  mounts a tmpfs over `/sys/kernel`,
  and writes the empty base and the encoded module at `/sys/kernel/btf/vmlinux` and `/sys/kernel/btf/zfs`.
  Those files are what the layout comparison reads,
  the same files and command the design's ABI gate names.
  Beam's image runs no udev daemon while the module loads,
  so `/dev/zfs` kept the kernel's mode `0600` and the delegated account could not open it;
  `prepare` sets the mode `0666` the OpenZFS udev rule sets.
  `doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`
  records the Beam measurements.
- `strace`:
  Ubuntu's `strace`,
  for the plan's later arms.
- Rust and `cargo-nextest`:
  the mvm dev-tools image's shared Rust toolchain at `/opt/mvm-dev-tools/rustup` and
  `cargo-nextest` when `/opt/mvm-dev-tools/manifest` is intact and names `rust=1.100.0`
  and `cargo-nextest=0.9.152`,
  with nothing downloaded or installed into the image folder.
  Each account keeps its own Cargo folder and links the shared toolchain into its `.cargo/bin`;
  the root build uses the shared Rust home and the delegated account suite uses the
  shared Rust home when the account has no `.rustup` folder.
  Otherwise the guest falls back to installing the pinned Rust `1.100.0` through the
  pinned `rustup` release and the published `cargo-nextest 0.9.152` Linux executable.
  The guest reuses an existing executable.
  If it is missing,
  the installer verifies the release archive in `/root` against the pinned SHA-256.
  A missing or corrupt archive triggers a download from the same upstream release.
  A checksum mismatch on that download stops setup before extraction.
  The installer stages the extracted file before moving it into `/root/.cargo/bin`.
  A single `zfs prepare: dev tools:` line records what the marker showed,
  what was used from the image and what was installed.
  `versions.log` records what a run actually used.
  The apt packages float with the image,
  which `versions.log` records too.

The crate is **built inside the guest**,
not on this host and pushed:
the host's glibc is newer than Ubuntu 24.04's,
so a host-built binary would not start there,
and building in the guest keeps the test binary matched to the guest's libc without a cross toolchain.

## The fixture variables

The guest tests use these fixture variables.
Check the running module and its matching release tree before choosing the release for a custom guest.

- `MONOCHROMATIC_ZFS_FIXTURE_GUEST`:
  the guest's hostname.
  A run on another machine panics with the reason;
  with the variable unset,
  a live test prints a `SKIP` line naming itself and the variable and returns.
- `MONOCHROMATIC_ZFS_FIXTURE_SBIN`:
  `/opt/openzfs-2.4.4/sbin`,
  the userspace the tests use to build their fixtures.
- `MONOCHROMATIC_ZFS_FIXTURE_ROOT`:
  `/home/zfs-step-2-fixture`,
  the directory each pool's image and mountpoints live under.
- `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT`:
  `ubuntu`,
  the account the delegated arms run
  as.
- `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT_POOL`:
  `zfsstep2-account`,
  the pool the root run prepares for the delegated arms.
- `MONOCHROMATIC_ZFS_FIXTURE_SOURCE`:
  `/root/zfs-2.4.4`,
  the unpacked release whose headers carry the request numbers.
- `MONOCHROMATIC_ZFS_FIXTURE_MODULE_RELEASE` selects the expected module.
  The default is `2.4.4-1`.
  For a guest with the `2.4.5-1` module and matching source,
  set this variable to `2.4.5-1` and `MONOCHROMATIC_ZFS_FIXTURE_SOURCE` to the unpacked `2.4.5` tree.
  The device tests compare the kernel version file and source metadata before changing a pool.
  User-space tools alone cannot identify the running module.

The live tests are `#[ignore]`d with a reason naming this recipe,
so a gate run on the host reports each one as skipped.
Running them with `--run-ignored` on a host does not reach the device either:
with `MONOCHROMATIC_ZFS_FIXTURE_GUEST` unset they print `SKIP <test>: ...` and return.
Inside the guest the variable is set,
and then a live arm that cannot reach its fixture,
or a delegated arm that is not running as the guest's account,
panics with the reason instead of returning:
a returning test is a passing test,
which would hide a live assertion that never ran.

## The pools and what each arm proves

Each root-side test creates a pool named `zfsstep2-<arm>` under the fixture root and destroys it when it ends,
however it ends.
A pool is a 1 GiB image with `encryption=aes-256-gcm`,
`keyformat=raw` and a key file in the pool's folder,
`recordsize=32K`,
`compression=zstd-3`,
a mounted `home` dataset,
a mounted `checkout` dataset,
and an unmounted clone parent with `mountpoint=legacy` and `canmount=off`,
which is the measurements' fixture.

- `zfsstep2-layout`:
  every field of `zfs_cmd`,
  `dmu_objset_stats`,
  `zinject_record`,
  `zfs_share`,
  `zfs_stat` and `drr_begin` at the offset and size the running module's own type information reports,
  and every request number against the release header.
- `zfsstep2-cursor` and `zfsstep2-snapshots`:
  the child and snapshot listings follow the kernel's cursor and end with `Ok(None)`.
- `zfsstep2-properties`:
  property values and their sources match `zfs get`.
- `zfsstep2-snapshot`:
  one `ZFS_IOC_SNAPSHOT` request creates a snapshot of the checkout and one of
  a clone with a creation-time user property;
  the reply decodes with no per-name failure,
  each snapshot's GUID matches `zfs get`,
  and the property reads back with the snapshot as its source.
- `zfsstep2-grants`:
  `GET_FSACL` reports the design's grants,
  and nothing else under the account's local and descendent delegation keys.
- `zfsstep2-resize`:
  a property list past 256 KiB is reported as too big and read
  after one growth.
- `zfsstep2-create-props` and `zfsstep2-refused-props`:
  a creation-time user property is accepted and reads back;
  a real user property whose value is at the kernel's `ZAP_MAXVALUELEN` is refused with `E2BIG` and creates nothing.
- `zfsstep2-set-prop`:
  `SET_PROP` after creation sets the user property.
- `zfsstep2-replacement`:
  a head destroy removes the clone and the name can be reused with a new GUID.
- `zfsstep2-key`:
  a clone succeeds with the pool's key unloaded and `keystatus` reads `UNAVAILABLE`.
- `zfsstep2-mixed-batch` and `zfsstep2-own-batch`:
  a set with a dependent clone refuses with `EEXIST` and one per-name error;
  an own-snapshot set destroys both in one request and the checkout's GUIDs stay.
- `zfsstep2-promoted-batch`:
  the same two sets on a clone promoted before them,
  so the dataset whose own snapshots the batch destroys also holds the checkout's transferred history,
  which must survive.
- `zfsstep2-promote`,
  `zfsstep2-promote-conflict` and `zfsstep2-promote-plain`:
  promotion moves the older history without changing GUIDs,
  the reverse restores it,
  a name conflict names the snapshot,
  and a non-clone is refused.
- `zfsstep2-account`:
  the delegated account reads,
  destroys its own snapshots on a promoted clone and on an unpromoted one,
  is refused the dependent set on both,
  snapshots the checkout with the design's local `snapshot` grant and removes that snapshot,
  clones the checkout with a creation-time user property,
  sets a property on its clone
  and not the parent,
  and replaces a clone name with a new identity.
  Root prepares one clone of the checkout's `@origin` and promotes it before the grants are set;
  every other arm clones the checkout's later snapshot,
  which the promotion leaves in place,
  so no other arm depends on the moved history.

## The step 3 arm: the wrapper's ZFS clone controls

`wrapper` answers the question the plan's step 3 leaves to the guest:
does rung 2 of the cheap-worktree ladder serve one ZFS dataset,
and does every cross-dataset add end in Git's own checkout?

It needs the guest `prepare` made
(Rust,
`cargo-nextest`,
OpenZFS 2.4.4 and the kernel BTF),
and it pushes the wrapper crate's packages,
whose manifests name `../../` paths,
so the repository root is what `--wrapper-repository` names (default:
the one this recipe lives in).
The wrapper's tests are **built inside the guest** for the same reason the binding crate's are:
the host's glibc is newer than Ubuntu 24.04's.

The pool is `zfsstep3` under `/home/zfs-step-3-fixture`,
built the way the measurements' fixture was:
1 GiB,
`aes-256-gcm`,
a raw key,
`recordsize=32K`,
`compression=zstd-3`.
Its datasets are `checkout` (the wrapper's fixture root),
`second` (another dataset under the same key),
`diffkey` (an encryption root of its own,
so under another key),
and an empty snapshot `checkout@step-3-clone` for the controls that need a mounted clone.
The controls read these variables,
which only this step sets:

- `CLI_GIT_TEST_ROOT`:
 the `checkout` dataset under the fixture root,
 the fixture root the binary controls make their own directories in.
- `CLI_GIT_ZFS_FIXTURE_GUEST`:
 the guest's hostname.
  A ZFS arm changes datasets,
  so `binary_support_zfs_controls.rs` refuses to run anywhere else,
  and prints `ZFS CONTROL NOT RUN` there instead.
- `CLI_GIT_ZFS_TOOL_DIRECTORY`:
 `/opt/openzfs-2.4.4/sbin`,
  the `zfs` and `zpool` the controls make the clone and read the counters with.
- `CLI_GIT_ZFS_SECOND_DATASET`,
 `CLI_GIT_ZFS_DIFFERENT_KEY_DATASET`,
  `CLI_GIT_ZFS_CLONE_SNAPSHOT`:
 the second dataset's directory,
  the other key's,
  and the snapshot a mounted clone is made from.
- `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1`:
 this guest has no btrfs root,
 and no btrfs control runs in this step.
- `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED` is **left unset**,
 so `zfs_a_real_mount_answers_with_its_kind` (a library control) really runs here.

The arms run **one at a time** (`--test-threads 1`):
the pool's block-clone counters count the whole pool,
and the arm that proves the clone rung ends where cloning cannot happen turns
the kernel's one block-cloning switch off for its own length.

### What the arms read

ZFS answers `FIEMAP` with no physical extent
(`filefrag` reports `FIBMAP/FIEMAP unsupported` on a ZFS file),
so the btrfs controls' shared-extent reading has no ZFS form.
The readings are the pool's own,
after `zpool sync` has committed the arm's transaction group:

- `bcloneused`:
 the space the pool's cloned blocks take.
  It grows when an arm shares blocks,
  and a byte copy never adds to it.
- `bclonesaved` and `bcloneratio`:
 the bytes a clone saved and the pool's own ratio of the two.
- `allocated`:
 what the pool holds in all,
  which is how an arm that wrote its own bytes shows it spent space.

The measurement (`binary_worktree_clone_zfs_measurement_tests.rs`) runs Git's
checkout and the wrapper's add over the same tree,
alternating them for two rounds,
and prints:

```text
MEASUREMENT zfs clone saved 22979072 bytes of 34719432 in 2456 files over 2 alternating rounds (Git's checkout used +29997056 bytes, the clone rung used +7017984 bytes and counted +11663872 cloned bytes; pool bcloneused 11663872, bclonesaved 23327744, bcloneratio 3.00x)
```

That run of 2026-11-20 measured the tree as this crate's own `src`:
2,456 files
and 34,719,432 bytes,
written by Git's checkout at 29,997,056 pool bytes and by the clone rung at 7,017,984,
so a clean same-dataset add of that tree saved about 22.98 MB of pool space against Git's checkout.

### H1 gate 7

`step3GateSeven` runs the gate the plan's "Descriptor safety and mount authority" quotes:

- the permitted host mount of the clone is the control,
  because a refusal alone proves nothing;
- a confined user namespace (`unshare --user --map-root-user --mount`) is asked to
  attach the same clone with no flags and with `-o ro`,
 `-o rw`,
 `-o zfsutil` and `-o ro,zfsutil`;
  every attempt is refused with `unable to open the dataset`,
  although OpenZFS declares `FS_USERNS_MOUNT` (the log counts the declaration in the release tree the guest built);
- four late-mount arms start a confined consumer before the clone is mounted and
  read whether it sees the clone's marker:
  shared and private propagation,
  each with and without a read-only `rbind` of the fixture root.
  What they measured on 2026-11-20:
  shared without the bind `VISIBLE`,
 private without it `HIDDEN`,
  shared with the bind `VISIBLE`,
 private with the bind `HIDDEN`.
  So a read-only parent bind hides a mount made afterwards only under a private checkout;
  the design proposal's "Confined callers" says it "can hide" one,
 which holds
  for the private arm.
- the same-dataset reflink fallback runs **inside** that confined consumer:
  the wrapper is started as the guest's account in a user namespace,
 and the pool must count cloned bytes over that add.

`kernel.apparmor_restrict_unprivileged_userns` is 1 on this image,
which would make a confined consumer's mount attempt fail for the wrong reason (AppArmor refusing the user namespace),
so the arms write 0 to it,
print it before and during,
and say so in the log.
The file is the kernel's and the guest is thrown away with its pool.

### What the arm's logs are

`step3-pool.log`,
`step3-suite.log`,
`step3-gate-7.log`,
`step3-wrapper-build.log`,
`step3-teardown.log` and `step3-versions.log` land in the log directory.
The suite log is the whole nextest run rather than the tail the step prints,
and `step3-teardown.log` shows the pool gone and the datasets gone,
and names the pool's `pool.img` file,
which `zpool destroy` leaves behind in the guest's fixture root and which goes with the guest.

## The step 4 attach arm

`zfs-attach-arm` runs step 4's guest arms of the wrapper's descriptor attach
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 4,
"VM measurements") in a guest this recipe prepared:
the clone mounted at the slot the walk held,
item 7's setuid control on that mount's enforced flags,
item 2's refusals with an account-owned parent and slot,
the rename that lands an attach beside its slot and its descriptor rollback,
a mount made beside the held slot that the post-attach check's first proof refuses,
and the decoy control of H1 gate 1.
The check's first proof reads the mount at the held target's name beneath the held parent
(a fresh `openat2` beneath that descriptor),
never the held target's own descriptor,
which keeps naming the mount it was opened on.
`zfs-attach-pool` makes the arm's own pool and fixtures alone,
so a run that only needs them does not repeat the build.

The arm's pool is `zfsstep4`:
a 1 GiB encrypted image at `/home/zfs-step-4-attach-fixture`,
a `checkout` dataset the tests' checkouts stand on,
an empty snapshot of it,
and the unmounted clones `clone-one` and `clone-beside`,
which are legacy mountpoints,
so ZFS never mounts them by itself
and an arm's own kernel mount is the only one they see.
The arm's tests live in the wrapper crate,
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/attaching_a_zfs_clone_folder/attach_arm_tests.rs`,
and are `#[ignore]`d;
one that cannot reach its fixture prints a `SKIP` line naming the test and the variable
and returns,
and the step fails on that line,
so an arm that never ran is never counted as passed.

Everything in this arm is a root-run integration test of the wrapper's module,
not part of the account-side suite:
the `fsopen`,
`fsconfig`,
`fsmount` and `move_mount` calls are the test's own,
and the wrapper's own copy is what the arms present after step 5
(`monochromatic_git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clone::attach_the_clone`,
reached through the root modes' `mount-path-descendant` and the clone attach).

The step leaves the guest as it found it:
the teardown takes down every mount still below the fixture root
(a killed test cannot run its own guard),
destroys the pool,
removes the fixture root,
and records what is left,
and the guest itself is destroyed by the run that made it.

## The step 6 gate arms

The recipe carries step 6's guest arms of the start-time layout comparison
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 6,
"VM measurements") beside the recipe itself:

- `run` sets `MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=compatible`,
  so its root suite runs the control against the guest's approved module,
  fails on a `SKIP gate_arm` line,
  and requires the `MEASUREMENT gate` line.
  The control also reads the header length the module's own type-information
  file states and asserts two things about it:
  the length the checker reports is that same value,
  and it is one of the two shapes `btf_header.rs` knows,
  the 24-byte header Linux 6.8 wrote and the 32-byte header a current tool writes.
  No length is written into the arm,
  so a guest whose tools write either header passes,
  and a module whose file states a length between them,
  or a report that disagrees with the file,
  fails.
- `zfs-gate-arm` runs that same control again on a prepared guest.
- `zfs-gate-version-arm` patches the built module's release text from `2.4.4-1` to `2.4.4-2` and reloads it,
  then expects a compatible verdict.
  The layout and every request number are the approved module's by construction,
  so this arm shows that no step reads the release string;
  it is not a second release.
- `zfs-gate-change-arm` first runs a red arm the approved layout must refuse
  (it is told to expect `member:dds_flags`),
  then swaps `zi_iotype` and `zi_duration` in the guest's own `include/sys/zfs_ioctl.h`,
  rebuilds and installs the module,
  reboots,
  reloads it,
  and expects the exact member refusal naming `zi_iotype` at 2592 bits where 2560 was expected.
  The swap moves no total size and no other offset,
  which is the design's owed item 16.

Every arm fails on a `SKIP gate_arm` line or a missing `MEASUREMENT gate` line,
so an arm that never ran is never counted as passed.
The red arm the change arm runs first also has to print the arm's own panic
naming the module that passed where it should have refused,
so a refusal for another reason fails it.

Each of the two module-changing arms leaves the guest holding the module it made:
`zfs-gate-change-arm` leaves the rebuilt module with `zi_iotype` and `zi_duration` swapped,
and `zfs-gate-version-arm` leaves the approved module with its release text
patched to `2.4.4-2` and every pool destroyed.
Neither puts the approved module back,
so `zfs-gate-arm`'s control sees a changed module if it follows either,
and each module-changing arm needs its own guest unless the arm run after it rebuilds the module from source.
`zfs-gate-change-arm` rebuilds it from the guest's own header,
so it does not depend on the module text `zfs-gate-version-arm` patched:
the integration pass ran the version arm and then the change arm in one guest
and both passed,
and it did not run the change arm before the version arm.
These arms drive the binding's `check_module_layout` against the guest's two type-information files.
They do not run the product's gate (`zfs_compatibility_gate::check`) or the handler binary,
and they send no request:
the product half belongs to the step that makes the handler's first request.

## The wrapper's add and snapshot tests in a prepared guest

Choose the disposable guest by `--name` and select its backend for every step.
The recipe starts the `build-add` or `build-batch` step of `//package/git-policy/cli:e2e.mount-git-worktree-clone-datasets`.
That [build](../../../git-policy/cli.e2e/src/check_guest_adoption_crate_build.rs)
packages the dependencies found in the manifests and builds inside the guest.
The transport can end before a release build finishes.
The compiler runs detached and the driver waits for its result.
The build and the Nextest invocation both select `--locked --features test-only-switches`.
Without the test switches an interrupted add could run to completion.

### The add tests

For a prepared OVHcloud guest run these steps in order.
Keep the same log directory.
The build reads the checkout this recipe lives in,
so start the recipe from the worktree under test.
The `zfs-add`,
`zfs-batch` and `zfs-sweep` steps refuse a `--wrapper-repository` that names another one.

1.  `zfs-add-pool` creates an encrypted checkout under `/home/zfs-step-10-fixture` and the clone container,
    with the checkout's mount shared as the real setup's propagation step leaves it.
2.  `zfs-add-arm` builds the `native_binary` test and runs the checkout suite.
    It requires each live test's own `PASS` row.
    The reboot,
    power-cut and delegated cases must report `UNRUN` in this invocation.
3.  `zfs-add-arm-account` hands the checkout to the delegated account.
    This step needs that test's own pass row and refuses `UNRUN`.
4.  `zfs-add-teardown` removes the fixture.
    Run it even if an arm fails.
    `zfs-add-record` collects the build,
    suite,
    teardown and version logs.
    The separate account invocation writes `step10-account.log`.

`zfs-add-origin-snapshot-arm` runs only the origin snapshot mount arm,
`zfs_add_guest::origin_snapshot_mount::the_origin_snapshot_mounts_read_only_at_a_private_path_and_goes_on_its_own_request`,
on the pool `zfs-add-pool` made,
building the wrapper in the guest as `zfs-add-arm` does.
The arm makes its own accounts (`frozenlooker` and `otherlooker`),
its own parent folder `/home/frozenlooker`,
and its own dataset `<pool>/origin-snapshot`,
so a run can prove that control alone;
`zfs-add-arm` runs it in the add suite too.
Both read the suite log for lines starting `SKIP` or `UNRUN` and fail naming the test,
except the tests another recipe step of the same run runs:
the delegated account (`zfs-add-arm-account`),
the two power cuts (`zfs-add-power-before` and `zfs-add-log-draft-before`),
and the boot arm (`zfs-add-boot-before`).
The recipe refuses an allow-list naming a step it does not dispatch.

The [guest run](../../../git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
records which checks reached a real device.
The combined `zfs-add` step also requires a guest that can be power-cycled.

#### One build serves several guest machines

`zfs-add-build --add-tests-build-dir <directory>` builds the wrapper and its `native_binary` add test program once on
this machine, outside every guest.
It runs `cargo nextest archive --locked --features test-only-switches --lib --test native_binary` inside
`docker.io/library/ubuntu:24.04`.
The container is used because this machine runs CachyOS with glibc 2.44 while the guests run Ubuntu 24.04 with glibc
2.39, so a binary linked on this host would not start there.
The wrapper publishes no static musl release archive (`.github/workflows/cargo-publish.yml` builds only the two GNU
targets), so linking against the guest's own C library in an Ubuntu 24.04 container is the supported route.
The build folder holds `add-tests.tar.zst` (the nextest archive with the `lib` and `native_binary` test binaries and the
wrapper binary the native binary starts through `NEXTEST_BIN_EXE_`), `cargo-nextest`, `workspace/Cargo.toml` and
`workspace/.config/nextest.toml`.
The archive holds those programs, and every arm starts the archived runner as
`/opt/zfs-add-tests-build/cargo-nextest nextest run --archive-file ... --workspace-remap ... --extract-to ...
--extract-overwrite`.
The guest needs no compiler and no Rust installation: `prepare-zfs` prepares OpenZFS only.
The first `zfs-add-*` or `zfs-sweep-*` arm step on a guest pushes the four files, checks the archive's SHA-256 digest
there and writes `/opt/zfs-add-tests-build/archive.sha256`; a later step on the same guest skips the push when the marker
matches the archive on the host.
The same `--add-tests-build-dir` can be named on any number of guests.

The `native_binary` target holds the root sweep's `zfs_sweep_guest` tests beside the add tests,
so the same archive and build folder serve both suites.
The add suite's selected modules are one list in [`the-add-suite-selected-modules.ts`](the-add-suite-selected-modules.ts):
`zfs_add_guest`,
`zfs_add_changed_kind_guest`,
`zfs_add_large_files_guest` and `zfs_landed_untouched_ignored_file_guest`,
together with the guest modules whose tests need only a throwaway runner with a real pool and root.
The joined modules outside the add family run on the nightly schedule,
on a release's `workflow_call`,
and by hand with `suite-only=joined-modules`;
an ordinary manual run keeps the add family and the removal-lineage library arms.
The present GitHub build job builds and lists only the present `native_binary` archive,
as before the removal-lineage arms joined it.
The removal-lineage library arms
(`the_removal_lineage_guest_arms`,
`the_removal_resume_guest_arms`,
`the_removal_destruction_guest_arms`,
`the_removal_completion_guest_arms`,
`the_cancel_command_guest_arms`,
`the_removal_finish_pass_guest_arms`,
`the_propagation_guest_arm_tests`,
`the_deferred_origin_guest_arms`,
`the_forced_act_guest_arm_tests`,
`the_forced_act_guest_arm_release_tests`,
`snapshot_batch_arm_one_request_destroys_the_whole_set`,
`snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled` and
`snapshot_batch_arm_a_budget_splits_the_set_across_requests`)
come from the crate's `lib` test target and are built and listed by a library build job of their own
beside the present one.
One `select` job asks once whether the suite-only word names one of those arms and gives its
`library` and `present` answers to the build and share jobs,
so the workflow has no repeated list of arm names.
The library share waits for that library build job only,
and the present shares wait for the present build job only.
The ordinary manual run and the nightly run build both programs;
a suite-only word naming one of the library arms builds only the library program,
and another word builds only the present one.
The last check job is the one result:
it is red when the library build plan,
the library share log or one of their test rows is missing or red,
also when the library job never started.
The library share is labelled `removal_lineage_arms` and prepares the OpenZFS guest only:
each arm builds its own file-backed pool under its own root and reads its guest,
pool,
prefix and root variables,
with the propagation arm taking a checkout path and the three snapshot arms taking their guest and
sbin plus their own pool and root variables.
No two arms share a pool name or a fixture folder,
so all thirteen can run on one machine.
`the_forced_act_guest_arm_tests` starts a service unit through root's own user manager,
so the job gives root a lingering one before the share runs.
It reads the entry of that stop back from the journal,
so the share names the journal's socket in `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET`;
without it a test build sends its entries nowhere.
The snapshot arms build and tear down their own pools there,
as the other arms do.
Each joined module gets one fresh runner share of its own,
prepared the way its cli.e2e driver prepares its guest;
the Sanoid,
lost-event,
mount-protocol and step 21 modules are prepared by the workflow's own preparation in `preparing-a-joined-module-on-this-machine.ts`,
and a joined module that fails because of the program is named in `NOT_YET_JOINED_GUEST_MODULES` with what a person meets.
The archive list,
the plan,
the narrowing word,
the source list check,
the rented archive script and the measured-time keys all read that one list.
The step 10 environment sets `CLI_GIT_ZFS_ADD_LARGE_FILES=3000`,
so the large-files arm runs in the suite rather than returning UNRUN.
It also names the guest,
the pool and the checkout each joined module reads.
The pool setup makes an unencrypted `git-policy-cli-store` fixture beside `zfsstep10`,
and teardown unmounts every ZFS mount and destroys both pools.
A test of the suite that prints a `SKIP` or `SKIPPED` line is failed by the merged log,
as is an `UNRUN` line outside the reboot and power-cut arms the suite names as not run.
The source check beside the list check refuses a guest test module that is neither in that selection nor in the list naming the cli.e2e driver that runs it;
that driver list keeps the modules a person's cli.e2e driver still starts alone:
`boot_unit_reboot_guest_tests`,
`zfs_shutdown_stop_line_guest`,
and no workflow starts any cli.e2e guest driver by itself.
The step 22 measurement module `zfs_step_22_measurement` is selected only when the suite-only word `zfs_step_22_measurement` names it,
never by the nightly `joined-modules` or the ordinary suite,
and dispatch `gh workflow run git-wrapper-zfs-worktree-tests.yml --ref main --field suite-only=zfs_step_22_measurement` starts it alone on a fresh runner whose share makes the `zfsstep22` pool and names its workload.
The `restart` job of the workflow starts `boot_unit_reboot_guest_tests` on a fresh runner
with the suite-only word `orders_a_real_boot`.
It builds the library test binary and the release binary on the runner,
lays out the step 19 pool inside a podman container that boots its own systemd on the runner's kernel,
bounds its memory,
processors and processes with the shared limits,
and stops and starts that container between the boot arm's phases
after exporting the pool so each start imports it anew from the pool cache file.
The container does not change the kernel boot id,
so the reboot arm's phases run with the same boot id across restarts.
The same `restart` job starts `zfs_shutdown_stop_line_guest` on a fresh runner with the suite-only word `shutdown`,
and beside the reboot arm on `joined-modules`,
a release call or the schedule.
The stop-line step mounts a freshly randomized boot id file over `/proc/sys/kernel/random/boot_id` at each container start,
keeps `/var/log/journal` in a volume,
lays out the step 19 pool and installs the boot gate plan,
and stops the container through its manager so the gate's own `ExecStopPost` runs during the shutdown before writing a new boot id for the reading phase.
The driver list records that the manual driver stays for a person running either module alone,
and that both modules run from the workflow restart job.
The two doctor arm modules `clone_facts_guest_arm_tests` and `clone_lines_guest_arm_tests` are selected joined modules:
their sources and the `removal_live_fixtures` fixture are compiled into the `native_binary` archive,
and their share sets `CLI_GIT_ZFS_CLONE_FACTS_*` or `CLI_GIT_ZFS_DOCTOR_REMOVAL_*` on the runner.
The immutable entry module `underlay_entry_immutable_guest_tests` and the boot units module `boot_unit_guest_tests` are selected joined modules too:
their sources are compiled into the `native_binary` archive,
the underlay share makes the `zfsstep19` pool and its mounted dataset for the immutable entry folder,
and the boot units share makes that pool with its mounted checkout and nested dataset and renders the provider unit files from the OpenZFS source templates the runner unpacked,
so `systemctl daemon-reload`,
`systemctl show` and `systemd-analyze verify` answer on the fresh runner,
without a restart or a container;
the boot arm installs the archive's built wrapper at the root-owned path the units start.
The boot units module's library child `reboot_tests` stays a library unit test at its old module path for the restart branch.
A share that stops in preparation or a suite step writes its `step10-suite.log` with a `FAIL` row naming the failed step,
so the check job names that step instead of reporting a missing log artifact.
The Sanoid module installs both Sanoid releases,
the lost-event and mount-protocol modules install their ZED fixture and step 7 encrypted pool,
and the step 21 module installs Node and pnpm,
the Rust toolchain,
and its file-backed `zfsstep21` pool on the fresh runner before its share runs.

#### The whole add suite from one command across several guests

`zfs-add-suite` builds the add tests archive on a rented machine from the pushed commit with `mvm run-commit` (nothing is
compiled or packed on this computer).
The archive holds the `native_binary` add tests and the removal-lineage library tests in one archive,
and its list names every selected module's tests.
It waits until the archive's machine stands,
then starts guest creates for the measured plan
([`prewarming-add-suite-guests.ts`](prewarming-add-suite-guests.ts)) while the archive builds:
a guest needs neither the archive nor the stored OpenZFS module until it has been made,
and `prepare` waits for the archive's list and module.
When the archive's list arrives it computes the plan the workflow makes,
reuses the precreated guest of every matching share name,
starts any missing share's guest,
and destroys every prewarmed guest the plan does not use;
an archive that fails,
a guest that cannot be made,
and an interrupted suite also destroy every prewarmed machine they remember.
The plan comes from [`the-add-suite-share-plan.ts`](the-add-suite-share-plan.ts),
the same plan the workflow uses:
the add family split by the measured times in [`measured-add-suite-times.ts`](measured-add-suite-times.ts) (longest first
onto the lightest share),
the delegated account share,
one fresh share for each joined module,
and the removal-lineage library share with its removal arms.
Every share gets a guest of its own,
and every share runs side by side,
so the plan's share count bounds the guests:
no fixed guest cap stands in front of it,
and measured run 53128294082 had 15 shares and 3,852 seconds of tests beside the library share's 264 seconds.
`--backend` names one backend as before,
including `auto`,
whose machine choice and quota fallback are `mvm`'s own.
Under `auto` the delegated account share is made at Google Cloud,
because Beam's kernel does not let an account read `/sys/kernel/btf/zfs`;
a named backend sends that share where it says.
Every `mvm create` of the suite carries `--end-with-process <suite pid>`,
so a machine is ended by the next `mvm` command once the suite is gone,
even after a `SIGKILL`;
the single `create` step names no process,
because its caller,
such as the wrapper's release gate,
goes on using the machine after the step has ended;
a suite stopped by `SIGINT` or `SIGTERM` ends its remembered machines by name before it goes.
`--include-joined` runs the joined modules outside the add family.
Without the flag the joined modules follow the workflow's `INCLUDE_JOINED` variable and its suite-only rule:
they run for any non-empty `--suite-only` word and stay off for an empty word.
`--suite-only <word>` runs only tests whose full name holds that word,
refusing an empty word or one that matches no test,
and its summary line says in words that only so many of so many tests ran.
`--suite-only joined-modules` runs only the joined modules,
and a word naming a removal arm runs only the library share.
`--suite-repeat <count>` runs each guest's share that many times,
refusing a count that is no positive whole number.
`--rental spot|on-demand` asks every machine the suite rents for that billing kind,
and `--quota-wait-seconds <seconds>` bounds how long a create waits for quota room before refusing;
the release call passes `--rental on-demand` so a release waits for none of its machines on spot capacity.
When the archive's `mvm run-commit` ends with status 120 because no machine could be rented,
the suite ends with status 120 and starts no guest,
so the GitHub workflow runs its parts on GitHub's own machines instead.
Every share is named for its plan entry:
the add-family shares are `<name>-part-<number>`,
the account share is `<name>-account`,
and a joined module or the library share is `<name>-module-<number>`,
counted in plan order,
so a long module name never makes a machine name that a provider refuses.
Every share leaves its own log at `suite-share-<index>/step10-suite.log` under the log directory,
with the index the plan gives it;
the account share also leaves `suite-share-<index>/step10-account.log`,
and the library share also leaves its copy at `suite-share-removal_lineage_arms/step10-suite.log`.
The command ends red when a planned test failed,
never ran,
or produced no result row,
and names each test in the refusal.
The delegated account arm runs on a guest of its own,
so no root-owned worktree of another add arm stands in its checkout;
the reboot and power-cut arms need libvirt and stay in their own `zfs-add-boot-*` and `zfs-add-power-*` steps,
and the combined log names them as not run.
Each guest is torn down and destroyed as soon as its share ends,
also when another share fails.
A guest the provider takes back before its log comes back is destroyed if it still exists,
created again under the same name,
and only its share runs again.
The share logs are also gathered at the root of the log directory as `step10-suite.log` with one nextest-shaped
`Summary [` line and any `FAIL` rows;
the delegated account log is `step10-account.log` beside it,
and `step10-suite-timing.log` holds the step timings.
An archive `mvm run-commit` that ends `3` with the cleanup sentence of `package/mvm/cli/src/machine-may-still-stand.ts`
promises a succeeded command and a machine that may still stand
(`package/mvm/cli/src/run-commit-command.ts:69-72`);
when the archive itself is present and whole the suite goes on with the tests,
naming that machine and its ending command at that moment and once more at the end,
and keeps it in the suite's machine list for one more ending.
When the archive is missing or cut,
or the command failed,
the suite ends at once without starting guests,
its summary says no test ran,
and the archive reason is its first line.
Every file `--pull` fetches is moved out of the checkout into the suite's build folder at once,
also when the suite stops.
A guest whose tests are done and whose log is here keeps its log when its destroy does not confirm the machine gone,
as does the delegated account share.

The archive machine also builds one OpenZFS module in the background beside the tests archive,
from the same Ubuntu packages,
headers and BTF path a guest uses,
and pulls its tar and info file with the archive.
A guest uses a stored module only when its info names the guest's kernel release,
the pinned OpenZFS release and real BTF;
it is pushed to the guest,
installed beside the guest's kernel modules,
loaded through the same load step as today,
and `/sys/module/zfs/version` must answer the pinned release.
A guest that boots another kernel,
or has no matching stored module,
compiles its own module as today,
and `guest-build.log` says which of the two it did and why.
The folder the caller names in `ZFS_MODULE_CACHE_DIR` is tried before the archive build folder,
and the module built once on the archive machine is staged into that folder with its info when it does not already hold
that module,
so a GitHub job can keep it between runs.
When the archive machine's module build fails,
its info file records why,
the suite still runs every guest,
and each guest compiles its own module,
so a failed shortcut never turns the suite red.

```sh
# package/zfs/request-to-openzfs-kernel-device: the whole add suite in one command
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-suite --backend gcloud --name zfs-suite-quick --vcpus 8 --memory 16 \
    --rental on-demand --quota-wait-seconds 300
```

### The root sweep's guest tests

On a prepared guest,
make the sweep's plain pool and run every `zfs_sweep_guest` test from the prebuilt archive:

```sh
# e2e/run-fixture.ts: root sweep tests on a prepared guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  create --backend gcloud --name my-guest --vcpus 4 --memory 16
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  prepare-zfs --backend gcloud --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-sweep-pool --backend gcloud --name my-guest
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-sweep-arm --backend gcloud --name my-guest --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  destroy --backend gcloud --name my-guest
```

`zfs-sweep-pool` makes the plain `git-policy-cli-store` pool and an empty `/root/sweep-checkout`,
and removes earlier sweep fixtures from the guest.
`zfs-sweep-arm` requires `--add-tests-build-dir`,
installs the archive `zfs-add-build` wrote,
and runs `test(zfs_sweep_guest::)` on one thread with the guest variables `CLI_GIT_ZFS_SWEEP_GUEST`,
`CLI_GIT_ZFS_SWEEP_POOL`,
`CLI_GIT_ZFS_SWEEP_SBIN` and `CLI_GIT_ZFS_SWEEP_CHECKOUT`.
It requires each test's own `PASS` row,
including `a_slot_folder_holding_files_is_refused_and_left_uncovered`,
which shows on the real pool that a slot folder holding a person's file is refused at the `slot-entries` step
without mounting over it,
both before and after a slot record exists.
The log is `step8-sweep-suite.log` and the pool step's is `step8-sweep-pool.log`.

A run that names no `--add-tests-build-dir` keeps the older route:
`zfs-add-arm` calls
`build-add` of `//package/git-policy/cli:e2e.mount-git-worktree-clone-datasets` to build inside the guest,
so that guest must first run `prepare` instead of `prepare-zfs`.
The split arms (`zfs-add-boot-*`,
`zfs-add-power-*`,
`zfs-add-log-draft-*`) and `zfs-add-arm-account` use the same choice;
`zfs-add-record` prints the pushed nextest version rather than the guest's Cargo toolchain when the build is named.

#### Two add guests from one build

To run the ordinary arms on one machine and the reboot and power-cut arms on a second machine at the same time,
build once and give both guests the same directory:

```sh
# e2e/run-fixture.ts: one build, then two prepared guests
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-build --backend libvirt --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  create --backend libvirt --name add-ordinary
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  prepare-zfs --backend libvirt --name add-ordinary
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  create --backend libvirt --name add-power-cuts
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  prepare-zfs --backend libvirt --name add-power-cuts
```

On `add-ordinary`,
run the ordinary arms:

```sh
# e2e/run-fixture.ts: ordinary arms on add-ordinary
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-pool --backend libvirt --name add-ordinary
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-arm --backend libvirt --name add-ordinary --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-arm-account --backend libvirt --name add-ordinary --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-teardown --backend libvirt --name add-ordinary
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-record --backend libvirt --name add-ordinary --add-tests-build-dir /abs/zfs-add-tests-build
```

On `add-power-cuts`,
run the reboot and power-cut arms while the ordinary arms run on `add-ordinary`:

```sh
# e2e/run-fixture.ts: reboot and power-cut arms on add-power-cuts
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-pool --backend libvirt --name add-power-cuts
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-boot-before --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-boot-reboot --backend libvirt --name add-power-cuts
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-boot-after --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-boot-plant --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-power-before --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-power-after --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-log-draft-before --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-log-draft-after --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-teardown --backend libvirt --name add-power-cuts
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  zfs-add-record --backend libvirt --name add-power-cuts --add-tests-build-dir /abs/zfs-add-tests-build
```

Each machine must have its own pool and its own guest name,
and only one run drives a given guest at a time.
`zfs-add-build` needs `podman`,
the host's `rustc` on `PATH` (mounted read-only into the container) and
`cargo-nextest` on `PATH` (copied into the build folder;
its version is the one the archive is read with).
The recipe's `zfs-add-pool`,
`zfs-add-teardown` and `zfs-add-record` steps need no compiler when the build directory is named.

### Which pools these commands can remove

Both setup and cleanup inspect the existing pool before changing its files.
For `zfsstep10` the only device must be `pool.img` under its fixture root.
For `zfsstep16` it must be `pool.img` under its fixture root.
A symbolic link at the fixture directory,
key or image stops the command.
A missing pool with files still present could be an exported pool.
The command keeps those files.
Use `zpool status -P` and inspect the paths before reusing the guest.

Removal requires a successful `zpool destroy` and a new listing without that pool.
The guest removes the two named files and only empty directories.
If the device cannot be identified or a mount is still busy,
inspect the guest before retrying.
The command leaves other pools imported.

Codex checked these rules at 2026-12-11T17:50:32-05:00.
The old cleanup tried to destroy a different device and removed files after a failed destroy in disposable controls.
The [cleanup check](removing-only-the-guests-own-pool.check.ts) exercises both recipes.
In a real guest both setup and teardown refused a `zfsstep10` made on another file.
The pool identifiers and file digests still matched.
A fresh checkout then mounted and its teardown left the snapshot and account pools in place.
This record is unapproved.

## The step 16 arm: the snapshot batch over a real clone

`zfs-batch-*` runs step 16's guest arms of the snapshot batch
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 16,
"VM measurements",
items 14,
17 and 18 repeated through the binding).
The snapshot tests exercise the removal code with a held snapshot and a real kernel reply.
The wrapper's module is `taking_snapshots_for_the_zfs_clone_route`
in `removing_a_worktree_clone_and_settling_what_it_leaves`.

- `zfs-batch-pool` makes `zfsstep16`:
  a 1 GiB encrypted image like the measurements' fixture,
  an unmounted `checkout` dataset with the base snapshot `checkout@batch-base`,
  and an unmounted `clones` parent.
  Both datasets are `mountpoint=legacy -o canmount=off`,
  so the arm mounts nothing and its teardown has no mount to take down.
- `zfs-batch-arm` creates this pool,
  compiles the library tests and runs `snapshot_batch_arm_tests`.
  The command requires every named pass row and both the split and held-snapshot measurements.
  A guard that prints `SKIP` and returns is a failure.
  The command also performs teardown and collects the logs.
  The individual pool,
  teardown and record commands are for inspecting a fixture separately.
- `zfs-batch-teardown` destroys the pool and records what is left,
  and `zfs-batch-record` writes the versions and pulls the logs.

The arms read these variables:

- `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST`:
  the guest's hostname.
  The arm destroys snapshots,
  so it refuses to run anywhere else and prints `SKIP` when the variable is unset.
- `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN`:
  the guest's OpenZFS `sbin`,
  which the arm runs `zfs` from.
- `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_POOL` and `..._ONE_REQUEST_ROOT`:
  `zfsstep16onerequest` and `/var/lib/zfs-step-16-one-request-fixture`,
  the pool and image folder the one-request arm builds and tears down.
- `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_POOL` and `..._A_HOLD_ROOT`:
  `zfsstep16ahold` and `/var/lib/zfs-step-16-a-hold-fixture`,
  the pool and image folder the hold arm builds and tears down.
- `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_POOL` and `..._A_BUDGET_ROOT`:
  `zfsstep16abudget` and `/var/lib/zfs-step-16-a-budget-fixture`,
  the pool and image folder the budget arm builds and tears down.

The older `zfs-batch-pool` step still makes `zfsstep16` and `zfs-batch-arm` still sets the guest and sbin variables.
The arms no longer read that pool variable:
with the three per-arm pool and root variables unset they build and tear down the three pools above,
and the removal-lineage library share sets those variables explicitly.

The three arms and what each proves:

- one request:
  five snapshots of an arm's own clone,
  sent as the one chunk a budget
  that fits them makes;
  the request returns success,
  every name is `destroyed`,
  and the clone itself stands.
- a hold on the second snapshot returns `EBUSY` for the held name alone.
  The other names are `unknown` in the reply.
  The test prints the submitted and live sets on the `MEASUREMENT held-snapshot=` line.
  The `2.4.4` kernel retained the entire set.
  The `2.4.5` kernel removed the first snapshot and left the held name and the names after it.
  A rerun checks the old clone's origin and queries holds by full snapshot name before clearing its own tag.
- a split:
  six snapshots and a budget that exactly fits two names;
  the plan makes three requests,
  each returns success with no per-name failure,
  and the six names are gone.
  The arm prints
  `MEASUREMENT snapshot-batch requests=<count> names=<count> budget-bytes=<bytes> encoded-bytes=<bytes>`.

The logs are `step16-pool.log`,
`step16-wrapper-build.log`,
`step16-suite.log`,
`step16-teardown.log` and `step16-versions.log`.

## Teardown evidence

`record` writes `teardown.log`:
`zpool list -H -o name` and `zfs list -H -o name -r`,
and a `find` for `pool.img` under the fixture root.
A clean root run leaves the delegated pool `zfsstep2-account` in place,
because the account suite reads it afterwards,
and every other pool is gone with its image and key folder.
`destroy` removes what is left with the guest and writes `mvm-destroy.log` and `mvm-list-after-destroy.log`.
Keep those with `versions.log` and the two suite logs when recording a run.

## Moved from the old handover

From lines 43098 to 43099 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

`main` too).
The author had set `CLI_GIT_ZFS_FIXTURE_GUEST=$(hostname)` on the host to run guarded controls,
which defeats the guard (briefs now forbid it).
GOING:
the faster size reader's design and measurement
