# The count across every remote ref, of 2026-12-06

Unapproved and non-final;
the round wrote it.
It records the first count taken by the package's own command,
`count-standing-machines-names-across-every-remote-ref`,
and the one state that could not be counted on the day.
The moment is the clock's,
and every line below was printed by the command itself.

## Why the count is a command of the package

The project's rule is that the label of a machine that is alive goes into no committed file,
no record and no issue,
and a public branch is the place that rule is tested,
because a pushed branch is public at once
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence").
The count over every remote ref has been taken twice,
and both times from a session's scratch folder,
which expires a day after it is written:
the script of 2026-11-30 is gone,
and a second count of 2026-11-30T08:11 was one command nobody kept
(`doc/handover/cli-git-rust-implementation.md`,
"Public branches name two rented machines that stand,
measured and rewritten 2026-11-30T05:09:15-05:00",
and the entry "This workstation's identifiers were on `main`").
A count owed for a later moment could not be taken a third time without writing the script again,
and no two counts could be compared,
because each was a new script with a shape of its own.
So the count is now a command of this package,
`src/count-standing-machines-names-across-every-remote-ref.ts`,
and its section is in this package's `README.md`.

Every number and every moment here came from a real run of that command on this machine,
and the lines below are copied from its own output.

## The listing refused for want of credentials, so one count is still owed

Taken from 2026-12-06T08:06:29-05:00 to 2026-12-06T08:06:30-05:00,
through `mvm` on this machine's `PATH` and the backend `ovh`:

```text
LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVH_APPLICATION_KEY is required for the ovh backend. Create a script key on the OVHcloud API page for your endpoint and store the three keys with `mise run --raw secrets:edit`.
```

The command exited nonzero and printed no count,
which is the state the package's README names for a listing that ended nonzero:
a count of nothing would say that no public branch holds a live machine's name,
from a listing nobody could read.

The keys the backend needs were not in the environment the run was given,
and this round may neither read the checkout's store nor ask a provider anything by itself.
So the count over the machines standing at this moment is owed to the coordinating session,
which holds the keys and can run the command once with them:

```sh
mise run //package/pi-shared/subagent-driver:count-standing-machines-names-across-every-remote-ref \
  -- --mvm=mvm --backend=ovh
```

Its lines belong in a page of their own,
named for the day they were taken,
because a count is a reading of one moment
(`doc/handover/cli-git-rust-implementation.md`,
"Names are used again").

## The count over every remote ref, taken with a stand-in listing

Taken from 2026-12-06T08:07:17-05:00 to 2026-12-06T08:21:05-05:00,
with the same real `git` over this checkout's remote refs,
and a stand-in listing program,
written by the round's own hand,
that printed one row naming a made-up machine:
a name the package's own control uses,
a name no round's machine answers to,
and a name this page does not write.

```text
listing exit 0 | machines standing: 1 | by two-letter prefix: zz:1 | lines of another shape: 0 | lines on its error stream: 0
remote refs read: 1104 | refs pointing at another ref, not read: 1
prefix zz: refs holding its name: 1 | files holding it: 1
```

The listing held one machine.
The command read 1,104 refs of the remote,
left one ref unread because it points at another ref,
and found the made-up name as a whole word in one of those refs and in one file.
It exited `0`.

That one ref and one file are the branch this page was written on and the control's own file in it,
so the number is a positive control rather than a measurement of a live machine:
a read of the same 1,104 refs that could not find the name it was given would have said `0`,
and a `0` from this arm would have proved nothing about the read.
No machine of any round stands behind the name it counted.

## What a read of every remote ref costs

The same real refs cost a grep seven minutes and twenty-one seconds in a scope of four processors,
over 1,096 refs,
in a probe of the same morning.
The count's own grep over 1,104 refs took about thirteen minutes and fifty seconds in a scope of two processors,
between the two moments above:
one grep reads the tree of every ref,
and the command reads it once for each machine the listing names.
That cost is what the command's bound on a git read was sized from,
and it is why the bound is an hour rather than the half minute the sibling command gives a listing.

## What this page does not hold

No machine's name,
no address,
no identifier,
no project,
no account,
no key and no ref,
because the rule this count serves is the one forbidding them in a committed file:
a prefix of two letters,
a count and a moment are all these lines carry.
It holds no listing either,
because a listing kept as a file is what a branch scan reads as a place to mend.
