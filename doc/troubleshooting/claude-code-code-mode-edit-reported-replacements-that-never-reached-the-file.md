# Claude Code code mode: two REPL `edit()` calls reported replacements that never reached the file

## Symptom

On 2026-12-04,
in one Claude Code code-mode session,
two REPL `edit()` calls on one file each resolved `{ ok: true, replacements: 2 }`,
and neither change was in the file afterwards.
Nothing reported an error.

The sequence:

1.  Script A ran a batch `edit(path, [[old, next], ...])` on the file,
    and its changes landed.
    The same script then called `edit(path, [old, next], { all: true })`,
    which threw `edit: edit 1 must be [old, new]`:
    a two-string array is read as the batch form.
2.  Script B,
    the next one,
    called `edit(path, old, next, { all: true })` twice on that file.
    Both resolved `ok` with two replacements.
    Edits the same script made to two other files landed.
3.  A `diff` against a copy taken before script A showed script A's changes and neither of script B's.
    The file's modification time was `06:58:01 -0500`;
    the two other files script B edited carried `06:58:23` and `06:58:24`.
    The harness's event times for scripts A and B were `06:57:50` and `06:58:11` (local),
    so the two clocks differ by some seconds and do not order the writes.
4.  `lsof +D` on the folder listed no process,
    and `ps` showed no editor or Typst watcher.
5.  The same two calls,
    run again in a later script,
    landed;
    a read-back confirmed them.

## Root cause

Unknown.
The REPL's `edit()` implementation was not read.
One difference was seen between the calls that were lost and those that landed:
the lost calls were the first on that file after an `edit()` call on it had thrown in the previous script.
That is one sighting,
not a reproduction.

## Verification

Not reproduced.
A reproduction attempt would repeat the sequence on a scratch file:
a batch `edit()` that writes,
then a two-string-array `edit()` that throws in the same script,
then in the next script a single-form `edit()` with `{ all: true }`,
then a read-back.

## Verified workarounds

Read the file back after `edit()` and check the new text is there before building or committing,
for example by counting an anchor the edit introduced.
Tradeoff:
one extra read per edit;
it catches a lost write but does not prevent it.

## What does not work

- Trusting the `{ ok, replacements }` result alone:
  both lost calls reported success.

## Upstream filing decision

Not filed.
Constraint 1 (is it upstream's fault) is unanswered while the loss is not reproduced,
so nothing is drafted.
