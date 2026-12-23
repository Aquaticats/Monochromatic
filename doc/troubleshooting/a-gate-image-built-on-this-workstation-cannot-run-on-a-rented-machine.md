# A gate image built on this workstation cannot run on a rented machine's CPU, so a container proof that runs there builds its own image

Status:
incomplete and unapproved;
the owner declares completion.

Recorded 2026-12-03T04:00:00+00:00 by the round on issue 6286,
whose brief moved the Git wrapper's reload proof into a rented machine.

## Symptom

A container of this workstation's gate image
(`localhost/git-policy-native-test:gpc-gate-wrapper-next-alpha-on-29d6cbedc4-20261201T041251-0500`,
4,375,833,152 bytes,
built here on 2026-12-01)
whose init is systemd exits 255 about a tenth of a second after it starts on a rented `c3-16-flex` machine.
Its console holds one line and nothing else:

```text
Failed to set RLIMIT_CORE: Operation not permitted
```

Afterwards `podman exec` answers
`Error: can only create exec sessions on running containers: container state improper`,
and the container's `State` reads `"ExitCode":255` with `Error:""` and `OOMKilled:false`.

The same image's own shell says why,
in a container of the same image on the same machine:

```text
$ podman run --rm --entrypoint=/bin/sh <image> -c 'echo hello'
/bin/sh: CPU ISA level is lower than required
```

while `/bin/true` and `/bin/ls` of that image run.

A proof whose machine is such a container therefore fails before any step of it runs:
the wrapper's reload proof stopped at
`NativeVerificationError: the container gpc-reload-proof-31827-1796264813 never brought its system manager up`
after 240 readiness reads.

## What the machine is

The rented machine is an `AMD EPYC-Milan Processor` with no `avx512f` in `/proc/cpuinfo`,
which is x86-64-v3.

The workstation's CPU resolves the base image to `docker.io/cachyos/cachyos-v4:latest`
(`bin/native-test-base.ts` reads the resolver `package/test-harness/core-matrix/src/bin/cachyos-image.ts`,
which answers the newest CachyOS image the host's CPU runs),
so the image it builds carries CachyOS v4 packages.

On the rented machine the same resolver answers `docker.io/cachyos/cachyos-v3:latest`,
and the image built there stands.

## The line that is not the diagnosis

`Failed to set RLIMIT_CORE: Operation not permitted` is printed by a container of the v3 image too,
which starts and answers `systemctl is-system-running` with `degraded`,
so that line alone says nothing about why a container died:
read the container's exit status and the image's own programs instead.

The engine on that machine is rootful (`podman info` answers `rootless=false`) and its session's hard core limit is zero;
a script that starts such a container raises it first (`ulimit -Hc unlimited`),
which every script of that round did.

## What to do

Build the image on the rented machine,
through the gate's own modules,
and never push the workstation's image there:

- `pull_the_base_with` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_pull.rs`,
  `ensure_the_base` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_derived.rs`
  and `build_the_test_image` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images.rs`
  are the gate's own steps (`package/git-policy/cli.container-tests/src/remote_verdict_program.rs`
  runs them in that order);
- or run the gate task `//package/git-policy/cli:native.rented.gate`,
  which does the same and then the suite and Clippy.

Measured on `zi-r1` on 2026-12-03,
on the tree of `main` at `27ebe57594`,
as root in the crate's folder with `CARGO_HOME`,
`RUSTUP_HOME` and `cargo` on `PATH`:

- the base:
  `CACHYOS-BASE docker.io/cachyos/cachyos-v3:latest`,
  derived `localhost/git-policy-native-test-base:176f5c6b3677-abdddb6d0877`,
  built in 22.51 seconds on the second attempt (the first had built it and then failed for want of `cargo` on `PATH`);
- the test image:
  `localhost/git-policy-native-test:development`,
  id `28deb78194e9001b51d5db7a316d22c46bc80acefe8c1927b206cc2f87b7f447`,
  the whole call 219 seconds;
- a container of it with the reload proof's own words
  (`--user=0 --cpus=2 --memory=8g --pids-limit=1024 --blkio-weight=10 --network=none --systemd=always --security-opt=label=disable --mount=.../machine-id:/etc/machine-id:readonly --entrypoint=/usr/lib/systemd/systemd`)
  stands,
  answers `degraded`,
  and prints the `RLIMIT_CORE` line.

An image loaded from a `podman save` archive of this workstation's gate image is 1,327,288,832 bytes and pulls no error
on the rented machine either:
the refusal is the image's CPU baseline,
not the transfer.

## What this record does not say

It does not identify which program prints the `RLIMIT_CORE` line on the v4 image,
and it does not measure whether any other control of the gate is affected by the CPU baseline:
the gate itself builds its image on the machine whose CPU runs it,
so nothing in this repository starts a
workstation-built image on a rented machine except a round that runs a container proof there by hand.
