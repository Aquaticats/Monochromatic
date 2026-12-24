# What makes one build of the container tests four gigabytes

Status:
unapproved and non-final.
The split of one fresh build is measured.
What each part is good for,
the changes tried,
and the wrapper comparison are
still missing.

## How the build was made

One copy of the package and its path dependencies was built in the scratch folder
with the mandated build directory:

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
cd package/git-policy/cli.container-tests
CARGO_BUILD_BUILD_DIR=/mnt/encrypted/temp/agent/build-of-what-makes-one-container-tests-build-four-gigabytes \
  cargo build --locked --offline --jobs 4
```

The first build took 269 s.
Cargo 1.103.0-nightly (09f5d233d 2026-12-22) reported
`Finished dev profile [unoptimized + partial debuginfo]`.
`cargo metadata --no-deps` counts 70 bin targets,
180 integration test targets
and one library target.
The build compiled the library and the 70 programs under `src/bin`.
It compiled none of the 180 test files under `tests/`.

## Where the 4 GB are

All sizes below are allocated KiB from `du -sk` on the `/mnt/encrypted` build
directory,
which does not compress.
The whole build folder is 7,324,548 KiB (7.0 GiB),
its apparent size is
7,304,587 KiB.
On this computer's compressed Btrfs,
the same bytes take about half that,
which is the 3.4 to 4 GB the owner list recorded per new worktree.

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
# from inside the build directory
du -sk . debug/incremental debug/build
du -sk debug/build/git-policy-cli-container-tests
du -sk debug/build/monochromatic-git-policy-cli
du -sk debug/incremental/* | sort -n
du -sk debug/build/*/*/out | sort -n
readelf --section-headers --wide target/debug/<program> | rg '\.debug_'
```

The split by cause:

- The 70 programs under `src/bin`,
  in
  `debug/build/git-policy-cli-container-tests/*/out`:
  4,927,156 KiB (67%).
  - 44 large programs take 99 to 111 MiB each,
    about 4.7 GiB together.
  - 26 small stand-in programs take 4 to 6 MiB each,
    about 0.13 GiB together.
  - 90.1% of the 70 executables' bytes are DWARF sections:
    `readelf --section-headers --wide` sums 4,547,511,438 bytes of `.debug_*`
    in 5,047,737,864 bytes of executables.
    `.debug_str` alone is 1.79 GB,
    `.debug_line` 1.49 GB and `.debug_info` 0.70 GB.
- Incremental state in `debug/incremental`:
  1,448,048 KiB (20%).
  - `git_policy_cli` (package `git-policy/cli` as a path dependency):
    751,292 KiB.
  - The package's own library:
    273,380 KiB.
  - The 70 programs:
    127,944 KiB.
  - Other path dependencies:
    292,436 KiB.
  - `build_script_build`:
    2,996 KiB.
- Dependency outputs in `debug/build`:
  942,276 KiB (13%).
  - rlib and rmeta outputs of all dependency crates:
    880,632 KiB,
    of which `monochromatic-git-policy-cli` is 268,376 KiB.
  - Dependency build-script outputs:
    53,908 KiB.
  - Fingerprints of both:
    7,736 KiB.
- The package's own library outputs
  (`libgit_policy_cli_container_tests.rlib` 64 MB and `.rmeta` 16 MB):
  79,040 KiB (1%).
- The package's unit fingerprints:
  1,452 KiB.

The per-directory `du` sums above double-count 334 files that are hardlinked
between `debug/build/*/out` and `debug/incremental/*/final`
(for example `.pre-lto.bc` files and `metadata.rmeta`).
Those links total 73,424 KiB and the whole-folder `du` counts each inode once,
so the parts add up to the measured 7,324,548 KiB once that overlap is removed.
Directory blocks and root files make up the remaining few KiB.

The worktree's `target/debug` holds the same 70 executables as final artifacts.
On this scratch copy it is on compressed Btrfs and measures 1,467,033 KiB for
5.13 GB apparent.
On the host both directories share one filesystem,
so those executables are
hardlinks into `debug/build` and the owner list's folder size already counts them once.
