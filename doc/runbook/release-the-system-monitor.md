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

## Release

One run does everything.
It tests,
builds,
waits for you to check the files,
and then publishes exactly those files.

1.  Start it.
    For a version that is on `main` and has no release yet:

    ```sh
    # from the repository root
    gh workflow run system-monitor-release.yml --ref main --field dry-run=false
    gh run list --workflow system-monitor-release.yml --limit 1
    ```

    A new version needs no such command:
    raise `version` in `package/system-monitor/app/Cargo.toml`,
    run `cargo update --workspace` in that folder,
    because the build refuses a lock file that does not match,
    and merge both files to `main`.
    That merge starts the release.
    The version is one like `0.3.0-alpha.1` or `0.3.0`.
    An alpha needs no question to the owner,
    and a plain version does.
    GitHub shows both as pre-releases.
2.  Wait until the job `checked` asks for an approval.
    A failed test or build ends the run before that,
    and nothing is published.
3.  Check the files on a computer with a graphics card and a ZFS pool,
    because the computers of GitHub have neither:

    ```sh
    # in a new, empty folder
    gh run download <run> --repo Aquaticats/Monochromatic --name asset-linux-x64
    tar --extract --gzip --file system-monitor-<version>-linux-x64.tar.gz
    ./system-monitor-<version>-linux-x64/bin/monochromatic-system-monitor
    zfs list -d 0 -o name,used,available
    ```

    - The window opens and its graphs move.
    - The used space of each pool is the one `zfs list` gives.
4.  Approve or reject on the page of the run,
    or with these commands:

    ```sh
    # <id> is what the first command prints; state=rejected ends the run and publishes nothing
    gh api repos/Aquaticats/Monochromatic/actions/runs/<run>/pending_deployments --jq '.[].environment.id'
    gh api --method POST repos/Aquaticats/Monochromatic/actions/runs/<run>/pending_deployments \
      --field 'environment_ids[]=<id>' --field state=approved --field comment='The files were checked.'
    ```

The approval comes from the environment `system-monitor-release` in the settings of the repository.
**Without its rule the run would publish without stopping**,
so do not delete it.

## Try a change of the workflow

A dry run does the same without the approval,
keeps the files for one day,
and prints the notes and the command that would publish.
It creates no tag and no release.
It is for changes of the workflow and no step of a release:

```sh
# from the repository root
gh workflow run system-monitor-release.yml --ref <branch> --field dry-run=true
```

## After a release

- Take the pictures of `package/system-monitor/app/README.md` again when the window looks different
  ([how they are made](../../package/system-monitor/app/design/README.md#pictures)).
- Correct "What is not tested" in `package/system-monitor/app/README.md` when somebody tested a part of it.
- The notes say that nobody has started the ARM64 build.
  Take that line out of `package/monorepo-task/core-exec/src/system-monitor-release-notes-text.ts` once somebody has.
