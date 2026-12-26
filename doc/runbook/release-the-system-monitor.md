# Release the system monitor

Use this to publish a GitHub pre-release of the system monitor (`package/system-monitor/app`,
program `monochromatic-system-monitor`),
or to rehearse one.
The reasons are in [the decision](../decision/system-monitor-releases.md).
The workflow is `.github/workflows/system-monitor-release.yml`,
built like the IDE's,
and [the IDE's runbook](release-the-ide.md) explains the failures the two share.

A published release can never be changed.
A broken one is only followed by a higher version.

## Rehearse

A dry run builds,
packages and checks every file,
keeps the files for one day,
and prints the notes and the command that would publish.
It creates no tag and no release.

```sh
# from the repository root
gh workflow run system-monitor-release.yml --ref main --field dry-run=true
gh run list --workflow system-monitor-release.yml --limit 1
```

## Check the files on a real computer

The computers that build a release have no graphics card and no ZFS pool.
So before a version is published,
start the archive of a dry run on a computer that has both:

```sh
# in a new, empty folder
gh run download <run> --repo Aquaticats/Monochromatic --name asset-linux-x64
tar --extract --gzip --file system-monitor-<version>-linux-x64.tar.gz
./system-monitor-<version>-linux-x64/bin/monochromatic-system-monitor
zfs list -d 0 -o name,used,available
```

- The window opens and its graphs move.
- The used space of each pool is the one `zfs list` gives.

## Publish

```sh
# the version that is on main and has no release yet
gh workflow run system-monitor-release.yml --ref main --field dry-run=false
```

A new version needs no such command:
raise `version` in `package/system-monitor/app/Cargo.toml`,
run `cargo update --workspace` in that folder,
because the build refuses a lock file that does not match,
and merge both files to `main`.
**That merge publishes the version**,
so rehearse and check the files on the branch first,
with `--ref <branch>` in place of `--ref main`.

The release runs the program's tests itself,
in the job `build (x64)`,
before it builds anything.
A failed test ends the release,
and nothing is published.

## After a release

- Correct "What is not tested" in `package/system-monitor/app/README.md` when somebody tested a part of it.
- The notes say that nobody has started the ARM64 build.
  Take that line out of `package/monorepo-task/core-exec/src/system-monitor-release-notes-text.ts` once somebody has.
