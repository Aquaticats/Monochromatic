# What the Git wrapper and launcher spend on a background command

Codex measured this on 2026-12-14T00:30:03+00:00.
Pi on DeepSeek reviewed the startup paths.
These results are open for owner review.
The comparison starts at `8351f39fe2` and covers the Git changes in `f774726231` and the launcher changes in `2151da0eb4`.
The timed binaries carry the versions from the source tree before the release bump.

## Checking status on the workstation

For an editor or prompt,
use [one background invocation](../README.md#checking-status-in-the-background).
An ordinary interactive `git status` can save a refreshed index.
Leaving optional locks enabled for it lets other commands reuse that work.

The workstation ran Git 2.56.1 on a ZFS checkout.
The wrapper's directory of lock records contained more than 560,000 names.
The configuration file held 397,885 bytes including 1,627 branch sections.
The trials rotated the order of programs in each group,
captured output and checked the exit code,
standard output and standard error.
Each comparison included the same candidate binary twice under different labels.
The times include starting and waiting for the process.

- With `GIT_OPTIONAL_LOCKS=0`,
  `git status --short --untracked-files=no` took a median 138.336 ms on the original build and 29.600 ms on the candidate.
  All 32 pairs favoured the candidate.
  The median saving within pairs was 107.632 ms.
  The duplicate candidate took 28.497 ms,
  the explicit flag on the same candidate took 31.680 ms and native Git took 21.693 ms.
- The [trace controls](which-forwarded-commands-take-no-lock.md) explain the difference.
  A background status avoids reading the lock records.
  Ordinary status still takes the index lock in a fixture that needs a refresh.
  A mandatory write still checks locks.
- For `git rev-parse --is-inside-work-tree`,
  the baseline already included the optional lock and dependency changes.
  Borrowing the entries while checking `core.bare` saved a median 0.393 ms within 100 pairs.
  With the parser changes as well,
  the medians in another 100 pairs were 10.249 ms and 8.972 ms.
  The median paired saving was 1.252 ms.
  The duplicate took 9.006 ms and native Git took 5.699 ms.
  The two savings overlap.

The parser builds each key once and copies the first unquoted word as a slice.
It still checks escapes,
quotes,
comments,
NUL bytes and every entry that follows.
Filtering direct `core.bare` entries for discovery preserves their order for validation and keeps the checks on included files.

These are warm runs in one large checkout.
The size of the lock directory,
index state,
configuration and other activity affect the result.
The same background status in a small worker fixture took about 9 ms with either build.

## What the launcher adds

Each test used the same launch record format and the installed toolchain lock for that scope.
Hard links gave each launcher its own record.
The installed program under a disposable `current` link was either `/usr/bin/true` or the same Git candidate.
The test used a matching version and a separate copy of each path for the control.

- Over 160 runs per label with the 57,022 byte repository lock and `true`,
  median time fell from 1.382 ms to 1.164 ms.
  The median paired saving was 0.200 ms.
  The duplicate took 1.177 ms and invoking the target directly took 0.492 ms.
- With the 41,318 byte global lock and `true`,
  the medians were 1.210 ms and 1.096 ms.
  The median paired saving was 0.117 ms.
  The duplicate took 1.092 ms.
- Over 60 runs with the same Git candidate and `rev-parse --is-inside-work-tree`,
  the medians were 9.817 ms and 9.591 ms.
  The median paired saving was 0.254 ms.
  Running the candidate directly took 9.085 ms.

The launcher remains a hard link of mpm on the same file system.
Reading just the matching pin avoids building a JSON tree for all the installation settings.
The full reader still decides what to print on a mismatch.
Only a chain refusal needs to format the repair command.

## Which inputs take space

The x86-64 GNU release builds used the pinned Rust toolchain and a linker map.
The original Git executable occupied 35,293,416 bytes and the candidate occupied 35,268,344 bytes.
The original mpm occupied 6,152,056 bytes and the candidate occupied 6,171,160 bytes.
The launcher work trades 19,104 bytes in the shared executable for less work per launch.

The original Git executable held 23,917,927 bytes of machine code in `.text`.
The linker assigned 16,543,077 bytes of it to `git_policy_cli`.
The largest other contributions included 685,757 bytes for the package copy fixer,
681,503 for the Markdown parser,
511,133 for `rustls`,
501,085 for the linter and 497,625 for `regex_automata`.
The `forbidden_strings` input contributed 3,473,464 of the 5,460,220 bytes in `.rodata`.

A map charges inlined or generic code to its containing object.
These figures cannot predict the saving from deleting a feature.
The wrapper still needs its policy tables and TLS roots.
It now drops the unused Tokio `fs` and connector `webpki-tokio` requests.
The client supplies its own TLS configuration with `webpki-roots`.
The mpm crate requests `rustix/pipe` only in tests and retains process support for its installer.

## ThinLTO comparison

Keep the current Git release profile.
The experiment set `CARGO_PROFILE_RELEASE_LTO=thin` for the comparison builds only.
Both builds ran `cargo rustc --release --locked --offline --target x86_64-unknown-linux-gnu --bin monochromatic-git-policy-cli`
with a separate link map and target directory.
The original tree built in 113.793 seconds with the default profile and 105.651 seconds with ThinLTO.
Both used 12 jobs with downloaded dependencies and empty build directories on the same worker at the same time.
CPU time including kernel work was 870.704 and 849.397 seconds respectively.
Shared hardware makes the elapsed times unsuitable for choosing a faster build.
Rebuilds reused those directories.

On the Git candidate ThinLTO reduced the executable to 34,933,952 bytes.
The following measurements used one OVH `c3-64` with Git 2.47.3 and a fixture of 7,322 tracked inputs.

- Before each of 32 cold starts per label,
  the harness requested eviction of only the executable's pages with `posix_fadvise`.
  `mincore` confirmed zero resident pages.
  Libraries and repository data stayed warm.
  Median `rev-parse --is-inside-work-tree` took 14.309 ms by default and 16.201 ms with ThinLTO.
  The duplicate default build took 14.329 ms.
- Over 160 warm starts per label,
  medians were 3.875 ms and 3.922 ms.
  The duplicate took 3.849 ms.
- Over 12 runs per label of `git monochromatic-git-policy-cli check --policy final-newline --all`,
  the builds processed 1.817 and 1.811 checks per second.
  The duplicate processed 1.819 checks per second.

The smaller file did not improve measured startup or policy throughput.
No size-oriented compiler options changed.

## The published executables at 2026-12-14T00:48:52+00:00

Codex repeated the workstation comparison after installing
[Git alpha.100](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.100)
and [mpm alpha.49](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-mpm-shadow-v0.2.7-alpha.49).
The release builds and the measurement builds differ in version and build environment.

- The shipped x86-64 GNU Git binaries weighed 35,285,488 bytes for alpha.99 and 35,278,288 bytes for alpha.100.
  The corresponding mpm releases weighed 6,099,464 and 6,122,792 bytes.
- With `GIT_OPTIONAL_LOCKS=0` and `status --short --untracked-files=no`,
  the median for the two Git executables went from 157.677 to 29.031 ms.
  All 20 pairs favoured alpha.100.
  Its duplicate measured 29.531 ms.
  Using the new repository and global launchers took 29.179 and 32.748 ms respectively.
- With `rev-parse --is-inside-work-tree`,
  the median went from 10.034 to 9.035 ms.
  The new version finished first in 58 of 60 pairs.
  Its duplicate measured 8.876 ms and the new repository launcher took 9.640 ms.

Both commands produced identical output across all the programs in each comparison.

## The ZFS release at 2026-12-14T02:14:26+00:00

The x86-64 GNU executable in [Git alpha.101](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.101)
weighed 35,574,800 bytes.
That adds 296,512 bytes over alpha.100.
This release includes [timing and concurrent worktree scans](where-a-zfs-worktree-add-spends-its-time-2026-12-14.md).
The compiler profile stayed unchanged.

Codex repeated the background test with the three shipped executables,
a second label for alpha.101 and both launchers.
All invocations had `GIT_OPTIONAL_LOCKS=0`.
Each command produced the same output across programs with no error output.
The ratios divide alpha.101 time by control time within each interleaved group.

- In 24 groups of `status --short --untracked-files=no`,
  the median ratio to alpha.99 was 0.199 with a range of 0.159 to 0.467.
  Alpha.101 finished first in every pair against alpha.99.
  Against the identical alpha.101 executable the ratio was 0.911 with a range of 0.345 to 2.706.
  Against alpha.100 it was 1.019 with a range of 0.408 to 2.668.
  The status measurements cannot distinguish the two newest releases.
- In 60 groups of `rev-parse --is-inside-work-tree`,
  the median ratio to alpha.99 was 0.902 with a range of 0.806 to 1.051.
  Alpha.101 finished before alpha.99 in 58 pairs.
  Against the identical executable it measured 1.001 with a range of 0.848 to 1.231.

For context,
median status times were 151.797 ms for alpha.99,
28.014 ms for alpha.100 and 28.290 ms for alpha.101.
The duplicate alpha.101 measured 37.288 ms.
The repository and global launchers took 29.819 and 29.349 ms.
