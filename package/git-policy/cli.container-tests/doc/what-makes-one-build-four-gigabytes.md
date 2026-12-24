# What makes one build of the container tests four gigabytes

Status:
unapproved and non-final.
Only the split of one existing build folder is measured so far.
The fresh build,
the changes tried,
and the comparison with the wrapper's
other packages are still missing.

## Where the 4 GB are

The folder measured is `~/.cargo/build/cc/c3e2298a007b60`,
which the owner list names as the build folder of
`package/git-policy/cli.container-tests/Cargo.toml` in the worktree
`music-player-desktop-a-rescan-never-holds-up-the-music`.
It was read only.

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
du -sk ~/.cargo/build/cc/c3e2298a007b60
du -sk ~/.cargo/build/cc/c3e2298a007b60/debug/incremental \
  ~/.cargo/build/cc/c3e2298a007b60/debug/build
# 3437008 total
# 2476667 debug/incremental
# 960306 debug/build
```

`du -sk` reports allocated kilobytes on this Btrfs filesystem,
which compresses the files.
The apparent size (`du --apparent-size -sk`) of the same folder is
7,100,740 KiB.

The split by cause (allocated KiB):

- Incremental state:
  2,476,667 KiB (72%).
  - `debug/incremental/git_policy_cli-*`:
    2,067,528 KiB,
    in six folders with six different unit hashes.
  - Other path-dependency crates:
    407,113 KiB.
  - `build_script_build`:
    2,026 KiB.
- Dependency outputs in `debug/build`:
  960,306 KiB (28%).
  - `monochromatic-git-policy-cli`:
    417,469 KiB,
    in six units (five with an `.rlib` and an `.rmeta`,
    one with `.rmeta` only).
  - All other crates:
    542,822 KiB.
  - The package's own unit does not appear in this build folder.
    Its final artifacts were in the worktree's `target/`,
    which is gone.
