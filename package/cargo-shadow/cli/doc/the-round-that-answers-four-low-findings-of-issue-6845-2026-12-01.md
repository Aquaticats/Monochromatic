# The round that answers the four Low findings of the read of `0.1.5-alpha.30`

Unapproved and non-final:
only the owner declares a round finished,
and nothing here says the issue's "Done means" holds until the owner reads it.

Issue 6845 of this repository.
The four findings are L-1 to L-4 of
[the second-pass read of `0.1.5-alpha.30` of 2026-12-01](second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md),
whose every statement about the code is a reading of the source and not a run:
a failed or killed write leaves its staging file for ever;
the record of mount points follows a link where the other records refuse one,
and splits a mount point whose path holds a line feed;
`RunError::TheDeadlineWasRefused` has a message and no constructor;
and the line for a clock record that cannot be read tells a person to remove the file
even when the read failed for a reason that passes.

The bar is the project's own,
"the cleanup timer's bar"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
which sends every finding to a fix round and a new alpha.
The round on issue 6844 (merge `c0ab766312`) merged before this one and changed the same files,
and what it left is built on here.

## 1. The four findings, shown before the mend

Each demonstration below was run on the base commit of this branch,
before any mend,
and its whole output is kept in the round's `keep/` folder.
The file is named beside it.

## 2. The staging files a write or a kill leaves

## 3. The record of mount points refuses a link

## 4. A mount point whose path holds a line feed

## 5. `RunError::TheDeadlineWasRefused`

## 6. The two lines for a clock record that cannot be read

## 7. An older record of mount points a power loss cut between two lines

## 8. The tasks this round ran

## 9. What this round did not verify

## 10. Choices this brief did not decide
