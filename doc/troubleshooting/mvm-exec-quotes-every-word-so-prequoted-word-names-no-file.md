# `mvm exec` quotes every word of a command line, so a word this host quoted names no file

Unapproved and non-final:
 the owner declares completion.

## Symptom

On 2026-12-02 a rented call hung until the round stopped it,
 with nothing printed after the machine's preparation:
 `native:rented:check` had written `DONE=0` into the machine's preparation log eight minutes before,
 and the caller kept asking the machine for the same first page of that log.
The follow reads one page every two seconds,
 so the call's own process list showed the same `mvm exec` again and again,
 with `tail --lines=+1 '<the log>' ; printf '%s' '<marker>'` in its arguments.

The page never arrived,
 and the follower took the empty answer for "nothing written yet",
 so it asked again from the same line until its own bound.

## Root cause

Two lines of two programs,
 one on each side of the same command line.

`package/mvm/cli/src/exec-shell.ts`,
 `shellLineFromWords`:
 a caller that gives `mvm exec` several words has each word single-quoted for the guest's POSIX shell,
 and one word is handed over unchanged.
That is the contract `package/mvm/cli/src/exec.ts:126` builds every exec line with.

`package/git-policy/cli/bin/native-rented-machine-command.ts`,
 `tailWordsOf`:
 the follower gave that command SEVERAL words,
 and the path and the marker among them were already quoted by this host,
 because that was what the older `mvm` needed.
So the guest's shell read `''\''/mnt/shared/<log>'\'''` as a word holding its own quotes,
 and `tail` answered `tail: cannot open "'/mnt/shared/<log>'" for reading: No such file or directory`,
 with the `;`,
 the `printf` and the marker beside it as further file names.
The error went to standard error,
 which the follower does not read,
 and its standard output was empty.

`samplesReadWordsOf` had the same fault in a smaller shape:
 `['cat', shellQuote(path)]` reached the guest as `'cat' ''\''/home/ubuntu/<file>'\'''`.

## Verified workarounds

- `tailWordsOf` returns ONE word,
  the whole shell line,
  with the path and the marker quoted inside it.
  One word is handed to the guest's shell unchanged,
  so its `;` separates two commands and its quotes protect the path.
- `samplesReadWordsOf` returns plain words,
  which `mvm` quotes once.
- Both shapes are held by `bin/native-rented-machine-command.unit.test.ts`,
  including a case that refuses a word of the samples read that holds a quote of its own.

Measured on a rented machine on 2026-12-02,
 by hand,
 with the older shape and the newer one:

```text
# the shape the follower sent, as `mvm exec` received it
mvm --backend ovh exec <machine> -- tail '--lines=+1' "'/mnt/shared/<log>'" ';' printf "'%s'" "'<marker>'"
tail: cannot open "'/mnt/shared/<log>'" for reading: No such file or directory
tail: cannot open ';' for reading: No such file or directory
tail: cannot open 'printf' for reading: No such file or directory
tail: cannot open "'%s'" for reading: No such file or directory
tail: cannot open "'<marker>'" for reading: No such file or directory

# the one-word shape
mvm --backend ovh exec <machine> -- 'tail --lines=+1 "/mnt/shared/<log>" ; printf "%s" "<marker>"'
# the log's lines, and the marker after them
```

## What this costs and who else meets it

Every rented call of `package/git-policy/cli` that reads a log back meets it,
 which is every one of them:
 the follower is how an action's own output reaches the caller.
A worktree made from `main` before `d7c0a147a0` drives the `mvm` of its own tree,
 whose join was the older one,
 so rounds already running when that commit landed saw nothing;
 a worktree made after it,
 or one that merged `main` after it,
 hangs on the first page.

Nothing in the wrapper's Rust crate is involved,
 and no gate's verdict depends on the shape:
 a gate that ran with it never reached its first stage.
