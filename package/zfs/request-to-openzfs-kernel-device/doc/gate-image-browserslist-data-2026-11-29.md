# The gate image takes the pinned browserslist data from its base image

**Non-final,
by an agent,
unapproved.**
It records one round's measurements of the gate image of this package,
the removal of the layer that downloaded the pinned browserslist data into it,
and the control that now holds the image to serving an offline `file-enforcer check`.
The owner declares the work complete,
and nothing here is approved.

## What the recipe said, and what it does now

`gate.Containerfile` used to carry one layer that downloaded two npm tarballs with
`curl --fail --silent --show-error --location` into `/root/.cache/browserslist`,
then checked them against two sha512 digests typed into the same line.
The comment above that layer said it would leave once the wrapper's gate base image carried the data,
and that branch merged at `30431ecc14`,
on 2026-11-19.
This round removed the layer.
The recipe now holds the wrapper's base image,
the two lock-row tools,
and the two crates' locked dependencies,
and no download of its own:
`registry.npmjs.org`,
`sha512sum` and any 128-digit digest count zero occurrences in the file.

The digests the layer carried were the lock's own,
so nothing it verified disagreed with `browserslist-data.lock.json`:
`caniuse-lite` `1.0.30001820` and `node-releases` `2.0.62` are the versions the lock pins,
and the two file names were the hex of the lock's sha512 digests.
Two things were still wrong with the layer:

- `--location` follows a redirect,
  and the reader of that cache refuses one
  (`package/browserslist/core-rust/src/fetch.rs`).
  The base image's own download program refuses one too,
  for that reason
  (`package/git-policy/cli/native-test-base/browserslist-data-download.py`).
- It held a second hand-typed copy of two versions and two digests,
  where `browserslist-data.lock.json` is the one source of both.

## What the base image holds

The base was already built on this host when the precondition run started,
which `mise run //package/git-policy/cli:test:git-image` answered on 2026-11-29T19:18:09-05:00:

```text
Found the gate base localhost/git-policy-native-test-base:f13681d171c4-824cc0542b92 (7722ecd8adce7cbac7cdfbe1a8cc70a9914fa15f89b5a97ef842731155d5e4ec) on docker.io/cachyos/cachyos-v4:latest (f13681d171c4a484c9acb93c13eedb815ebaa6eefe3158d632d47bb668052e41)
```

A container started from that image with `--network none` reported:

```text
HOME=/root
root home (getent): /root
network: curl: (6) Could not resolve host: registry.npmjs.org
no answer (6)
/root/.cache:
drwxr-xr-x 2 root root  3 Nov 29 23:25 .
drwxr-x--- 4 root root  3 Nov 29 23:25 ..
lrwxrwxrwx 1 root root 32 Nov 29 23:25 browserslist -> ~/.cache/browserslist
readlink of /root/.cache/browserslist: ~/.cache/browserslist
the tarballs:
total 394
drwxr-xr-x 2 1000 1000      4 Nov 29 23:25 .
drwxr-xr-x 3 1000 1000      3 Nov 29 23:25 ..
-rw-r--r-- 1 1000 1000   6142 Nov 29 23:25 03412afaa543408f7b21b003ea0fc7ae222ebf6e7a7a5f4df04c05e3ec6a278f69c2b7516297424a62e4d2c3b82377e74ba869604e6fdb607bdc193e580ac4a1.tgz
-rw-r--r-- 1 1000 1000 349328 Nov 29 23:25 81f583e8cc6a542a803b098e0df65fec37215af96b03e49174d5fb71e2df837c51a9ee6cb238e917b120b250bfd2d88b88d4da8dd68d37fabc73fe6effb1b3f3.tgz
the sha512 of each tarball:
03412afaa543408f7b21b003ea0fc7ae222ebf6e7a7a5f4df04c05e3ec6a278f69c2b7516297424a62e4d2c3b82377e74ba869604e6fdb607bdc193e580ac4a1  /root/.cache/browserslist/03412afaa543408f7b21b003ea0fc7ae222ebf6e7a7a5f4df04c05e3ec6a278f69c2b7516297424a62e4d2c3b82377e74ba869604e6fdb607bdc193e580ac4a1.tgz
81f583e8cc6a542a803b098e0df65fec37215af96b03e49174d5fb71e2df837c51a9ee6cb238e917b120b250bfd2d88b88d4da8dd68d37fabc73fe6effb1b3f3  /root/.cache/browserslist/81f583e8cc6a542a803b098e0df65fec37215af96b03e49174d5fb71e2df837c51a9ee6cb238e917b120b250bfd2d88b88d4da8dd68d37fabc73fe6effb1b3f3.tgz
```

Both names are the hex of the digest the lock pins,
which this reads out of `browserslist-data.lock.json` itself:

```text
caniuse-lite	1.0.30001820	81f583e8cc6a542a803b098e0df65fec37215af96b03e49174d5fb71e2df837c51a9ee6cb238e917b120b250bfd2d88b88d4da8dd68d37fabc73fe6effb1b3f3
node-releases	2.0.62	03412afaa543408f7b21b003ea0fc7ae222ebf6e7a7a5f4df04c05e3ec6a278f69c2b7516297424a62e4d2c3b82377e74ba869604e6fdb607bdc193e580ac4a1
```

So the base image serves the data the lock pins,
which is the precondition the removed layer was waiting for.

## The image without the layer

`mise run //package/zfs/request-to-openzfs-kernel-device:build:gate-image` built it on the same base,
in 1m57.581s,
the wall time `time` printed inside the scope that ran it:

```text
COMMIT localhost/zfs-request-to-openzfs-kernel-device-gate:zfs-step-2-live-requests-2026-11-19
--> e0eb02d813f1
Successfully tagged localhost/zfs-request-to-openzfs-kernel-device-gate:zfs-step-2-live-requests-2026-11-19
```

Its nine steps are the base,
the two binaries,
the two crates,
the two registry caches those crates need,
and the two `--version` checks.
The image the same tag named before this round had one step more.
That step was the download.

## The control

`e2e/the-gate-image-serves-an-offline-check.check.ts` is the package's own check,
and it fails when the image cannot serve the offline check.
`test:tooling` runs it last,
after `depends = ["build:gate-image"]` has built the image.
(Since 2026-12-26 the package's `test:gate-image` task runs this check alone and builds the image;
`test:tooling` runs the other host-side checks and builds no image.
See the package README,
"The control that the image serves an offline check".)
It starts the image in a container with `--network none` and the shared container bounds,
resolving the repository's own `browserslist` rule,
whose text it copies out of `file-enforcer.config.jsonc` rather than restating it,
beside `.browserslistrc` and `browserslist-data.lock.json`.
Two arms follow:

- As the image stands,
  `file-enforcer write` and then `file-enforcer check` must exit 0,
  the output must hold what the rule resolved,
  and the image's own `/root/.cache/browserslist` must name each tarball after the digest the lock pins.
- With `HOME` pointed at an empty folder,
  the same rule must fail,
  and its failure must be `browserslist-fetch-failed` naming a tarball the lock pins.

The second arm is the positive control,
because it shows that the first arm's command does fail when the data is absent.
The refusal the second arm reads was measured before the arm was written,
in the same image with `--env HOME=/an-empty-home`:

```text
{"schemaVersion":1,"sequence":0,"type":"error","code":"browserslist-fetch-failed","message":"rule browserslist-targets: request to https://registry.npmjs.org/caniuse-lite/-/caniuse-lite-1.0.30001820.tgz failed: client error (Connect): dns error: failed to lookup address information: Temporary failure in name resolution","hint":"the pinned tarballs are fetched once into the user cache; connect to the network and rerun","path":"browserslist-data.lock.json","rule":"browserslist-targets"}
```

The first arm's reading was measured the same way.
A container started from that image without the `HOME` override opened exactly the two tarballs of that cache,
as `strace --trace=openat` recorded:

```text
openat(AT_FDCWD, "/root/.cache/browserslist/81f583e8cc6a542a803b098e0df65fec37215af96b03e49174d5fb71e2df837c51a9ee6cb238e917b120b250bfd2d88b88d4da8dd68d37fabc73fe6effb1b3f3.tgz", O_RDONLY|O_CLOEXEC) = 7
openat(AT_FDCWD, "/root/.cache/browserslist/03412afaa543408f7b21b003ea0fc7ae222ebf6e7a7a5f4df04c05e3ec6a278f69c2b7516297424a62e4d2c3b82377e74ba869604e6fdb607bdc193e580ac4a1.tgz", O_RDONLY|O_CLOEXEC) = 7
```

What the control does not do:
it does not prove where the data in the image came from,
so it would also pass for an image that downloaded the data in a layer of its own.
That is what the recipe's own text is for,
and removing the layer is what this change is.

## The two lock-row archives are a different download

`build-gate-image.ts` still downloads the two `toolchain.lock.json` archives with `curl --location`.
That is not the defect the browserslist layer had,
and this round left it alone:

- The URL is a GitHub release asset,
  `https://github.com/Aquaticats/Monochromatic/releases/download/...`,
  and GitHub answers it with a `302` to `release-assets.githubusercontent.com`,
  measured on 2026-11-30T00:10:44Z:

  ```text
  curl-no-follow redirects=0 status=302
  curl-redirects=1 final=https://release-assets.githubusercontent.com/github-production-release-asset/... status=200
  ```

  Without `--location` that archive would never be fetched.
- Nothing in the path refuses a redirect:
  the reader is `sha256sum` against the lock's `sha256`,
  then `tar`,
  so a redirect can only deliver bytes that match the lock,
  or a build that refuses them.

## What this round did not do

- No record under this package's `doc/` said the image downloads the data,
  so no dated record was amended.
- It did not rebuild the base image,
  and it changed nothing about it:
  the data's home is the base's own layer,
  which `package/git-policy/cli/native-test-base.Containerfile` states.
- It ran no guest,
  published nothing and dispatched no workflow.
