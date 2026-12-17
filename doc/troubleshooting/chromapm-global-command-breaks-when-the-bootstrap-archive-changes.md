# The global mpm-shadow command disappears after a repository upgrade

Note 2026-12-16T23:25:58-05:00:
`package/monorepo-task/core-exec/src/mpm-shadow-lock-install.ts` is now `package/monorepo-task/core-exec/src/chromapm-lock-install.ts`,
moved 2026-12-14 in `f6f0e0ef8b`.
`package/mpm-shadow/cli/src/toolchain/install_archive.rs` is now `package/chromapm/cli/src/toolchain/install_archive.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/launcher_source.rs` is now `package/chromapm/cli/src/toolchain/launcher_source.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

On this workstation the global command failed with status 127 immediately after a lock check upgraded
`mpm-shadow` from `0.2.7-alpha.45` to `0.2.7-alpha.46`.
The global plan does not declare `mpm-shadow`.
Its installed link pointed through the repository store's `current` into a folder named for the previous archive.
The new binary ran directly.
The old global name was also the executable of the global [cleanup service][watcher].

## Root cause

`package/mpm-shadow/cli/src/toolchain/install_archive.rs` gives published programs stable names.
For a release containing a versioned directory,
`link_stable_programs` adds a relative link to its program at the root of the staged version.
The [launcher investigation][launcher] explains why repository launch records need that name.

The first installer lives in `package/monorepo-task/core-exec/src/mpm-shadow-lock-install.ts`.
Before `dd8cd249fb` it wrote the completion marker without adding the entry.
The global exposure for an undeclared shadow is a direct symbolic link.
The search in `package/mpm-shadow/cli/src/toolchain/launcher_source.rs` found only the nested program.
That left a release name **after** `current` in the global link.
Changing `current` took away that name even when both archives were still on disk.
The automatic repair for a repository's launcher record never runs on a direct symbolic link.

The TypeScript installer now creates a relative `mpm-shadow` entry before the completion marker.
A program already at the archive root stays a regular file.
If a directory occupies the name,
the installer discards its staging folder and reports the archive and the failing operation.
It never replaces an existing entry to make the link.

## Verification at 2026-12-13T05:58:28+00:00

Codex checked Linux x86-64.
These results await owner review.

- In a disposable home with released binaries from `.44` and `.45`,
  repointing `current` to the same version kept the global command working.
  Pointing it at the other version returned status 127 through the link while each binary still ran directly.
  Global service installation refused the missing command.
  A frozen global install repaired it.
- Commit `aa512fcb8b` first failed with `ENOENT` reading `current/mpm-shadow`.
  The occupied name in `a5220a8e9f` exposed a raw `EEXIST` stack.
  After `318ed82f0a` all 39 named cases of `mpm-shadow.unit.test.ts` passed.
  These included both failures of the replacement rename,
  a concurrent successful publication,
  a flat archive and the occupied name.
  The package type check and Oxlint on both edited files passed.
- A loopback server supplied the published `.45` and `.46` archives to the built task in a disposable home.
  The test checked the archive digests against the respective locks and used an empty global plan.
  After the upgrade the first version was gone.
  The global link had the same inode and target and ran the new version.
  The global service writer succeeded with `--no-enable`.
  A further command reused the installed copy.
  The server counted one request per version.

## Verified workarounds

A global link made before the fix can still name the previous directory on its first upgrade.
From a checkout with the new lock,
refresh the affected scope.

```sh
# From the repository root with an existing global plan and lock
mise run chromapm:install -- --global --frozen-lockfile
```

This rebuilt the workstation's link through `current/mpm-shadow` and checked 60 unchanged global tools.
The repository's frozen install checked 69.
Neither working lock changed.
Both paths ran `.46` and resolved to the same binary as the verified release.
This command can install missing tools and request cleanup for that scope.

## What does not work

Retaining the previous version directory leaves the global link looking inside the new one.
A repository install alone has no responsibility for the global link.
The upgrade test deliberately leaves the global link alone after its creation to check the durable fix.

## Upstream filing artifact

Both installers belong to this repository.
There is no third-party defect to file.

[launcher]: chromapm-launcher-names-a-deleted-release-folder-after-a-newer-install.md
[watcher]: chromapm-successful-installs-stop-the-cleanup-watcher.md
