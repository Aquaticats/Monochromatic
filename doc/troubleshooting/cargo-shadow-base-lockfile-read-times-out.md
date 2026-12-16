# A base lockfile timeout made cargo-shadow reject unchanged versions

`cargo` in this repository is cargo-shadow.
Before it runs the command it was given,
it compares the package's `Cargo.lock` with the lockfile at its verification base,
and it verifies only the locked versions that are new since that base.
Before the fix a slow read could make the check cover every version in the lockfile.
The [decision on Git timeouts](../decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md)
keeps an unreadable base separate from a confirmed absence.

Codex checked the fix in this repository.
This record is non-final and unapproved and does not establish which build is installed.

## Symptom

In a worktree,
`cargo test` stopped before running tests.
The original diagnostic follows.

```text
cargo-shadow: comparing lockfiles with origin/main (61274c4d32e110b92e1f5e4a16b3ab23b72e262a)
cargo-shadow: warning: `git show 61274c4d32e110b92e1f5e4a16b3ab23b72e262a:package/git-policy/cli/Cargo.lock` (cargo-shadow reads the lockfile of the verification base) did not finish within 60s; it and every process it started were stopped. It may have changed files before it was stopped; this tool did not restore or remove anything because of that. Run `cargo test --locked --offline --lib --features test-only-switches kept_references:: -- --skip guest --skip _arm_tests` again when it can finish; the lockfile is treated as absent at the base, so every version in it is checked
cargo-shadow: verifying 323 versions newly locked since the base from 1 lockfiles
cargo-shadow: checking the trust policy for 323 versions of 314 crates
Install refused; no Cargo.lock was left changed: 2 finding(s).
- cpufeatures@0.3.1 has trust level 2, below an earlier release's 3 ...
- rowan@0.15.18 has trust level 1, below an earlier release's 2 ...
```

Nothing about the worktree had changed:
its lockfile was `main`'s own,
and the two flagged crates had been locked there for days.

## Cause

`package/cargo-shadow/cli/src/git_refs_environment.rs:127` sets `GIT_CALL_SECONDS` to 60.
When `git show` exceeded that bound,
the reader returned `LockBaseRead::Absent`.
That made every locked version count as new.
A trust finding about an old release could then block a command whose package never changed.

The timeout arm at `72361085aa` ended like this.

```rust
// package/cargo-shadow/cli/src/git_base.rs:381 to 385 at 72361085aa
                eprintln!(
                    "{WARNING_LEAD}{error}; the lockfile is treated as absent at the base, so every version in it is checked"
                );
                // `LockBaseRead::Absent`: the variant that means the base holds no lockfile for that crate root.
                LockBaseRead::Absent
```

The bound is reachable on a busy host:
on this one the same `git show` took 21.4 seconds when measured by hand,
with 61 GB of memory and 10 CPUs under about twenty concurrent agent builds.
That measurement was `time git show 61274c4d32e110b92e1f5e4a16b3ab23b72e262a:package/git-policy/cli/Cargo.lock | wc -l`.

## Using a build without the fix

Retry the command once Git can read the base inside its bound.
The second attempt printed `verifying 0 versions newly locked since the base`,
ran the tests,
and passed.

Do not add a `trustPolicyExclude` line for the flagged crates on a round's own judgement:
`rust-catalog.toml` records each exclusion as a reviewed release,
and reviewing `cpufeatures@0.3.1` and `rowan@0.15.18` is the owner's decision
(`doc/decision/rust-dependency-catalog.md`,
section "Update and tightening").

## Handling an unreadable base at 2026-12-11T21:01:31-05:00

`af6210e9e9` changed the timeout in `git_lock_reader_within` to use `base_lock_without_an_answer`.
After a failed `git show` that function asks `git ls-tree` whether the path exists at the same base.
Only a successful empty listing proves absence and triggers the full check.
If the path exists or the listing fails or times out,
the warning names the read and the path.
The reader returns `LockBaseRead::Unreadable`.

The ordinary shim warns and runs Cargo with `--locked` unless the command already enforces the lock.
This allows a build to proceed without verifying the age and trust of versions new since the base.
Cargo still rejects an operation that needs to change the lockfile.
Explicit `cargo-shadow install --frozen-lockfile` and `cargo-shadow update` fail.
Retry when Git can answer to run the comparison.
Neither timeout changes the duration of the bound.

Run `mise run //package/cargo-shadow/cli:test`.
The `git_base_tests` control for a stopped `git show` failed at `72361085aa` with
`left: Absent` and `right: Unreadable`.
After the fix the controls for both timeouts and for a genuinely absent path passed.
The merged checkout ran 1,550 tests with 30 skipped by the package task.
The test controls use a shortened bound for Git in a disposable directory.
The original host workload was not replayed.
