# Updating a child session in order

## Ownership check at 2026-12-21T19:50:21-05:00

Codex tested `flock` from util-linux 2.42.4 on the Linux checkout host.
Two separately opened handles named the same temporary file.
With a handle passed as standard input,
`flock --exclusive --nonblocking 0` succeeded on the first and returned 1 on the second.
Closing the first handle allowed the second to lock.
After renaming a replacement into place the new inode could be locked independently of the old one.
This check used local files.
It makes no claim for remote filesystems or hosts without util-linux.
It cites no acceptance of this implementation.

The [record operation](../src/current-child.ts) locks the current file,
then compares the device and inode of the pathname with the open handle.
A writer that held the old version during a rename releases it before trying to open the new version.
A missing file ends the operation.
This keeps a delayed writer from publishing a consumed result again.
The lock covers one child.
The kernel releases it on process exit and there is no stale lock file to reap.

## Sequential awaits in `withCurrentChild`

[The configuration](../../../config/oxlint/src/rule/correctness.ts) enables `eslint/no-await-in-loop` as a warning.
Oxlint 1.98.0 declares `NoAwaitInLoop` as a unit struct in
`crates/oxc_linter/src/rules/eslint/no_await_in_loop.rs` at tag `oxlint_v1.98.0`.
Lines 51 to 100 check both `await using` and `await` expressions.
The rule has no configuration field or allow-list for an operation that must retry after a file replacement.

The affected values are the record handle,
its metadata,
the lock result and the current pathname's metadata.
Only the comparison tells us whether another open is needed.
Parallel attempts could hold two versions and publish from stale bytes.
The local disable and enable comments cover that retry loop and leave the rest of the file checked.
