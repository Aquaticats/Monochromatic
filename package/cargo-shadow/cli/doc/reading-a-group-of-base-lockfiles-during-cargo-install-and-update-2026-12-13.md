# Reading a group of base lockfiles during Cargo install and update

## Choosing where to use the time, 2026-12-13T14:49:22+00:00

Non-final.
Codex measured the released command and the candidate Git read strategies.
The full command with the proposed change still needs a comparison.

The frozen check in `.github/workflows/push-checks.yml` sets `CARGO_SHADOW_TRUST_BASE`.
This checkout sets `trustLockfile = true` in `rust-catalog.toml`.
In a detached checkout of `dcb453778d` I ran the installed `cargo-shadow 0.1.5-alpha.48` with
`install --frozen-lockfile` and the base set to that same commit.
I isolated home, runtime and temporary files, disabled the network and mounted the registry and Git caches read-only.
The test used the system Git and the pinned Rust toolchain, with no user service manager.

The `execve` and `exit_group` trace showed 44 calls to `cargo update --workspace --locked`
and 132 calls to `rustc -vV` inside them on each run.
Each command resolved the base once.
The fresh command also ran `git show` for 44 lockfiles.
The repeat with remembered passes ran none.
In the fresh trace, 11.801 of 12.766 seconds spanned Cargo checks and 0.780 seconds spanned Git reads.
These spans include tracing and gaps between children.
They locate work and do not predict savings.

### Cargo commands competing for one package cache

I replayed the real locked Cargo calls in opposite orders against the same inputs.
With serial execution as the reference, elapsed ratios across the two orders were
1.033 to 1.050 for a repeat,
0.870 to 1.492 at width two and 0.642 to 0.930 at width four.
Another interleaving gave 0.992 to 1.020 for a repeat,
0.922 to 0.968 at width four and 0.886 to 0.973 at width eight.
All commands succeeded and the lockfiles retained their hashes.
In both orders of the latter comparison, 43 of 44 commands at each concurrent width wrote
`Blocking waiting for file lock on package cache`.
Neither serial arm did.
Keep Cargo writes in their existing order.
This offline exercise did not include downloads or the recovery of a partial mutation.

### Reading committed blobs with one Git child

I checked the bytes of all 44 files against the checkout on every pass, 1,769,771 bytes per pass.
Across five rotated orders the median elapsed ratio to serial `git show` was
0.971 (0.930 to 0.989) for a second serial run,
0.496 (0.473 to 0.553) at width two,
0.272 (0.262 to 0.304) at width four and
0.174 (0.145 to 0.192) at width eight.

I then rotated the serial run, another serial run, eight workers and
one `git cat-file --batch --buffer -Z` over the same files.
Across the four orders, the second serial run took 1.034 (1.002 to 1.051) of the reference time,
eight workers took 0.174 (0.163 to 0.201) and one batch took 0.037 (0.034 to 0.038).
Child CPU ratios were 1.026 (1.003 to 1.036), 1.079 (1.025 to 1.162) and 0.036 (0.033 to 0.036) respectively.
These are read-only subprocess comparisons, separate from the frozen command.

Use one bounded child on the thread that owns the transaction for a group of pending roots.
Keep single reads, remembered passes and the existing decision about an unreadable base.
Require an exact reply for each request.
A `missing` reply alone cannot prove absence.
The [decision on Git timeouts](../../../../doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md)
requires preserving the distinction between unreadable and genuinely absent lockfiles.
