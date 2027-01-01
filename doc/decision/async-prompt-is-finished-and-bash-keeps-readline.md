# async-prompt is finished, and bash keeps readline

Decided by the owner on 2027-01-01.

## The decision

Asked whether [`async-prompt`](../../package/async-prompt/cli/README.md) can be called finished,
and told what was missing,
the owner wrote:
"Make it finished.
When you can see nothing wrong with it,
mark it finished for everything."

While the work on that went on,
the owner wrote:
"We're not replacing readline.
If there's something we can't do,
just mark it as a wontfix limitation."

Asked later that day which release should go out,
with "0.1.0 (Recommended)",
"0.1.0-alpha.16" and "No release now" offered,
the owner answered:
"2,
but the readme shouldn't say "finished" - only remove the "unfinished" marker sentence."

So:

- "Finished" covers bash,
  zsh,
  fish and PowerShell alike.
- The README only loses its sentence "EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE".
  It does not call the program finished,
  and the text accepted on 2026-12-23,
  which would have called bash on Linux ready and the other shells unstable,
  is not used.
- The version stays an alpha:
  `0.1.0-alpha.16`.
- bash keeps readline,
  its own line editor,
  as it is.
- What a shell or its line editor does not allow is a limitation that will not be fixed.
  The README lists each one.

## What was tried for bash and left out

**Written by Claude**,
who read "not replacing readline" as also ruling out native code loaded into bash.

readline draws a prompt once and offers a shell script no way to have it drawn again.
bash can load a small compiled add-on with `enable -f`,
and such an add-on can call readline's own functions for a new prompt and a redraw.
It would keep readline,
and run inside the person's shell.

A trial on 2027-01-01 with bash 5.3.20 and readline 8.3.6,
on a pseudo-terminal read through a terminal emulator library,
drew the prompt right after a wrapped typed line,
clear screen,
a completion listing,
a change of window size and twenty results during typing.
On a continuation line it drew the first prompt again,
which a real hook would have had to prevent.
Nothing of the trial is kept in the repository.

## What was fixed before it was called finished

- A repository that keeps its references in reftable shows its branch,
  when `git status` names it.
- A late result in bash and PowerShell on Linux is laid out for the width the window has then,
  and PowerShell draws its prompt again for that width too.
