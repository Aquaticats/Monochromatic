# Markdown section titles and just-in-time notices

## What belongs in the writing rules, 2026-12-27T05:01:31-05:00

The owner said “Make AGENTS.md do not have rules that we are deterministically enforcing and JIT notifying.”
The clarification was “On JIT notifying:
linter messages count.”

A notice at the point of a violation can carry the whole mechanical instruction.
Only remove the part the check covers.
For example,
`markdown/no-pipe-tables` reports pipe tables and suggests headings or lists.
It leaves HTML tables alone,
so the guidance on HTML tables stays.
The rule checker reports duplicate and reserved codes and the length of overlong rules.
It cannot decide which code is meaningful or where to split a rule.

Codex checked how far the other notices reach.
The Pants wrapper rejected `export-codegen //:monochromatic-lint` and printed the correct `run` command.
Its [target check](../../package/monorepo-task/core-exec/src/pants-goal-refusal.ts) skips globs and macros.
Git checks the worktree destination and explicit paths,
but it cannot tell which files belong to the task or what a brief should say.
The deletion guard runs in Claude Code and Pi.
Other shells still need the literal-path instruction.
In this Codex session,
`rg -r Example` replaced matching text in a disposable example without a warning.
The TypeScript parameter check covers declarations and has
[test and declaration file exceptions](../../package/config/oxlint/src/overrides.ts).
The guidance for uncovered inputs stays.

## Which titles to report, 2026-12-27T05:10:05-05:00

The owner confirmed the design and then removed the four-level writing cap.
The instruction for a would-be seventh level is “beyond 6 levels,
we simply don't report or fix.”
The old cap already appeared in `CLAUDE.md` at `ed1dc1889ac` in June 2025.
Codex found no such limit in the installed Matt Pocock skills.
No skill was blocked.

Codex extended the existing heading check in `9ceaf4fd428`.
Both forms of a missing heading use one diagnostic identifier,
so a bold title in a list of topics is reported once.
The [linter guide](../../package/linter/monochromatic-lint/README.md#section-titles-in-prose-and-lists)
describes the check and the limits of its content edits.
An independent Sonnet review identified the risk that a new heading could absorb a closing paragraph.
The fixer leaves that boundary alone.

The owner chose errors and said “please don't fix the red introduced by these rule(s) yourself.”
This task therefore leaves the newly reported violations to others,
an exception to [the usual cleanup](owner-answers-of-2026-12-23-on-the-repository-linter.md).
Codex tests content edits on disposable examples.
Plain `--fix` keeps its whitespace scope.

## What the checks showed, 2026-12-27T05:16:18-05:00

At `27ebd2ad773`,
Codex ran the Markdown,
fix class,
whitespace,
rule listing and Markdown growth tests through nextest.
All 318 selected tests passed.
The CLI promoted labels and unbolded bullet topics in a disposable guide.
Pandoc rendered `Network` and `Storage` as siblings at level six.
A second content pass kept the exact bytes.
The companion MDX example retained a warning and a numbered procedure,
with reports on lines 3,
5 and 8.
There was no report for the examples beneath its level-six heading.

## Read-only scan, 2026-12-27T05:25:27-05:00

Codex selected 5,362 regular files from 5,713 tracked Markdown and MDX paths.
The scan left out the root configuration's ignored trees,
files under nested configurations and symbolic links.
It did not walk Rust sources for doc comments.
Only `markdown/no-emphasis-as-heading` ran,
with error severity and no fix flag.
The executable built from `27ebd2ad773` reported 14,803 errors in 1,117 files.
The released `0.5.2-alpha.36` reported none on the same path list.
The checkout was live during the comparison.

Of these findings,
14,782 concerned bold lines or labels.
The remaining 21 identified sibling topics,
including a numbered list of options in a handover and a bullet list of function descriptions.
They are matches to the agreed structure,
which can also occur in genuine procedures.
The numbers describe this sample of the checkout and do not predict an exact CI total.

## Installed release, 2026-12-27T06:37:01-05:00

GitHub published `monochromatic-lint-v0.5.2-alpha.37` in run `52094140309` on its third attempt.
The first attempts hit the [macOS runner shortage](../troubleshooting/github-actions-macos-linter-runner-capacity.md).
The [toolchain lock](../../chromapm.lock.json) changed in `832e9acae4a`.
The release merge was `389c2e39c95`.

Codex installed the locked release and checked the CLI with the repository configuration.
The rule was enabled at error severity with a content fix.
The disposable guide produced six heading findings and three independent line-break findings.
Plain `--fix` preserved every non-whitespace character.
`--fix-content` produced the expected outline and a second pass left the bytes unchanged.
The MDX warning and ordered steps kept their original text.
Existing documents still need separate remediation as requested.

## The existing documents, 2026-12-27T10:55:00-05:00

The owner asked another session for the remediation this record left open:
"And we've introduced new monochromatic lint.
Fix what's caught by it too,
repo-wide,
since you're at something adjacent already."

**Written by Claude**,
open to the owner's veto:

- A label that is a topic became a heading.
  That holds where the labelled paragraphs or the list end their section,
  each title is the only one of its words in the file,
  and there is an explanation under it.
- Every other label lost only its bold,
  such as a name with a value,
  a step or a checkbox.
  As headings they would repeat within a file,
  which another rule reports.

A program made both changes from the positions the linter names,
and a second one compared the words of every changed file with those before.
The linter's own line break repairs ran with them.
The templates of the skills for notes and for reports no longer ask for bold labels.

The owner chose "Headings" for the labels on the website pages on 2026-12-27,
over keeping them bold,
which was the recommendation,
and over plain labels.
Each label on "About",
"Portfolio" and "Contact" is a heading under its section,
in English and Catalan,
with its text below it.
The rule holds for these pages like for every other document,
so the linter settings need no exception.
