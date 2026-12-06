# The count of the standing machines' names across every remote ref, taken 2026-12-06T10:07:53-05:00

Status:
**unapproved and non-final**.
Taken by the coordinating session,
which holds the provider's keys,
because the round that built the command could not take it
(`doc/the-count-across-every-remote-ref-of-2026-12-06.md`,
which names the command and says a count's record belongs in a page of its own,
named for the moment it reads).

## What was run

```sh
# package/pi-shared/subagent-driver: the count the round's page names, run once, in a capped scope of the session's own.
mise run //package/pi-shared/subagent-driver:count-standing-machines-names-across-every-remote-ref \
  -- --mvm=mvm --backend=ovh
```

It started at 2026-12-06T10:07:53-05:00
and ended at 2026-12-06T10:38:10-05:00 with exit status 1,
in a scope of four processors.
The lines below are its own lines,
with each machine named by its two-letter prefix only,
as every record of this repository names a rented machine.

## What it read

The listing exited 0 and named six machines standing,
one each of the prefixes `cx`,
`de`,
`dm`,
`dn`,
`do` and `dp`.
It read 1136 remote refs,
and left out one ref that points at another ref.

## What it found

- `cx`,
  `dm` and `dn`:
  no ref and no file holds the name.
- `de`:
  one ref holds the name,
  in fourteen files.
  The machine is the rented machine of a round that was running at the moment of the count,
  and the round's branch was written before the rule of when a label may go into a file merged
  (`45249e069a`).
  The machine is deleted by the round that made it when that round ends,
  after which the name points at no machine;
  nobody can reach a machine by its label,
  and nothing is lost meanwhile,
  so this is a sentence and no round.
- `do` and `dp`:
  no count.
  Each line reads `COUNT FAILED, NO COUNT`
  with Git's own words `fatal: ambiguous argument` and `unknown revision or path not in the working tree`
  for one remote ref.
  Merges deleted branches while the count ran,
  so a ref the listing named was gone when the count read it;
  that reading is the session's,
  not yet measured,
  and the defect is the command's own:
  a ref that is gone by the time it is read stops the count of a whole prefix.
  A round on it is queued.
  `8d755b14a9` answers it:
  every ref is read by the object id its listing answered (an unapproved round).

## The count again after the gone-ref fix, taken 2026-12-06T12:43:38-05:00

The fix that reads each ref by the object id its listing answered merged as `3a7d288698`,
and the same command ran again in a capped unit of its own,
four processors,
from 2026-12-06T12:21:09-05:00 to 2026-12-06T12:43:38-05:00,
and ended with exit status 0.
The listing named three standing machines,
of the prefixes `dm`,
`dq` and `ds`,
each the machine of a round that runs;
the two prefixes a gone ref stopped in the first count stand no more,
because their rounds destroyed their machines.
It read 1,157 remote refs and left 1 unread,
a ref that points at another ref.
No ref and no file holds the name of any standing machine:
0 refs and 0 files for each of the three prefixes.
