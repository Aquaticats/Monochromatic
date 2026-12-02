# What this folder holds

The evidence for `doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal.md`,
begun by the round that corrected the page against the gate read of 2026-12-01.
It holds no label,
address or identifier of any machine,
and nothing here came from a guest,
a container or a service manager of this machine.

Each file says what it is and what changed it.

## `gate-read-of-2026-12-01-a-second-pass-read.md`

The gate read of the page's third revision,
a second pass by a Claude model,
which its own second line says is "not an independent review".
It was written in a scratch folder that expires a day after its last change,
so it is copied here whole,
with its words unchanged:
only its line breaks moved,
where this repository's linter asks,
and its sentences are the same bytes once whitespace is read as one space,
which `diff` of the two collapsed texts shows.
The page answers each of its 24 findings by number,
under "What the gate read of 2026-12-01 found,
and what this revision did with each",
and lays out the five ways it named as left out as ways G to K.

## `the-manual-sentences-this-page-quotes-2026-12-01.txt`

The paragraphs of `systemd.service(5)`,
`systemd.exec(5)` and `setns(2)` that the page quotes,
copied whole from the render of those pages on this workstation on 2026-12-01,
with the version of `systemd` and of `man` beside them.
The page quoted these from a scratch folder that expired;
it cites this file instead.

## `issue-6805-and-its-comment-2026-12-01.txt`

The whole of issue 6805,
its body and its one comment,
as `gh issue view 6805 --json title,body,comments` printed them on 2026-12-01,
when it answered OPEN.
The page cites it for the cost of the message-of-its-own way that its round left to the owner.

## `measured-2026-12-01T23-05-00-the-threads-at-the-hand-over-fork.md`

The threads a removal command has at its hand-over fork,
counted by the release's own fork on a rented machine.
It says what each thread is,
why the fork comes after the process's runtime and never before it,
what the child calls after the fork,
which of those the manual pages name unsafe,
and what was not measured.
Its probe is compiled for tests only,
in `worktree_clone_forced_removal/the_detached_child.rs`.
Its two controls live in `removal_completion_forced_arm_tests.rs`.

## `check-the-quotations.py`

Compares every fenced quotation of the page with the range its `<!-- quote-block: path:lines -->` marker cites,
finding the quoted words with every run of whitespace read as one space,
and failing a marker with no quotation after it,
a quotation that is not found,
and a count of markers that does not match the count of comparisons.

## `check-the-inline-quotations.py`

Does the same for every quotation inside a sentence of the page,
against every range the page cites anywhere and against the page as it stood at `328036081b`,
which is the revision the gate-read section quotes when it says what the page used to say.
A quotation that is the name of one of the page's own sections is a cross-reference and is counted apart,
and a quotation spanning an ellipsis is checked as its parts.

## `check-the-citations.py`

Resolves every `path:line` citation of the page to a file in this tree,
checks that the last line it cites exists there,
and reads every number in the tree the run stands in.
A path written short,
as the page writes the wrapper's own source files,
is read under `package/git-policy/cli/src/native/`,
and a name in this folder is read under `doc/planning/`.

## `the-checkers-run.txt`

The three checkers run on the page at the commit that carries its fourth revision,
with the command for each and its whole output.
The last lines are `quotations checked: 3, failed: 0`,
`inline quotations checked: 135, not found: 0, section names skipped: 27, quotations with an ellipsis: 0`
and `citations checked: 336, unresolved: 0, past the end: 0, drifted: 0`.
