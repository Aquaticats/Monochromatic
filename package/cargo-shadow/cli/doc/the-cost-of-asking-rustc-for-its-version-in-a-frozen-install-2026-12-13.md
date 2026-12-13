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
