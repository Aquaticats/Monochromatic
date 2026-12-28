# monochromatic-fix-packages-after-copying-a-folder

Repairs the installed packages of a copied folder
(linked `node_modules`,
Cargo build state,
and toolchain launchers),
so they work at the new location.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

## What it holds

One folder,
`src/repairing_installed_packages/`,
holding the three repairs and the words they print:

- `package_repair.rs`:
  the repair a caller runs,
  its two faces,
  and the steps it takes in order.
- `package_repair_pnpm.rs`,
  `package_repair_cargo.rs` and `package_repair_toolchain.rs`:
  one tool's own repair each,
  offline first;
  pnpm runs one online install when its offline cache lacks a package's metadata,
  with the files below it that answer one part of it.
- `quoting_bytes_for_a_shell_command.rs`:
  the one spelling of a path or a word inside a command a person reads,
  which every file that prints one asks for:
  one single-piece spelling for bash,
  zsh,
  ksh,
  fish and pwsh 7+ when one exists,
  including the typographic quotes pwsh reads as single and double quotes (U+2018 to U+201B and U+201C to U+201E),
  and otherwise the bash,
  zsh,
  ksh and fish form with a sentence naming the pwsh form or that pwsh cannot pass the name.
  The registry of fallback spellings keeps only the newest ones a diagnostic line can need,
  and the pwsh form doubles each plain or typographic single quote.

## What a caller hands it

Nothing here opens a Git repository or builds a report of its own;
the one notice it writes to the caller's stream is the line that says the add relinks a worktree itself,
said before those tools run unless `--quiet` was given.
A caller hands the repair a request
(`src/repairing_installed_packages/package_repair_request.rs`),
which carries the paths of the repair,
the person's switches,
the environment a tool is started in,
the list of manifest directories,
and the two calls the program keeps for itself:
the exclusive write of one record
and the exclusive copy of one file.
The repair answers a report
(`src/repairing_installed_packages/package_repair_report.rs`),
which the caller prints.
`Outcome::Repaired` records work the tool finished.
`Outcome::Queued` records the request and the time it took to hand over.
The renderer keeps completed and queued work on one line.
It claims completion only when no step on that line is queued.
With `--quiet` a failure still prints its reason and command.
An unsuccessful relink can leave stale or missing links.

## Speed test

`tests/time_grows_with_launcher_records.rs` times `stale_launch_records` over a launcher directory
holding many records that name another checkout's lock,
at one size and at four times that size.
A launcher listing is what the toolchain repair reads,
and its size is the copy's,
not the caller's,
so the growth of thread processor time is measured against the helper's bound of eight.
Five runs on 2026-12-25 on a rented Google Cloud machine (4 vCPUs,
c3-standard-4,
16 GiB,
Intel Xeon Platinum 8481C CPU @ 2.70 GHz) measured 4.00 to 4.05 times for four times the records.

## Tests

Each sidecar stands beside its subject and is declared by it behind `#[cfg(test)]`,
so a release build compiles none of them.
A control that needs a fixture folder or a fixture child asks the test-folders library for one,
and the two libraries this one uses answer their test hooks only when `test-only-switches` is on.
