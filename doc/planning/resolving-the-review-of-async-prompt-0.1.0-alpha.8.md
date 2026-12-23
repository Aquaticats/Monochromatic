# Resolving the review of async-prompt 0.1.0-alpha.8

Written 2026-12-22.
The owner accepted one release holding every fix,
and the four parts turned on
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section "How the fixes from the alpha.8 review ship").
The review was done on 2026-12-22 at commit `69ffa0b0`;
its file is outside this repository.
Every fix listed under "What the release holds" was merged on 2026-12-22 for `0.1.0-alpha.9`.
The finding held back from this record at first:
entering a folder could run a program that folder's repository named,
through `git status`.
The prompt now sets `core.fsmonitor=false` and `safe.bareRepository=explicit`.
A content filter named by a folder's own `.git` settings still runs,
as under `git status`.

## What the release holds

Every fix ships together,
each with a test.

- A Git mark or tool version stays after its fresh result is empty.
  Read in code:
  the worker writes no result for an empty text,
  so the folder's last value is never removed.
- A late paint in bash and PowerShell can erase the last line of a command's output.
  Measured by the review,
  and again on the fixed versions (see "Outcome").
- Each repaint reads the time again,
  so the clock and duration move.
  Read in code (`rendering_the_prompt_from_the_command_line.rs`).
- zsh drops the window-size handler when the hook's load function returns.
  Reproduced with zsh 5.9.2;
  `setopt no_local_traps` keeps it.
- fish leaves finished values dimmed.
  Seen by the review on fish 3.7.0:
  reproduce on the installed fish first.
- A rewrite that changes nothing shows the whole Google Cloud account,
  against the design's section on the account mask.
  Seen by the review,
  not repeated here.
- Git status and tool versions run even when no line names them.
  Read in code.
- The remembered row count is written and the layout ignores it
  (`laying_out_the_prompt.rs`,
  parameter `_reserved_rows`),
  although the owner chose to remember rows per folder.
- User and host,
  jobs,
  container and network namespace are not in the shipped lines.
  The owner chose that the first version shows them,
  and also accepted a configuration draft whose lines omit them.
  Accepted:
  add them.

## Not in this batch

- Repeated configuration notices and the `<U+FE0F>` text in folder names:
  cosmetic.
- Merging the separate process starters and `PATH` searches,
  and remembering tool versions:
  separate work,
  not faults the review showed a user meeting.

## Unknown

Nothing was run on Windows or in OdyTTY by the review.

## Outcome

Written 2026-12-23.

`0.1.0-alpha.9` held every fix listed,
and `0.1.0-alpha.10` followed it.

With eight bash shells pinned to one CPU,
alpha.8 lost the last line of output in 59 of 640 commands and alpha.9 in none;
alpha.10 lost none of 640,
while alpha.8 beside it lost 17 of 320.

[Issue 7186](https://github.com/Aquaticats/Monochromatic/issues/7186) was a second fault,
not the early paint the review took it for:
the worker of a prompt left by an empty Enter painted over that prompt.
alpha.9 had it,
and alpha.10 checks the line editor before every paint.

alpha.9 did not compile for Windows.
alpha.10 does,
the package's `lint` task now lints the Windows build,
and the package tests passed natively in a Windows guest.
