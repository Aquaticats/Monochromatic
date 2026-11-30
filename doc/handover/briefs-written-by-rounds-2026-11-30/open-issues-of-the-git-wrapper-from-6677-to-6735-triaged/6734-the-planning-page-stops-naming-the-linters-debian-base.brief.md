```text
  NAME: git-policy-cli-the-container-planning-page-stops-listing-the-linters-test-image-as-a-debian-base
  KIND: docs
  ISSUES: 6734
  TITLE: The planning page's "Left open" list stops naming the linter's test image among the files that still start from Debian images, and keeps the two it still names
  CPU: 100
  MEMORY: 4G
  QUOTE: doc/planning/git-policy-cli-cachyos-test-containers.md :: `package/linter/monochromatic-lint/test.Containerfile` (base `84f24e75017a...`) still start from Debian images.
  QUOTE: doc/planning/git-policy-cli-cachyos-test-containers.md :: They are other packages, so this change does not touch them.
  QUOTE: package/linter/monochromatic-lint/test.Containerfile :: FROM ${CACHYOS_IMAGE}
  QUOTE: doc/decision/container-base-distro.md :: Base images carry no version tag and no digest; a build an upstream update breaks is a bug to fix at once, never a reason to pin.
  REPORT: what the list said, what it says now, and the two files it still names; the commit and the line you checked each sentence against; what you did not check, and why
```
BODY:
## What this is

`doc/planning/git-policy-cli-cachyos-test-containers.md` is the planning record of which base distribution this
repository's test containers take:
pacman's current packages,
on the newest CachyOS image on its `latest` tag,
decided in `doc/decision/container-base-distro.md`.
Its section "Left open" lists the files that had not moved yet.

Issue 6734 says one item of that list is now wrong,
in its own words:

```text
The planning page's "Left open" section says the linter's test image still starts from a Debian image, and the image now starts from the CachyOS latest image.

… `doc/planning/git-policy-cli-cachyos-test-containers.md:337` to `:345` names `package/linter/monochromatic-lint/test.Containerfile` with base `84f24e75017a...` as one of three files that "still start from Debian images"; the file itself takes its base from the build argument, `package/linter/monochromatic-lint/test.Containerfile:19` (`ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest`) and `:20` (`FROM ${CACHYOS_IMAGE}`), changed at commit `49df95b5cd` (2026-11-29T19:44:32-05:00).
```

That commit is an ancestor of `main` here,
and the Containerfile's own header says why the base is a build argument.
The decision that governs it says how a base may be named:

```text
Base images carry no version tag and no digest; a build an upstream update breaks is a bug to fix at once, never a reason to pin.
```

The list's third item,
at `doc/planning/git-policy-cli-cachyos-test-containers.md:342` to `:343`,
reads:

```text
`package/linter/monochromatic-lint/test.Containerfile` (base `84f24e75017a...`) still start from Debian images.
```

and the list's reason for leaving those files alone reads:

```text
They are other packages, so this change does not touch them.
```

## Your task

One thing:
the "Left open" list says what is true of the files it names today.

1.  Read the list whole before you change it,
    `doc/planning/git-policy-cli-cachyos-test-containers.md:337` to `:345`,
    and check each of the three files it names at its own first `FROM`:
    the file at `package/linter/monochromatic-lint/test.Containerfile`,
    the one at `package/git-policy/cli.fuzz/bin/fuzz-images.ts`,
    and the one at `package/forbidden-strings/cli/bin/snapshot-constants.ts`,
    with the base each one takes and the commit that last changed it (`git log --format=%cI -1 -- <path>`).
    Do not take the issue's word for the two it says still stand:
    the list is the record,
    and you are correcting it to what the files are.
2.  Take the linter's item out of the list,
    and keep the two other files wherever they still start from a Debian image,
    with the base each one's own source names rather than a figure you have not checked.
    The list's sentence about why the change did not touch them stays true of those two and no longer of the linter:
    say what is left and why,
    in the register the section already uses.
3.  Nothing else in the file changes:
    the page's decisions,
    its "Flagged for the owner" item and its other sections stay as they are,
    and no second page is edited.
    This is a correction of one list,
    not a revision of the record.

## What the build has to meet

- **The before and after of the list,
  quoted whole in your report**,
  with each file's own first `FROM` line beside the list's sentence about it,
  and the command you read each one with.
- **What a reader can act on afterwards**:
  a person reading "Left open" learns
  which images still start from a Debian base,
  and nothing there is stale.
- **Once,
  after your last change**:
  the Markdown renderer for the file you changed
  (`pandoc --from=gfm --to=html5 doc/planning/git-policy-cli-cachyos-test-containers.md`),
  read once for the section you touched,
  and the repository's linter on that file
  (the root `mise run lint`,
  or the linter's own task),
  with no finding on a line you wrote.

## How this repository's documents are written

`AGENTS.md`'s documentation rules,
most of all `WR2` (no em dash,
no en dash),
`MD1` (semantic line breaks under 120 characters),
`MD6` (ATX headings in sentence case) and `WRP` (file names and commands in backticks),
and `WR6`:
a moved identifier in a historical record keeps its original text with an in-place note.
This change removes a claim rather than moving one,
so no note is owed by `WR6`;
where you find that a figure the list states is a commit's own,
name the commit.

## What your report must say

What the list said and what it says now,
both quoted whole;
each of the three files with its own base line and the commit that last changed it,
quoted;
the two other files' state,
so a reader knows whether the list still leaves them open;
the render and the lint you ran,
and their output;
what you did not check,
and why;
anything you decided that this brief did not decide,
with the way not taken and what each costs.
