# Where a rented machine spends its pinned-tools seconds
Status:
unapproved and non-final.
A Pi run measured this on 2027-01-02 and wrote this page;
the owner accepted none of it.
What is done:
one fresh Google Cloud run with `--needs desktop --needs pinned-tools`,
4 vCPUs and no kept disk,
took its step times from the machine's own file times,
and three cargo-binstall probes in fresh machines gave the cause of the largest step.
What is open:
no change to the recipe or to chromapm was made,
and no run measured a shorter time.

## The measured run
`mvm --backend gcloud run-commit --needs desktop --needs pinned-tools --keep-no-disk`
ended with `setup 787.99 s, command 0.03 s`,
and named `tools 701.77 s` as the longest setup part.
The recipe prints no time stamps,
so each phase is read from the file times the machine keeps:
`/var/log/apt/history.log`,
the files under `/opt/mvm-dev-tools/pinned-tools/.local/share/monochromatic-dev/toolchain`,
`/opt/mvm-dev-tools` and `/usr/local/bin`.
- Ubuntu packages:
 apt ran from 12:57:33 to 12:58:10.
- The recipe's own archives and links:
 done by 12:58:29.
- The 21 `bin-sourced` rows,
 each downloaded with its own `curl` in turn:
  12:58:29 to 12:58:55,
   26 s.
- `chromapm install --frozen-lockfile --compile-on-this-computer`:
  12:58:56 to 13:08:02,
   546 s.
- `chromapm list`:
 at 13:08:02,
 `73 tools in sync with chromapm.lock.json`.

## Where the 546 seconds of chromapm install went
- 12:58:57 to 12:59:18:
 the staging rows `bin`,
 `uv` and `asciinema`,
 21 s.
- 12:59:18 to 13:05:20:
 `cargo:uu_timeout` alone,
 362 s.
- 13:05:20 to 13:06:22:
 the rest of the `cargo-binstall` rows,
 62 s,
  the slowest `cargo:ssimulacra2_rs` from 13:05:32 to 13:06:22,
   50 s.
- 13:06:22 to 13:07:37:
 the archives,
 `cargo:apple-codesign`,
 `zig`,
 `slint-*`,
  the Android SDK and the npm rows,
   75 s.
- 13:07:37 to 13:08:02:
 the last crates and rows,
 and the link exposure,
 25 s.
`cargo:uu_timeout` was 362 s of the 546 s of chromapm's install.
The recipe passes `BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT=120`
(`package/mvm/dev-tools-recipe/src/dev-tools-recipe-pinned-tools-lines.ts`,
constant `CARGO_BINSTALL_RESOLUTION_TIMEOUT_SECONDS`).
cargo-binstall applies that limit per fetch strategy and per target triple,
and its debug log in a probe below builds metadata for two targets,
`x86_64-unknown-linux-gnu` and `x86_64-unknown-linux-musl`.
A lookup that times out at 120 s per target therefore costs 240 s or more,
which is the magnitude of the 362 s measured.

## The cargo-binstall probes
The lock's cargo-binstall 1.31.0,
run in a fresh Google Cloud machine with `-v`:
- `uu_timeout@0.13.0` with default strategies and `--maximum-resolution-timeout 5`:
  54 s,
  ending through `cargo install` (`Cargo finished successfully`).
- `uu_timeout@0.13.0` with `--disable-strategies crate-meta-data`:
  1 s,
  from the QuickInstall archive (`Done in 529.9ms`).
- `uu_timeout@0.13.0` with `--disable-strategies quick-install`:
  43 s,
  ending through `cargo install`.
- `uu_timeout@0.13.0` with `--strategies compile`:
  26 s,
  ending through `cargo install`.
- `fd-find@10.5.2` with default strategies and no limit given:
  3 s,
  from QuickInstall.
With the `crate-meta-data` strategy disabled,
`uu_timeout` installs from QuickInstall in about a second;
with it enabled the metadata lookup takes 17 s of the 43 s that remain beside the 26 s compile.
The probe did not wait out the recipe's 120 s limit,
and did not measure the crates installed in parallel.

## What was not measured
- The 120 s limit's own cost per target in a fresh machine.
- Whether installing the cargo-binstall rows in parallel helps.
- A fresh run after any change:
  none was made.
