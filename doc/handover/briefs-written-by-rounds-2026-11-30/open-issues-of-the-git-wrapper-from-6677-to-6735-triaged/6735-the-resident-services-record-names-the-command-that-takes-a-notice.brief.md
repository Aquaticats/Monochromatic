```text
  NAME: git-policy-cli-the-resident-services-record-names-the-command-that-may-take-a-notice
  KIND: docs
  ISSUES: 6735
  TITLE: The resident service's planning record says which command may take a pushed notice, matching the specification and the README, and its own dated note says when that changed
  CPU: 100
  MEMORY: 4G
  QUOTE: doc/planning/cli-git-resident-service.md :: the next wrapped command that is not machine-read prints it once and removes it,
  QUOTE: package/git-policy/cli/SPEC.md :: A command whose standard error is the null device shows no notice and takes none:
  QUOTE: package/git-policy/cli/SPEC.md :: A command whose output a program reads settles held pushes and shows no notice,
  QUOTE: package/git-policy/cli/README.md :: A command a program reads its output from settles the held records and prints no line,
  QUOTE: doc/planning/cli-git-resident-service.md :: Note 2026-11-04T22:23:58-05:00:
  REPORT: the sentence before and after, both quoted; the specification's and the README's sentences the new one matches, quoted with their lines; the note you added and where; what you did not verify, and why
```
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
A commit returns before its push;
when the push fails,
the commit service leaves a notice under the repository's common Git directory,
and a later command shows it once and removes it.
`doc/planning/cli-git-resident-service.md` is the planning record of that resident service,
and it describes the notice this way at `:1732` to `:1734`:

```text
the next wrapped command that is not machine-read prints it once and removes it,
```

The release narrowed which command that may be,
and `package/git-policy/cli/SPEC.md:10622` to `:10625` says what it is now:

```text
A command whose standard error is the null device shows no notice and takes none:
```

The reason is that the null device is the one stream a command can prove carries nothing to a person,
while a pipe,
a socket and a regular file are each read by someone (`SPEC.md:10626` to `:10632`).
The wrapper's own specification and README state the same rule in two other places:

```text
A command whose output a program reads settles held pushes and shows no notice,
```

at `package/git-policy/cli/SPEC.md:6471`,
and

```text
A command a program reads its output from settles the held records and prints no line,
```

at `package/git-policy/cli/README.md:725`.

Issue 6735 names the mismatch,
in its own words:

```text
The planning record for the resident service still describes which command prints a notice the way the wrapper did before the notice's rule was narrowed, while `SPEC.md` and the README now say which command that may be.

… `doc/planning/cli-git-resident-service.md:1734` reads `the next wrapped command that is not machine-read prints it once and removes it,`.

Done would be that sentence matching `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` on which command takes the notice, with the record's own date line saying when it changed.
```

The change that narrowed the rule is `ed997b00a6` (2026-11-29T22:33:36-05:00,
"a command whose standard error goes nowhere keeps the push-failure notice"),
merged by `23b46df9c3`,
and the package's release-read record names the planning page's sentence as one left standing
(`package/git-policy/cli/doc/release-pass-findings-2026-11-27.md:4105` to `:4107`).

## Your task

One thing:
that sentence says what the release does,
and the record says when it changed.

1.  Read the passage whole before you change it,
    `doc/planning/cli-git-resident-service.md:1724` to `:1745`,
    and every other sentence of the page that says which command shows a notice
    (search the page for "notice",
    "machine-read" and "next command").
    The page is a design record of its own time:
    its other statements stay as they stand,
    and where a sentence beyond the one the issue names says the same thing,
    correct it the same way and say which you found.
2.  Write the sentence to match the rule the release keeps,
    in the page's own register:
    a notice is shown by a command whose output no program reads,
    and the page names the stream the wrapper can prove (`package/git-policy/cli/SPEC.md:10622` to `:10632`),
    never a claim about what the wrapper "machine-reads",
    which is the older wording.
3.  Give the page its own dated note,
    in the form its head already uses
    (`Note 2026-11-04T22:23:58-05:00:`),
    saying what changed and when,
    with the time taken from the clock (`date --iso-8601=seconds`)
    or from the commit that narrowed the rule (`git log --format=%cI -1 ed997b00a6`),
    never from a round figure.
    Place it where the page's own notes sit,
    or beside the sentence if that is clearer,
    and say which you chose.
4.  No other page changes,
    and nothing in `package/git-policy/cli/` is edited:
    the specification and the README already say what this record is being brought into line with.

## What the build has to meet

- **The sentence before and after,
  quoted whole in your report**,
  with the specification's and the README's sentences beside it,
  each with its path and line,
  so a reader can see they now agree.
- **A reader can act on it afterwards**:
  a person reading the planning record learns which command may show a notice,
  and the page's own note says when and why it changed,
  without contradicting anything else on the page.
- **Once,
  after your last change**:
  the Markdown renderer for the file you changed
  (`pandoc --from=gfm --to=html5 doc/planning/cli-git-resident-service.md`),
  read once for the passage you touched,
  and the repository's linter on that file
  (the root `mise run lint`,
  or the linter's own task),
  with no finding on a line you wrote.

## How this repository's documents are written

`AGENTS.md`'s documentation rules,
most of all `WR2` (no em dash,
no en dash),
`MD1` (semantic line breaks under 120 characters),
`MD6` (ATX headings in sentence case),
`WRP` (commands and file names in backticks) and `WHN`
(a record's own time is a second-precise ISO 8601 stamp with its offset).
`WR6` binds a moved identifier:
where the page names a path,
a service unit or a settings file that has since moved,
it keeps its original text and gets an in-place note giving the current value and the date of the move.
The page's head already carries one such note,
and yours follows that shape.

## What your report must say

The sentence before and after,
both quoted whole;
each specification and README sentence the new one matches,
quoted with its path and line;
the other sentences of the page you found saying the same thing,
and what you did with each;
the note you added,
where,
and the time you took it from;
the render and the lint you ran,
with their output;
what you did not verify,
and why;
anything you decided that this brief did not decide,
with the way not taken and what each costs.
