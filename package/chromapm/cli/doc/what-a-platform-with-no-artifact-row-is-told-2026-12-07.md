# A platform with no artifact row is told the state and a step that settles it

Recorded 2026-12-07T20:29:09-05:00.
Unapproved and non-final:
the round that wrote this did the work and checked it;
the owner declares completion.

## What the sentence said before

`artifact_for_host` printed one sentence when the lock held no row for the running host's platform:

> the toolchain lock has no artifact for `<tool>` on `<platform>`;
> run `<update>` on a machine that resolves it,
> or add the platform to the plan

The source wrote its three substitutions as `{}` in one `format!` call;
the names in angle brackets above stand for them,
in the words they print.

Neither clause could settle that state.

`update` writes the same lock wherever it runs:
which rows a release gets is read from that release's asset names and from the platform id,
never from the host (`src/toolchain/update_github_assets.rs`,
the guard in `score`,
and `src/toolchain/update_github.rs`,
the loop over `LINUX_PLATFORMS`).
So no machine resolves a row a release does not name.

And the plan has no field that adds a platform:
every downloaded tool is recorded for the four Linux platform ids only
(`src/toolchain/update_resolve.rs`,
`LINUX_PLATFORMS`),
and a lock row keyed by any other id is refused when the lock is read
(`src/toolchain/model_decode/the_artifacts_and_their_digests.rs`).

## The states that reach the sentence

- The host's platform is one of the four the lock records,
  and the entry's release carries no asset the chooser takes for it:
  a `-musl` platform where no asset's name says `musl`,
  a CPU the release ships no build for,
  or an `options.asset` glob that matches none of the names it does carry.
  A glob cannot add a name,
  so it is not the way out.
- The host's platform is not one of the four,
  where no plan and no release can write a row.

A third shape,
an entry with no artifact rows at all,
is reachable only through a route that reads no artifact row,
and those routes never call this function.

## What the sentence says now

Stated on 2026-12-08T01:57:43-05:00 from `the_no_row_refusal` in
`src/toolchain/install_support/the_artifact_row_of_this_host.rs`,
and from the controls that carry out every step it prints
(`src/toolchain/install_support/the_steps_the_refusal_prints_tests.rs`).
Its first line names the tool and the platform;
the parts after it depend on the arm the platform is in.

- A platform the lock records whose release carries no build it can take.
  It is told the four ids a lock records
  and the rule that left the row out.
  A `-musl` platform's row needs an asset whose name says Linux,
  this CPU
  and `musl`.
  Any other recorded platform's row needs an asset whose name says Linux
  and this CPU.
  It is told the kinds of name the chooser also drops,
  that no other machine gives the platform a row the release does not name,
  and what an `options.asset` glob can and cannot do.
  Then the steps:
  the named `update` alone,
  for a request that names a range;
  the version,
  written into the entry's `request`,
  then that `update` and an install;
  for a `-musl` platform of one of this repository's tools,
  the build from a checkout
  (the section "What the `musl` arm says after the release choice of 2026-12-13" records what replaced it);
  the `cargo:` request with `cargo-binstall`;
  a `npm:`,
  `pipx:` or `go:` request,
  only where the plan's manager row can install on that platform;
  and deleting the entry.
  Two edits are named as no steps:
  a program placed by its own installer or by the system package manager,
  and a new entry added beside the refused one.
- A platform the lock never records.
  It is told the four ids,
  that the lock can hold no row for it whatever a release names,
  that no other machine settles it,
  and a glob clause of its own:
  no name a pattern matches gives that platform a row.
  It is printed no version step and no `update`,
  because none can settle that state,
  and no `npm:`,
  `pipx:` or `go:` form,
  because each of those starts a row of the plan,
  and that row's own install is refused here.
  It is printed the `cargo:` request with `cargo-binstall`,
  each manager form as a step that is not one and the row it needs,
  and the ends its state has,
  which depend on the host's family.
  On a host of a family the lock's rows are not for,
  the ends are the entry's `os` set to a family list that host is not in,
  after which the install writes the lock with the entry still in it and its new `os`,
  or the entry deleted,
  after which the next install writes the lock without it.
  On a Linux host whose CPU the lock never records,
  the plan has no field that leaves out one CPU of a family,
  so the sentence prints no `os` value at all,
  and the two ends are the entry deleted,
  after which the next install writes the lock without it,
  or a build of the program for that CPU,
  which gives the machine the program and leaves the entry refused.

The `os` example that arm prints takes the family from the platform id's first segment,
never from a fallback:
a macOS host is left out by `"os": ["linux"]`,
and so is a Windows host,
and so is a host whose family the plan cannot name (`freebsd`),
because an entry that carries an `os` list applies only to the families that list names.
A Linux host is printed no `os` example at all:
a list without `linux` leaves every Linux machine that reads the plan out of the entry,
so no value of the field leaves out one CPU of that family.

This arm's account is restated on 2026-12-08T04:44:38-05:00 from the same function,
and from the control that now runs on `linux-riscv64`
(`the_arm_no_lock_records_on_a_linux_cpu_says_the_plan_cannot_leave_out_one_cpu_and_names_the_two_ends_the_state_has`).

## The repetition a host the lock never records meets

On a host the lock never records,
`install` prints that whole block once for each tool whose route reads an artifact row
and whose `os` field names the host's family:
on a macOS host that is the 33 such tools the lock holds with no `os` field,
and on a Linux host whose CPU the lock never records it is those 33 and the 7 whose `os` is `["linux"]`,
so 40,
and the one fact that differs between the blocks is the tool's name in the first line.

## The step a control shows working

`src/toolchain/update_resolve_tests.rs`,
`a_pinned_version_whose_release_names_a_musl_build_gives_a_musl_platform_its_row`
stages a stand-in release whose names say `musl` for both CPUs against one that names none,
and shows both `musl` rows appearing once the plan's request names the version whose release carries them.
The reason the pin is what does it:
an exact request the lock already holds keeps its own rows,
and a version the lock does not hold is looked up like any other request
(`src/toolchain/update_resolve.rs`,
`resolve_origin`).

## The keys this state has already taken out of the lock

Measured with this command from the repository root:

```sh
python3 -I -c 'import json;l=json.load(open("toolchain.lock.json"));r=[(t,p) for t,x in l["tools"].items() if str(x.get("request","")).startswith("github:") for p,a in (x.get("artifacts") or {}).items() if p.endswith("-musl") and "musl" not in str(a.get("url","")).rsplit("/",1)[-1].lower()];print(len(r),"keys of",len({t for t,_ in r}),"tools")'
```

- At `8587b3ab04` (2026-12-07T19:53:37-05:00) it answered `43 keys of 22 tools`.
- At `a2e09e1d9d` (2026-12-07T20:07:33-05:00,
  `chore(toolchain): lock monochromatic-search-shadow 0.2.3-alpha.8`)
  a real lock step ran under the rule and the count fell to `41 keys of 21 tools`:
  `cargo:monochromatic-search-shadow` lost `linux-arm64-musl` and `linux-x64-musl`,
  because its release names an aarch64 and an x86_64 gnu tarball and nothing that says `musl`.
- At `9fcaf690cb` (2026-12-08T01:27:23-05:00) it answered `37 keys of 19 tools`.
  Two of them are the pinned `github:ggml-org/llama.cpp@b9829`'s:
  its `linux-arm64-musl` row points at `llama-b9829-bin-ubuntu-arm64.tar.gz`
  and its `linux-x64-musl` row at `llama-b9829-bin-ubuntu-x64.tar.gz`.
- At `e9bd07060b` (2026-12-08T01:49:16-05:00,
  `chore(toolchain): daily update of the repository toolchain lock`)
  the whole plan was resolved by a live lock step and the count fell to `2 keys of 1 tools`.
  Every floating request's pre-rule key went,
  and the two that remain are that pin's,
  because an exact request the lock already holds keeps every row it holds.

So the state is no longer only a prediction:
a run of the repository's own lock step has written a lock
whose `musl` keys are gone for a tool a person may install on a `musl` machine.
The rows that remain under a `musl` key whose asset name says no `musl` are not all the guard's,
because the `musl` guard is the `github:` resolver's own.
A `github:` request gives a `musl` platform a row only where the release names a `musl` build,
so a release naming none leaves both `musl` keys out;
the Zig resolver and the Android SDK and conda resolvers give a `musl` platform the glibc platform's file
(`src/toolchain/update_go_zig.rs`,
`src/toolchain/update_android_conda.rs`),
so their rows are written by those resolvers and no `update` takes them out.
For a `github:` request the request decides what the next `update` does with its pre-guard rows:
an exact request the lock already holds keeps every row it holds,
so `github:ggml-org/llama.cpp@b9829` keeps both of its `musl` keys while its request text is unchanged,
and a floating request's keys go on the next `update` that resolves that request.
The coordinating session chose the guard on 2026-12-07T11:20:03-05:00 with the owner's veto open,
and it is not an answer of the owner,
which the section "What is not measured" says of the same choice.

### The keys the `github:` scope does not count

The command in "The keys this state has already taken out of the lock" counts the `github:` requests alone,
so it does not count the rows the Zig resolver and the Android SDK and conda resolvers write.
The same test over every origin answers `12 keys of 6 tools` at `76f7e7f956`:

```sh
python3 -I -c 'import json;l=json.load(open("toolchain.lock.json"));r=[(t,p) for t,x in l["tools"].items() for p,a in (x.get("artifacts") or {}).items() if p.endswith("-musl") and "musl" not in str(a.get("url","")).rsplit("/",1)[-1].lower()];print(len(r),"keys of",len({t for t,_ in r}),"tools")'
```

- `llama.cpp`'s two,
  which an exact request the lock already holds keeps.
- Two each of `zig`,
  `android-sdk` and `conda:bubblewrap`,
  which their own resolvers write and no `update` takes out.
- `mpm`'s two,
  which point at one `py3-none-any` wheel
  (`src/toolchain/update_registry.rs`).
- `java`'s two,
  which point at `alpine-linux` builds
  (`src/toolchain/update_java_aws.rs`).

Neither the `mpm` rows nor the `java` rows are a glibc archive under a `musl` key,
so neither the exception nor the floating rule is about them.

Whether the program inside any archive those twelve keys name starts on a `musl` machine is what no run measured;
the section "What is not measured" says which archives were measured and what the rule rests on.

## What three archives were measured to do

Measured on 2026-12-08 from the lock's own rows,
with `podman run --rm --cpus 1 --memory 2G --pids-limit 128`
and the archive's folder mounted read-only in `docker.io/library/alpine:latest` (Alpine 3.25.0):

- `cmake` 4.5.1's `linux-x64` archive
  (`cmake-4.5.1-linux-x86_64.tar.gz`,
  sha256 `83b71181fb62b4fe8f26067a9321448572e7a43bd04ff6c7f54a24c33698f16d`) does not start:
  its binary asks for `/lib64/ld-linux-x86-64.so.2`,
  and the container answers `exec container process (missing dynamic library?) ...: No such file or directory`,
  and it exits 1.
  Alpine holds `/lib/ld-musl-x86_64.so.1`
  and no `/lib64` at all.
- `caddy` 2.11.9's `linux-x64` archive
  (`caddy_2.11.9_linux_amd64.tar.gz`,
  sha256 `5b8cb7faf8726a2028ad96a66e54e6e81e8f361bc6175e5d22bbd997cc5177fb`) starts and prints `v2.11.9`.
- `opentofu` 1.13.11's `linux-x64` archive
  (`tofu_1.13.11_linux_amd64.tar.gz`,
  sha256 `a1a6709a90d0e83a8ad8108df9a1aeec7e9d33127670e5a4ccbe244125a79e44`) starts and prints `OpenTofu v1.13.11`.

So a dynamically linked build against glibc does not start on a `musl` machine,
which is what the rule rests on,
and a static Go build does,
which is why the name alone is no answer.

## What is not measured

Whether the program inside any other archive this plan names starts on a `musl` machine:
`caddy` and `opentofu` are Go programs and a Go build without cgo is statically linked,
`cmake` is built against glibc,
the name says neither,
and the measurements above cover three archives and not the rest.
The rule refuses the platform rather than guess,
which the coordinating session chose on 2026-12-07T11:20:03-05:00 with the owner's veto open;
it is not an answer of the owner,
as this page first said
(`doc/handover/questions-for-the-owner.md`,
section "Four choices from the read-only rounds of 2026-12-07 on open tasks").
The control `a_release_that_names_only_the_other_libraries_assets_leaves_both_musl_keys_empty`
says that in its own doc instead of stating the glibc assumption as fact.

## What the `musl` arm says after the release choice of 2026-12-13

Added at 2026-12-13T07:22:28-05:00.
Unapproved and non-final:
the round that wrote it did the work and checked it;
the owner declares completion.

The project made the release choice at 2026-12-13T11:56:32+00:00
(`package/mpm-shadow/cli/doc/the-findings-of-the-read-of-0.2.7-alpha.42-routed-and-what-a-musl-build-of-the-four-shadow-tools-would-take-2026-12-07.md`,
section "Release candidates on both Linux architectures at 2026-12-13T00:55:14+00:00"):
releases of the four shadow tools carry static `musl` archives beside the GNU ones,
and the GNU archives,
the checksum and attestation checks
and the refusal of a missing archive stay.
The first versions and checks are in the
[release record](../../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md).
An existing lock can still select a version from before that release.

`the_no_row_refusal` changed with it,
in the arm for a `-musl` platform the lock records and one of this repository's tools publishes.
The build from a checkout is gone from the arm for a `-musl` platform the lock records:
`install` reads only this tool's version directory,
so a program built in a checkout's `target` folder gives the machine no row
and settles no refusal.
The arm prints a fact instead of a step:
a release of that tool carries a `musl` archive only where its build job in `.github/workflows/cargo-publish.yml`
listed that platform's `musl` target,
so a release published before its job did carries the GNU archives alone
and a pin to that version gives the platform no row,
while a release that lists the target is the one the version step above installs from.
The sentence still says this repository's crates are never compiled from a `cargo:` request,
which is the fact that keeps that registry form from being a build.

The build-from-checkout sentence a Linux CPU the lock never records is told stays,
in the arm for a platform no lock records:
the lock records four platform ids,
so no release can ever give such a host a row,
and that arm already says the build leaves the entry refused.

`src/toolchain/install_support/the_steps_the_refusal_prints_tests.rs`,
`the_own_tool_on_musl_is_told_its_row_comes_from_a_release_that_lists_one`,
carries every clause of the new sentence
and forbids `cargo build --release` on both CPUs.
The control that read the four shadow build matrices and failed when one gained a `musl` target
was removed with the claim it guarded:
the matrices gaining those targets is the state the four READMEs now describe.

The four READMEs' "The C library the Linux archive needs" sections name the two GNU archives' glibc 2.39 floor,
the two `musl` platforms a release is to carry static archives for,
and the condition that makes the second paragraph true of a release:
a `musl` archive exists only where that release's build job listed the platform's `musl` target,
so a release published before its job did carries the GNU archives alone,
and none of its archives starts on a `musl` machine.
`package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`
holds the four together,
accepts a matrix that carries the two `musl` targets,
and reports a third `musl` target,
a lost clause,
a lost record path,
and a README that keeps the old claim that no archive of the tool runs on a `musl` machine.
The section still cites `doc/decision/container-base-distro.md` for the glibc floor,
which the GNU archives keep.
