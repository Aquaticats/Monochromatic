# zfs/request-to-openzfs-kernel-device

A small Rust crate that speaks the Linux `ioctl` interface of OpenZFS through `/dev/zfs`,
for the Git wrapper's ZFS worktree route
(`doc/decision/cli-git-zfs-worktree-design.md`).
It holds no policy about Git worktrees or snapshots,
needs no ZFS library and never starts the `zfs` program,
so a program that links it still starts on a machine with no OpenZFS at all.
The requests are Linux only,
and the numbers and layouts are those of OpenZFS `zfs-2.4.4`.

## What a device file is, for someone who knows Git

Git writes files and folders and asks the kernel for nothing more than that.
ZFS keeps its datasets,
snapshots and properties inside the kernel,
and the `zfs` command talks to it through one device file,
`/dev/zfs`.
The conversation on that file is an `ioctl`:
one system call carrying a request number and one block of memory that the kernel reads and writes in place.
The `zfs` command itself is a thin program around those calls.
`/dev/zfs` is owned by root,
and the kernel decides per request whether the calling account may make it,
the same way Git decides whether a folder may be written.

The request number selects the operation,
for example `0x5a18` to destroy one dataset or snapshot.
The memory block is the C struct `zfs_cmd_t`:
fixed-size name fields,
a few integers,
and two pairs of `(pointer, size)` fields for name-value lists.
A name-value list (`nvlist`) is how the kernel carries variable data:
pairs of a name and a typed value,
packed into one byte buffer.
The same native list format serves every release,
but the command struct around it differs between releases,
as `PROVENANCE.md` records for `2.2.2` and `2.4.4`,
so a caller that knows the struct
and the list format needs no library from OpenZFS.
This crate owns the struct,
packs the lists,
and decodes the kernel's replies.

## The requests this crate can express

The design picked one small set of requests,
named by the C constants in `include/sys/fs/zfs.h` of OpenZFS `zfs-2.4.4`.
Each is a typed Rust function;
there is no general-purpose ioctl call and no generic property setter.

### Reads

- `ZFS_IOC_OBJSET_STATS` (`0x5a12`):
  the dataset type,
  identity,
  origin,
  and the value and source of its properties.
- `ZFS_IOC_DATASET_LIST_NEXT` (`0x5a14`):
  the next immediate child dataset,
  with the kernel's cursor in `zc_cookie`.
- `ZFS_IOC_SNAPSHOT_LIST_NEXT` (`0x5a15`):
  the next snapshot of one dataset,
  with the same cursor.
- `ZFS_IOC_GET_BOOKMARKS` (`0x5a44`):
  every bookmark of one dataset;
  the optional property names travel as boolean flags in the input list.
- `ZFS_IOC_POOL_GET_PROPS` (`0x5a27`).
  `ZfsDevice::pool_guid` reads the storage pool's persistent `guid.value`.
  The GUID must be a nonzero unsigned integer.
  The root dataset has the same name and its own GUID.
  Compare the result with `zpool get -H -o value guid <pool>`.
  The separate `load_guid` property changes on import.
- `ZFS_IOC_GET_FSACL` (`0x5a29`):
  the delegations granted on one dataset,
  for `doctor`.

### Writes

- `ZFS_IOC_SET_PROP` (`0x5a16`):
  one or more properties on a named clone.
- `ZFS_IOC_DESTROY` (`0x5a18`):
  one named,
  unmounted dataset or snapshot,
  with the defer mark only when the caller asks for it.
- `ZFS_IOC_PROMOTE` (`0x5a22`):
  one clone,
  named in `zc_name`;
  the kernel returns a conflicting snapshot name in `zc_string`.
- `ZFS_IOC_SNAPSHOT` (`0x5a23`):
  snapshots named in the input list's `snaps` member,
  created from one pool,
  with the optional `props` member applied to each.
- `ZFS_IOC_DESTROY_SNAPS` (`0x5a3b`):
  an explicit snapshot name set,
  without a `defer` member,
  so no snapshot is marked for deferred destroy.
- `ZFS_IOC_CLONE` (`0x5a42`):
  a clone whose name is `zc_name`,
  its `origin` snapshot and optional `props` in the input list.
- `ZFS_IOC_CHANNEL_PROGRAM` (`0x5a48`):
  one fixed root-owned program,
  its argument and its limits;
  the request exists for the root removal alternative the project did not select,
  and no production caller in this repository sends it.

## What a failed request tells you

Every failure returns the operation and the dataset or pool it named.
When the kernel answered with an error number,
that number comes too,
spelled out as the operating system's message for it and a hint.
A failure the crate raises before or instead of a kernel answer,
such as a refused reply buffer or a reply that does not decode,
names itself and the values it judged instead.
A write that the kernel refuses per element also returns those names,
for example the snapshots in a `DESTROY_SNAPS` batch that failed one by one:

```text
DESTROY_SNAPS on 'pool/dataset' failed: Device or resource busy (os error 16) (busy: mounted, held, or has children); pool/dataset@s1: Device or resource busy (os error 16); pool/dataset@s2: Device or resource busy (os error 16)
```

The device-free test `a_busy_snapshot_batch_prints_the_line_the_readme_shows`
compares what the crate prints with this file's copy of the line,
reading `README.md` itself,
so the two cannot drift apart.

A listing that reached its end says so by the kernel's `ESRCH`,
which is not a failure:
`Error::is_end_of_list` is true only for that error number,
so a caller never mistakes an exhausted cursor for a lost read.

## The live calls

`kernel_device::ZfsDevice` opens `/dev/zfs` once and carries a packed request to the kernel:

```text
let device = ZfsDevice::open()?;                       // /dev/zfs, read and write
let identity = device.objset_stats("pool/dataset")?;   // stats and properties
let names = device.get_bookmarks("pool/dataset", &[])?;
let listed = device.snapshot_list_next("pool/dataset", 0)?; // None at the end
```

- One `unsafe` call,
  in `src/kernel_device/ioctl_call.rs`,
  sends the number and the command buffer's address;
  everything else is safe Rust.
- A read that the kernel answers with `ENOMEM` and a size past the buffer grows the buffer to it and asks again,
  at most twice;
  a third answer that still does not fit is reported,
  never looped on.
  This is how a property list larger than the 256 KiB the crate starts from is read.
- A write is never sent twice.
  A write whose reply was too small is reported as a `ReplyRefusal`,
  naming the size the kernel asked for and the size the buffer held.
  That refusal carries no error number and no per-name failures:
  the reply was never decoded,
  so it has no names,
  and the kernel's `ENOMEM` is the condition the refusal recognised rather than a field of its own.
  A refusal the kernel answered with per-name failures travels as `Error::Elements`,
  with its error number and those names.
- A listing that reached its end is `Ok(None)`,
  not an error:
  only `ESRCH` on a listing request means that,
  and `Error::is_end_of_list` says so too.
- `objset_stats` returns `DatasetIdentity`,
  the kernel's statistics (identity,
  origin,
  flags) and the property values with their sources;
  each listing step returns `ListedObject`,
  with the name and cursor the kernel wrote.
- `promote` exists in the live handle for tests only (`#[cfg(test)]`),
  because promoting a worktree clone moves checkout history into a removable dataset.
  Its refusal carries the conflicting snapshot's name the kernel leaves in `zc_string`.

## The start-time layout check

A module whose `zfs_cmd_t` moved a field reads another request's bytes once a request is sent,
and nothing in userspace can see that without a device,
so `compatibility_check` compares the loaded module's declaration before the first ioctl:

- `check_module_layout` reads `/sys/kernel/btf/vmlinux` and the loaded module's `/sys/kernel/btf/zfs`,
  each through one bounded open that follows no link,
  and a file past its bound is a refusal.
- Before any type is decoded,
  each file's magic,
  byte order,
  version,
  flags,
  header length and section list are checked,
  so a file whose sections do not add up is refused before the reader sees it.
- The comparison walks the module's `zfs_cmd` in a fixed order:
  the struct's size,
  one pass over its members,
  the member count,
  then the interiors of `dmu_objset_stats`,
  of the anonymous union and of `zinject_record`,
  and finally every request number this crate sends with the range's two endpoints.
  It stops at the first difference and names the field path with both values.
- A missing device,
  a missing or unreadable file,
  a short read,
  a header it cannot represent,
  a mismatch or a module that changed under the check disables every raw request,
  reads included.
  There is no force flag and no environment override,
  and the caller takes its same-dataset reflink or ordinary Git route for an unused slot.

The two programs hold what this crate does not:
the device check,
the module's version string,
`srcversion` and build ID as identity for one check and its recheck,
the `x86_64` allowlist,
and the words a person reads.
The verdict is remembered per process and never written to disk
(`doc/decision/cli-git-zfs-runtime-layout-checker.md`).

The reader is `btf-rs` 2.0.1,
the crate the project adopted on 2026-11-20 with its `LGPL-2.1-or-later` licence
(`doc/decision/cli-git-zfs-runtime-layout-checker.md`,
"The reader adopted:
`btf-rs` 2.0.1";
the vet report is `doc/audit/tech-btf-reader-for-the-zfs-layout-checker-vet-2026-11-20.md`).
`src/compatibility_check/declaration.rs` states what the comparison,
the expectations,
the records and the entry point ask of a reader,
and the four duties every reader owes them,
and `src/compatibility_check/btf_rs_declaration.rs` is the one adapter that maps `btf-rs` onto it.
`btf-rs` leaves one piece of arithmetic to this crate:
an array's byte size,
which the adapter multiplies out of the element's own size and the count.
`btf-rs` validates no section list of its own,
so `bounded_read.rs` and `btf_header.rs` keep the pre-scan that refuses a
header or a section list before a byte is parsed.
That pre-scan reads the header and the section list and no type entry,
and `btf-rs` 2.0.1 reads a type entry's kind in five bits and its member count in sixteen,
so a kernel that widened either field is misread where the high bits only extend a kind,
and refused only when that reader's own parse fails;
no kernel on record writes one,
and the adoption record names the lag as a revisit trigger
(`doc/decision/cli-git-zfs-runtime-layout-checker.md`,
"Exit,
rollback and revisit triggers").

A later reader replaces that adapter file and its own controls,
`declaration_contract_tests.rs` excepted,
and it touches these three places,
because an adapter cannot change them alone:

- the entry point's call in `check_module_layout.rs`,
  which hands a reader both files' bytes beside the pre-scan's header length;
- `mod.rs`,
  whose file list and test-module lines name the adapter's files;
- `Cargo.toml` and `Cargo.lock`.

Nothing else moves:
`comparison.rs`,
`comparison_requests.rs`,
`expectations.rs`,
`declaration.rs` and its four contract controls read the declaration alone,
so a swap keeps every verdict and every refusal sentence the comparison writes.
The swap to `btf-rs` was measured on the fourteen real-byte pairs the first step 6 review built:
every verdict and every sentence is the one the gate gave before it.

## The guest fixture

A live request must never reach this host's pool,
so the live tests are `#[ignore]`d and run only in a throwaway `mvm` guest:

```text
# the `e2e` task names no backend; the run does, and this project's guests run on OVHcloud
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- all --backend ovh
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e -- run --backend ovh --name my-guest
```

A plan check run on this host reports every live test as skipped,
and `--run-ignored` on a host does not touch the device either:
with `MONOCHROMATIC_ZFS_FIXTURE_GUEST` unset a live test prints why it did not run and returns.
Inside the guest the variable is set.
A missing part of the fixture there,
or a delegated arm running as the wrong account,
panics instead of returning:
a returning test is a passing test.
The recipe goes further.
Each suite must also print no skip line from a live arm,
and a `MEASUREMENT` line only a live arm writes,
so a guest run whose arms skipped fails.
`e2e/README.md` lists the guest's contents (Ubuntu 24.04 on the kernel its image boots,
or on Beam's `6.18.64` image whose headers and BTF `prepare` builds from kernel.org's source for the running release,
OpenZFS 2.4.4 built from the release tarball against those headers with a module that carries BTF,
Git,
`pahole`,
`strace`,
Rust built inside the guest),
the variables,
the pools each arm builds and the teardown evidence.

The layout comparison reads the module BTF the kernel exposes at `/sys/kernel/btf/zfs`,
with `pahole --btf_base /sys/kernel/btf/vmlinux -C zfs_cmd /sys/kernel/btf/zfs`.
That is the file and the command the design's ABI gate names,
and the recipe builds the guest's module so the file exists.

Between the arms,
the root run prepares a delegated pool whose account holds only the grants of the design's "Scoped delegation"
(`create,mount` local on the clone parent,
`snapshot` local on the checkout,
`clone` and `mount,destroy` descendent on the checkout,
`mount,destroy,userprop` descendent on the clone parent),
and the account suite runs as that account,
so a delegated refusal names the permission the kernel wanted.
The plan's step 2 names the whole "Scoped delegation" list,
and its note at the merge records that the measurements' item 12 fixture
set all but the checkout's local `snapshot` and its descendent `mount,destroy`;
the fixture sets all five,
because the acceptance text's "only the proposed grants" needs the
checkout's `snapshot` for the add route's first write as the account,
which item 12's subset could not exercise,
and `e2e/README.md` says which arm proves each.

### A create that fails leaves no machine

A create asks a provider for a whole machine,
and a cloud backend bills one until it is deleted,
so the project's standing bounds say each machine is deleted by the run that made it.
A create that fails now leaves nothing:
it runs under a bound of its own,
300 s and three times the slowest create this repository recorded,
and a create the bound kills,
or one that fails after its provider was asked for a machine,
destroys that machine by the name the run asked for,
on the backend the run resolved,
and reads the listing again every three seconds until it is gone.
A name the recipe cannot vouch for is refused before any command is started,
and `--all` is such a name because `mvm destroy` reads it as "every machine".
When it cannot,
the failure names the machine,
that backend,
the state the listing gave it,
and the one command that removes it.
The bound and the creates it rests on are in `CREATE_BOUNDS` in
[`e2e/create-the-machine-step.ts`](e2e/create-the-machine-step.ts),
and [`e2e/README.md`](e2e/README.md),
"A create that fails leaves no machine",
states each case and the words it prints.

### `prepare` in a guest that is already prepared

`prepare` can be run again in the guest it prepared,
and in one whose arms have since made pools:
it compares the version the loaded module publishes
(`/sys/module/zfs/version`) with the version the module file it installed carries
(`modinfo --field version`),
and then it leaves a guest that already runs the built module alone and says so,
inserts that module where none is loaded,
replaces another module it can remove,
or refuses with the loaded version,
the built version and the mounted datasets and imported pools the kernel reports,
because a mounted dataset is what keeps the loaded module from going.
`e2e/README.md` states each state and the words it prints,
and `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test.tooling`
checks that step on the host without a guest.

### `prepare` in a guest made from a custom template

`prepare --image <template>` runs `prepareFromTemplate`,
and a guest made from the step 23 template already runs the module that template installs,
because the template loads it at boot.
That load is the step in `e2e/load-the-template-module-step.ts`:
it keeps `modprobe`'s own words,
reads the version the files the template installs state,
and compares the loaded modules with those files and with this recipe's OpenZFS release.
It reads before it loads,
so a file that cannot be read,
or that states another release than this recipe pins,
is refused with nothing loaded.
It says the guest already ran that module and changes nothing,
says which module `modprobe` loaded where nothing was loaded,
or refuses in words:
when the load fails,
when `modprobe` exits 0 and loads nothing,
when either module file states another release than this recipe pins,
when a loaded module is not the one the file states,
and when `modinfo` cannot read the file.
It removes nothing,
so a guest it refuses keeps whatever the template or an earlier step loaded,
and each refusal names what the guest is left running.
`e2e/README.md` states each state and the words it prints,
and `test:tooling` checks that step on the host too,
against stand-in trees and stand-in `modinfo` and `modprobe`.

## What this crate does not do

- It proves no module release.
  The module's release string is not part of the gate:
  by the project's answer of 2026-11-19,
  "Any version,
  layout decides",
  the layout comparison and the request numbers decide,
  and `doctor` prints the release string and says when it is not the tested text,
  `2.4.4-1`.
  The layout and the request numbers decide,
  in `compatibility_check`,
  which the two programs call before their first ioctl.
- It never retries a mutating request.
  A reply buffer grows only for reads;
  a write whose outcome is unknown is reported,
  never replayed.
- It does not care which machine or user runs it.
  Privileges and delegations are the kernel's decision,
  made when the request arrives.
- It starts no `zfs` program and links no OpenZFS library.
  The guest tests use the `zfs` program to build their fixtures,
  which is a test's own setup,
  not this crate's work.

## The codec and its origin

`src/nvlist/` is adapted from `Ukko-Ylijumala/zfsdev-rs` at commit `4559ffc711`,
files `src/nvlist.rs` and `fuzz/fuzz_targets/nvlist.rs`,
under the MIT or Apache-2.0 license.
The MIT and Apache-2.0 texts ship in `LICENSES/`,
and `PROVENANCE.md` records the revision,
the original paths and every change.
`src/layout/zfs_cmd_t.rs` follows the same project's layout work but mirrors OpenZFS 2.4.4's union,
where its own copy mirrors 2.2.2.
Nothing is vendored:
this crate links no C library,
loads no CDDL code and starts no `zfs` program.

## Speed tests

`tests/time_grows_linearly.rs` times the codec and the name check through
`assert_time_grows_linearly` from `package/time-growth-with-input-size/core-rust`:
writing a list of many pairs through the builders and packing it,
reading a packed list of many pairs,
checking a long valid `zc_value` name,
and writing and reading a list of embedded lists.
All inputs are made in memory;
no test opens `/dev/zfs` or starts `zfs`.
The helper's bound is 8 (one pass lands near 4,
work for every pair near 16).

Measured on a rented Google Cloud `n2-highcpu-4` (4 vCPUs,
4 GiB) over five green runs,
how many times as long the larger input took for four times the input,
lowest to highest:

- reading a list:
  4.87 to 5.22
- writing a list:
  4.71 to 5.11
- lists inside lists:
  5.25 to 5.84
- checking a long name:
  3.78 to 3.98

Before `NvList::push` kept its name-to-position map,
writing a list measured 16.28 and 16.82 and lists inside lists 14.11 and 13.59,
and both failed the bound.

## The gate image of step 2

`gate.Containerfile` is the image this package's merge checks run in,
as the plan's "How it merges" names it:
the wrapper's gate base image,
the two lock-row tools (`file-enforcer` and `monochromatic-lint`),
and both crates' locked dependencies.
The browserslist tarballs an offline `file-enforcer check` reads are not this image's own layer.
They arrive with the base image,
which fetches every tarball `browserslist-data.lock.json` pins and checks each against the lock's sha512,
and which leaves them where that rule reads them
(`package/git-policy/cli/native-test-base.Containerfile`,
whose download program is `native-test-base/browserslist-data-download.py`).
Root's `$HOME/.cache/browserslist` is a symlink to the unprivileged home's copy.
The layer that downloaded the same two tarballs into this image was removed once the base carried them,
at `30431ecc14`.
`e2e/the-gate-image-serves-an-offline-check.check.ts` holds the image to that,
as "The control that the image serves an offline check" below says.
Its base is passed as `GATE_BASE_IMAGE`,
the tag the wrapper's resolver prints
(`pants --no-pantsd run //package/git-policy/cli:test.git-image`),
never typed in the recipe.
`build-gate-image.ts` is the repository file that assembles the build context the Containerfile reads
(the two lock-row archives,
checked against `chromapm.lock.json`'s sha256,
and the crate with its fuzz sidecar under `deps/`);
it prints the tag it built:

```text
pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:build.gate-image -- --tag <tag>
```

The build itself is bounded:
`podman build` has no weight,
CPU or process option,
so the build takes the shared container bound's memory,
CFS period and quota,
the size every container gets unless its task asks for another.

The checks run there as `podman run --rm --init --network none --cpus 4 --memory 4g --pids-limit 512`,
with no home folder,
no `/dev/zfs` and the worktree mounted read-only:
`cargo nextest run --release`,
Clippy with `-D warnings`,
`cargo fmt --check` for both crates,
`cargo doc` with `-Dwarnings`,
the sidecar's `cargo check` and Clippy,
`monochromatic-lint package/zfs`
and `file-enforcer check`.
The live tests are in that run and are reported as skipped:
they are `#[ignore]`d,
and the guest recipe is the only thing that runs them.
The package's `lint:types` task is two halves:
`lint:types:crate` (`cargo check` and Clippy,
which the image runs) and `lint:types:tooling` (`tsrs --noEmit`,
which needs the repository's `node_modules` and so cannot run in the `--network none` container;
it runs on the host).
The Dylint closure rule (`rust/avoidable-closure`) is **not checked**:
that image has no `cargo dylint`,
so the linter prints its skip for this package as it does for every package.

### The control that the image serves an offline check

`e2e/the-gate-image-serves-an-offline-check.check.ts` holds the image to the data.
The package's `test:gate-image` task runs it alone:
its `_dependency_build.gate-image` dependency builds the image first,
and the check starts that image with `--network none`.
The `test:tooling` task runs every other host-side check and neither the gate-image check nor the image build,
so a `test` or `test:tooling` run that changed no image input builds no image.
Because `test:gate-image` needs `podman`,
it is one of the container test tasks
(`ci-push-checks-container-tests-targets.ts`,
which takes a `test` word and a `//:podman` step).
The nightly `container-tests` job of `.github/workflows/push-checks.yml` runs it when a changed path reaches it
(`ci-push-checks-container-tests-selection.ts`):
any path under this package,
which includes `gate.Containerfile`,
`build-gate-image.ts` and `gate-image-tag.ts`,
the fuzz sidecar it copies,
the wrapper base image files it builds on,
the two lock rows of the image tools,
and its declared invalidation sources.
`ci-push-checks-container-tests-times.data.ts` sizes its shard,
using the default until a run on GitHub measures it.
A manual push-checks run that names `container-tests` runs every such task at once.
Each arm gets a fixture tree of its own holding the repository's own `browserslist` rule,
copied byte for byte out of `file-enforcer.config.jsonc`,
beside `.browserslistrc` and `browserslist-data.lock.json`.
In the first arm,
as the image stands,
`file-enforcer write` and then `file-enforcer check` resolve that rule out of the cache and exit 0.
In the second arm `HOME` names an empty folder,
which is the state an image whose base carries no such data gives,
and the same rule fails with `browserslist-fetch-failed` naming a tarball the lock pins.
The second arm is what makes the first mean anything:
an image that cannot serve the check fails the first arm,
and the second shows that the same command does fail when the data is absent.
A third reading lists `/root/.cache/browserslist` inside the image,
and holds that it names each tarball after the digest the lock pins.
Because the `test:gate-image` task builds the image,
that task needs `podman`
and `test:tooling` does not.
The image build needs the network when the base image or this recipe is new to the host.
A run that already built the image starts that copy instead,
by running the check itself with `--image <reference>`.
The round that ran those checks records their summaries,
the bounded fuzz smoke and the guest run in
[`doc/step-2-merge-checks-2026-11-19.md`](doc/step-2-merge-checks-2026-11-19.md),
and the live arms' measured values in [`doc/guest-measurements-2026-11-19.md`](doc/guest-measurements-2026-11-19.md),
and the gate arm's two header lengths in
[`doc/gate-arm-header-lengths-2026-11-26.md`](doc/gate-arm-header-lengths-2026-11-26.md).

## Layout of the Rust sources

`pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:format.rust` lays the Rust out as the root `rustfmt.toml` says,
with the `rustfmt` of the toolchain `chromapm.lock.json` names,
and `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:format.rust.check` is the check,
which changes nothing.
The check is part of `lint.types`.
No check that a push starts runs a task of this package,
so run `lint.types` before a push.
Words after `--` do not reach these two tasks.

## Using it

```text
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;

let device = ZfsDevice::open()?;                                 // /dev/zfs
device.clone("pool/clones/work", "pool/checkout@origin", None)?; // ZFS_IOC_CLONE
let identity = device.objset_stats("pool/clones/work")?;         // stats + properties
let own = device.snapshot_list_next("pool/clones/work", 0)?;     // None at the end
```

A crate that only builds requests calls `snapshot`,
`clone` and the other constructors and reads the same fields without a device,
which is what the device-free tests do.

The device-free tests and the host-side tooling checks run through `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test` on the host,
the gate image and its offline check through `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device:test.gate-image`,
while this step's gate runs the crate checks inside the wrapper's gate container image,
and the bounded fuzz smoke through `pants --no-pantsd export-codegen //package/zfs/request-to-openzfs-kernel-device.fuzz:smoke`.
