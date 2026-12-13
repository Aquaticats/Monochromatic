# The cost of asking rustc for its version in a frozen install

## Distinguishing the lock checks from the compiler questions at 2026-12-13T15:26:13+00:00

Working record by Codex.
The [Git comparison](./reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md) used an explicit
`RUSTUP_HOME` and the short toolchain name.
That pair changes the reason for the compiler probes.
The workstation leaves `RUSTUP_HOME` unset.
Both the original and corrected environments used the installed toolchain's own Cargo and rustc.

Codex ran the nightly recorded by the checkout.
Two direct calls to `cargo update --workspace --locked --offline` with a shared build directory
asked the compiler for its version six times under the original environment.
Cargo logged `failed to calculate rustc fingerprint` and named the missing compiler under
`nightly-2026-12-11/bin/rustc`.
The installation folder also has the host triple in its name.
A fully qualified toolchain name gave one miss and five hits.
Leaving `RUSTUP_HOME` unset gave the same counts.
Setting `CARGO_CACHE_RUSTC_INFO=0` gave six misses with the qualified name.

## What the command observes

The first comparison used a separate `CARGO_HOME` with a fresh checkout below the workstation home.
The directory tree still exposed an ancestor's `.cargo/config.toml`.
Each root looked for its own `.rustc_info.json` under the workstation's configured build path,
mounted read-only for the comparison.
The check had no usable compiler cache there.
The ratios in this comparison describe that setup.
Two ordinary frozen installs on either side of an experimental shared directory made 132 compiler calls each.
The experimental install used a new private build directory spanning only that invocation.
It made one `rustc -vV` call.
Disabling Cargo's own cache restored 132 calls.
Each trace had 44 Cargo checks and the same output.
These counts do not measure a populated developer cache.

Codex used four interleaved orders of the original and grouped Git readers,
an unchanged control and the grouped reader with the private directory.
Each arm occupied every position.
All 16 fresh installations agreed on exit status,
output and the names and bytes of all 44 verification records.
The lockfile digests were unchanged.

- Relative to the original reader the repeated original took 0.9827 (0.9525 to 1.0306) of the elapsed time.
  The grouped reader took 0.9099 (0.8300 to 0.9941).
  With a private directory it took 0.8332 (0.7887 to 0.8763).
- CPU ratios in that order were 1.0022 (0.9947 to 1.0429),
  0.9503 (0.9062 to 0.9906) and 0.8087 (0.7825 to 0.8675).
- The private directory versus the grouped reader alone gave 0.8942 (0.8355 to 1.0557) elapsed
  and 0.8708 (0.7900 to 0.9153) CPU.
  A separate configuration control overlapped part of the run and reported package cache contention.
  Do not infer a shorter wait from that comparison.

## Removing the ancestor configuration at 2026-12-13T15:47:25+00:00

Codex ran `cargo config get build.build-dir --show-origin -Zunstable-options` in the same sandbox.
It named the workstation file even though the command's own `CARGO_HOME` had no configuration.
Covering the ancestor's `.cargo` with an empty directory left `build.build-dir` unset.
The sandbox still had the registry and Git inputs.
Now the compiler cache reads were under the workspace roots.
All 44 roots started without a target directory.

The ordinary command made 132 compiler calls on both sides of the private-directory control.
The control made one and disabling the compiler cache again gave 132.
All four runs returned success with identical output and 44 verification records apiece.
These are process counts.
The elapsed and CPU ratios under the workstation setting do not establish the speedup without it.

## Configuration controls at 2026-12-13T15:25:51+00:00

Cargo rejected `build-dir = "{misprint}"` in a package's `.cargo/config.toml` with exit 101.
Forcing `CARGO_BUILD_BUILD_DIR` turned the same input into a success.
Forcing `CARGO_TARGET_DIR` hid a different error when `target-dir = ""`.
The control with `build-dir = false` still failed.
A blanket override would change what the frozen check accepts.
Any reuse must leave explicit directory choices and Cargo's configuration errors intact.

## Comparing the optimized executables at 2026-12-13T16:11:28+00:00

Codex compared `c663322d79` (the grouped reader) with `8847e0cd20` (the same reader with compiler reuse).
Pi on DeepSeek supplied the configuration check and its tests.
The test archive from the build worker passed its checksum here and contained the CLI as well as the tests.
All 50 selected tests from that archive passed under the workstation user manager,
including the journal case the worker could not start without a session bus.
The release profile passed Clippy with warnings denied.
This was a focused replay.
The earlier whole-suite result belongs to the grouped reader.

### What the command did

Both commands ran `cargo-shadow install --frozen-lockfile` in the same disposable checkout at `dcb453778d`.
The network was off.
The sandbox exposed read-only dependency caches,
hid the workstation's ancestor configuration,
left `RUSTUP_HOME` unset and used a fresh set of verification records for every command.
`CI=true` kept the command's network policy the same in each arm.
This sandbox had no working user bus.
The systemd warning matched on both sides.
The user-manager test was a separate replay.

- The executable made 44 Cargo calls and two Git calls with either reader.
  The number of calls to rustc changed from 132 to one.
  With `CARGO_CACHE_RUSTC_INFO=0` both made 132.
- A configured build directory kept its cache.
  An [invalid setting][invalid] still failed with no verification records.
  The wrapper now showed Cargo's error once and listed all 44 roots.
- Every successful run returned the same output and the same 44 verification records byte for byte.
  Every original lockfile matched its checksum.
  No private build directory remained after the calls.

### How much changed on a cold checkout

Each of the six orders of the two executables and a repeat of the grouped reader ran once.
Ratios divide each measurement by the grouped reader in its own order.
The timed commands ran without tracing.

- The repeat used 1.0060 of elapsed time (0.9364 to 1.0746) and 1.0031 of CPU time (0.9454 to 1.0301).
- The private directory used 0.8688 of elapsed time (0.8354 to 0.8930)
  and 0.8530 of CPU time (0.8349 to 0.8758).

### How far reuse goes

Cargo owns its fingerprint.
For several roots without target directories,
one frozen install offers Cargo a temporary build directory inside Cargo home.
Normal returns remove it.
A killed process can leave an unused directory.
Each later command creates its own directory,
so it cannot read that abandoned fingerprint.
Keeping this exception is a judgment based on the measured reduction and the absence of cross-command reuse.
There is no persistent compiler answer for the wrapper to invalidate.

The shadow leaves explicit compiler and directory choices alone.
It also steps aside for any build table,
configuration include,
unreadable configuration,
an existing target directory or a directory it cannot create.
A changed toolchain or an ineligible root can still cause another compiler probe.
The result here is specific to this command and these roots.

## Checking the workstation's directory setting at 2026-12-13T16:14:53+00:00

The workstation sets `build.build-dir` under Cargo home using `{workspace-path-hash}`.
Codex checked the origin with `cargo config get build.build-dir --show-origin -Zunstable-options`.
The sandbox let that configuration apply and mounted an empty disposable folder over the configured build tree.
The first check on the grouped reader created no fingerprint files.
A direct trace showed Cargo opening `.rustc_info.json` for writing and getting `ENOENT`.
The parent folder for the workspace did not exist.
Tracing the candidate found 44 such folders and 132 compiler calls.
The candidate honored the setting even though it cost those probes.

Codex created just the directories named by Cargo inside the disposable mount.
The grouped reader then filled 44 cache files.
The same six orders as the cold comparison gave the following results.

- The repeat used 1.0080 of elapsed time (0.9614 to 1.0512) and 0.9998 of CPU time (0.9744 to 1.0352).
- The candidate used 0.9804 of elapsed time (0.9651 to 1.0187) and 0.9841 of CPU time (0.9734 to 1.0134).

The timings overlap the variation of the identical binary.
There is no demonstrated warm speedup.
Every fingerprint kept its contents and modification time,
and all 18 commands matched the expected output and 44 verification records.
The configuration file and lockfiles kept their checksums.

[invalid]:
  ../../../../doc/troubleshooting/cargo-shadow-reports-a-configuration-failure-as-stale-lockfiles.md
