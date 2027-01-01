# Resolving the review of async-prompt 0.1.0-alpha.11

Written 2026-12-23.
The review is the second by the same outside reviewer,
done on 2026-12-23 at commit `071f3567769`;
its file is outside this repository.
The owner first asked for it to be explained,
then said "Do what we need to do."
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section "The second review of async-prompt,
and speed tests").
Every fix is in `0.1.0-alpha.12`,
each with a test that failed on the source of `0.1.0-alpha.11`.

## What the reviewer found

- In bash each late segment waited half a second on a kernel that names bash's wait differently
  ([the names](../troubleshooting/linux-names-the-same-wait-differently-in-proc-pid-wchan-on-each-kernel-build.md)).
  Both names are accepted now,
  with any ending a compiler adds.
  An answer the program does not know costs half a second once for each prompt,
  no longer for each segment.
- A tool version stayed after its file was deleted.
  A segment that is switched off in the folder now clears its kept value.
- Pressing Enter quickly could cost a prompt row
  ([issue 7186](https://github.com/Aquaticats/Monochromatic/issues/7186)).
  The worker looks at the shell after it has drawn the rows,
  right before it writes them,
  and PowerShell's hook takes its "prompt is drawn" marker away when Enter leaves the prompt.
- zsh and fish dimmed finished values on a later redraw.
  The worker keeps the results until the prompt ends.
- PowerShell on Linux replaced a line reader from the person's profile.
  It is called now,
  with the status of the last command.
- fish froze when its worker was killed.
  It asks whether that very worker still runs before it writes to its pipe.
- A rewrite that only adds text showed the whole Google Cloud account.
  It shows stars now.

## What was found while fixing

- A paint that was still waiting when a command started could land on a full-screen program,
  half a second later.
  Seen in a test on the old source,
  never reported by a person.
- fish could keep one old value until the next prompt:
  it drops a repaint asked for during a repaint
  ([what fish does](../troubleshooting/fish-drops-a-repaint-asked-for-during-a-repaint.md)).
  The new speed test found it.
- An outside review of the fixes
  (Pi's reviewer,
  from another model vendor than the author) found that a reused process number could still freeze fish,
  that a worker killed between two steps of its clean-up left its folder,
  and that text added between the characters of an account left it readable.
  All three are fixed.
  A second pass by the same reviewer over those fixes found nothing that had to change;
  what it named is under "Left as it is".

## Measured

On a GitHub runner,
whose kernel gives the other name,
the last segment in bash took 2028 ms with `0.1.0-alpha.11` and 18 ms with the fixes
(middle of 25 prompts each,
taking turns;
run 51494276239).

With four or eight shells held to two processors and Enter pressed every 120 ms:

- PowerShell on Linux:
  61 of 212 prompt rows were gone from the screen with `0.1.0-alpha.11`,
  and none of 212 with the fixes.
- bash:
  rows were painted over on 4 of 80 screens of ten prompts with `0.1.0-alpha.11`,
  and on none of 80 with the fixes.

## Left as it is

- **The remembered row count can leave a blank row** after a prompt that needed more rows.
  The reviewer would drop it;
  the owner chose it on 2026-12-20,
  and the README describes the blank row.
- "EXTREMELY UNSTABLE" stays at the top of the README.
  The reviewer would take it off for bash on Linux.
  Asked on 2026-12-23,
  the owner chose to wait for a week of daily use of `0.1.0-alpha.12`.
  On 2027-01-01 the owner had the program finished for every shell instead
  ([decision](../decision/async-prompt-is-finished-and-bash-keeps-readline.md)).
- **A worker killed in bash,
  zsh or PowerShell leaves its results folder** until the person logs out.
  It holds only what the prompt showed.
- **fish can still wait** when its worker is killed in the moment between the question whether it runs and the write.
  Ctrl+C ends that wait,
  and the README says so.
- **A result that cannot be written** makes the worker ask fish again without end,
  with pauses that double:
  fewer than twenty signals in an hour.
- A rewrite that replaces something is a mask,
  whatever is left to read.
  `@` replaced by ` at ` keeps an address readable,
  and no check can judge every wording;
  the person wrote that rule.
- **Repeated notices and the name of U+FE0F in folder names** stay cosmetic,
  as after the first review.

## Unknown

The reviewer ran neither Windows,
OdyTTY nor fish 4;
this repository's tests ran fish 4.9.3 and both kinds of Windows machine.
