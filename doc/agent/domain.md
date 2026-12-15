# Domain documentation

How the engineering skills should consume this repo's domain documentation when exploring the codebase.

## Source remains authoritative for current behavior

This repo intentionally does **not** maintain a root `CONTEXT.md`,
`CONTEXT-MAP.md`,
or new `doc/adr/` records;
two package glossaries live at `package/music-player/desktop-app/CONTEXT.md`
and `package/music-player/android-app/CONTEXT.md`.
Cached code summaries stale quickly and create false confidence.
Accepted decisions live in `doc/decision/`,
beside the plan or package they govern,
and the one early record that predates that practice stays at `doc/adr/0001-module-test-suite-primitive.md`.
Working understandings,
user-defined meanings,
and accepted decisions are nevertheless recorded beside the relevant plan or package,
with dated evidence and explicit unknowns.
The [understanding practice](understanding.md) describes that record.
Instead:

- **Read the relevant source code directly** on every probe.
   Use codebase search,
   `rg`,
   and file reads to build understanding from scratch.
- **Do not create** a root `CONTEXT.md`,
   `CONTEXT-MAP.md`,
   or new `doc/adr/` records (even if a skill's default instructions suggest it);
   an accepted decision becomes a record in `doc/decision/`.
- **Do not flag** the absence of a root `CONTEXT.md` or `CONTEXT-MAP.md`,
   or suggest creating one.

## Vocabulary and recorded meanings

When naming a domain concept in output (issue title,
refactor proposal,
hypothesis,
test name),
infer the project's terms from the code you just read,
and check the task's recorded user-defined meanings and accepted decisions.
If you're unsure which term the project prefers,
search the codebase for both candidates and use whichever appears more often.

## Architectural decisions

Accepted decisions and their rationale live in `doc/decision/`,
one record per topic (`doc/decision/cli-git-concurrent-commits.md` for example),
with a package-specific record kept beside its code.
Code and git history supply additional evidence about what actually landed.
A proposal or historical experiment is not proof of user acceptance or current implementation.
