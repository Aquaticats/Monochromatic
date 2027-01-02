# mvm has one server for each account, like Bazel

Decided by the owner on 2027-01-01 at about 20:58 and 21:02 -05:00.
The page was **written by Claude**.

## The owner's words

> mvm uses client server architecture like Bazel,
> correct?
> If not,
> make it so.
> The pros outweigh the cons.

> We already have many packages that use Bazel-like client server architecture.

And,
in the question tool,
on a run whose window or agent disappears without Ctrl-C:

> It goes on (Recommended)

On where the code goes,
at about 21:03:

> If you think the libs are not good enough,
> do not put code that shouldn't be tangled with mvm into mvm - you're free to change the libs.

## Where the code goes

Whatever would be the same for another program with a client and a server stands in a library,
and `mvm` uses it:
finding and starting a server,
the connection,
messages,
passing open files,
ending after idle hours,
giving way to another build,
passing Ctrl-C on,
keeping the output of something that runs while nobody looks.
`mvm` keeps what it knows about machines and providers.
What it knows of Git goes with [run-commit into a program of its own](run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md).

A library that is not good enough is changed or cut anew,
with all programs that use it moved along.
Nothing is built around it inside `mvm`.

## What that means

- `mvm` is a small client and a server that stays,
  both the same program.
- A run belongs to the server and not to the window that started it.
  When the client is gone without Ctrl-C,
  the command goes on,
  its output is kept,
  and the machine is ended as always when the command has ended.
  `mvm attach <name>` shows the rest and the result,
  and starting the same run again picks it up.
  Ctrl-C ends the run and its machine at once,
  as it always did.

## What our other servers had settled already

These answers are taken over,
because their reasons hold here too.

- One program for both sides:
  "Bazel doesn't need to distribute as 2 bins."
  ([the Git program](cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md) is built like this).
- The client starts the server when none runs.
  It needs no service manager and uses one where it is there.
- The server ends after three hours without work.
  Running work counts as use
  ([the secret store](secret-store-first-version.md),
  [the browser selector](../planning/browser-selector.md)).
- A server of another build gives way:
  it takes nothing new,
  finishes what runs and ends.
- Both sides refuse a peer of another user.

## Where it differs from Bazel

- One server for the account and not one for each folder,
  because machines,
  prices and names belong to the account.
- Many commands at once.
  [Each server of Bazel handles at most one invocation at a time][bazel];
  mvm had 31 commands going when this was decided.

## What was measured when it was decided

On 2027-01-01 at 21:00 -05:00,
65 processes of `mvm` stood on the owner's computer and held 4,188 MiB in their own share
(7,255 MiB with what they share):
32 tunnels to Google,
23 `run-commit`,
8 `exec`,
one cleanup and one other.

[bazel]: https://bazel.build/run/client-server
