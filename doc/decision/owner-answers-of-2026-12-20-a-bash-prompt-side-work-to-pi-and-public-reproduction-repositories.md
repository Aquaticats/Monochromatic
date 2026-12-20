# Owner answers of 2026-12-20: a bash prompt to replace Starship, side work to Pi, and public reproduction repositories

The owner answered in one conversation on 2026-12-20,
between about 08:13 and 09:25 (-05:00),
in two sittings of the question tool and in typed messages.
Each answer covers only what its words said;
they are quoted here.
The requirements the owner stated for the prompt before these answers,
with the measurements behind them,
are in [the planning record](../planning/bash-prompt-to-replace-starship.md).

## Which requirement gives way

Asked which gives way,
asynchronous rendering or keeping readline,
the owner typed an answer instead of choosing an option:
"Allow replacing readline,
but each segment needs to be async vs each other and displayed async vs each other too."

The option it answers was "Allow replacing readline",
whose text was:
"Flyline or ble.sh become candidates.
Pros:
async exists today in Flyline's widgets,
and would arrive for Starship through ble.sh if its streaming work merges.
Cons:
changes line editing,
completion and history;
before-enter must be re-hooked;
young code running inside the bash process."

## Whether a broad search for candidates runs

Asked who runs the broad search the `choosing-technology` skill offers,
the owner typed:
"We've seen enough and we can conclude there's no such thing ready-made."
No registry or web enumeration was run.

## Whether a template may express the mask

The owner chose "A template is fine (Recommended)".
The option's text:
"Pros:
existing tools with template functions stay eligible.
Cons:
it is still an expression to write and read,
as the sample shows."

## Where side work goes, and upstream work on tools being dropped

The owner asked,
when the main session built Starship itself for an upstream prototype:
"Hey why are you building starship,
parallelizable work,
and soon to be deprecated by us,
yourself?"
Asked which rules to change,
the owner typed:
"Side work goes to Pi,
but add that in the skill instead of AGENTS.md.
Upstream work on dropped tools is still expected."
And of the skill's description:
"the skill's description needs to be enhanced too because the skill's description is the only thing that always loads no matter what."
Rule `SWK` and the description of the `pi-as-subagent` skill carry this.

## One task for each subagent

Told that one Pi run was vetting Flyline,
ble.sh and plain readline,
the owner wrote:
"what happened to one task per subagent?
I count 3."
The run was narrowed to Flyline,
and a run of its own was started for each of the other two.

Asked whether the skill should close off the reading that one shared report makes one task,
the owner chose "Add the rule (Recommended)".
The option's text:
"Adds to the pi-as-subagent skill,
after A1T:
"V1C:
Each candidate of a vet is its own task and its own agent,
even when the candidates share one report.""

## Whether wrapping a whole segment binds the line editor

Told that Flyline wraps a right-aligned part character by character,
and asked whether "wrap the entire clock" binds the line editor as shipped or the finished prompt,
the owner typed:
"Finished prompt,
but surely we can do more declaratively?
flexbox does this perfectly on web."

The option it answers was "Finished prompt (Recommended)",
whose text was:
"Flyline stays a candidate,
and the wrap is met by changing it:
a fix sent upstream,
or a patched build carried here until it merges.
Pros:
keeps per-segment async that exists today;
the change sits in one function.
Cons:
depends on upstream accepting it or on carrying a patch to code that runs inside your shell;
nothing is built yet."

Asked next which features of flexbox the layout should leave out,
the owner wrote:
"I was saying flexbox only as an inspiration..."
So flexbox is not the model to copy,
and no list of its features was settled.

## Whether `before-enter` must keep working under a replaced readline

The owner chose "In full (Recommended)".
The option's text:
"Rewrite,
warn,
ask and refuse must all work.
Pros:
the guard stays what it is.
Cons:
Flyline qualifies only if refusing can be made to work there,
which needs a test;
if it cannot,
Flyline is out."

## Which line editor the prompt is built on

Told that Flyline as shipped fails `before-enter` in full,
that a small change to Flyline mended refusing and editing but not the Ctrl+C fault,
and that the repaint under plain readline works in the plain case and is wrong until the next prompt in others,
the owner chose "Plain readline (Recommended)".
The option's text:
"Keep readline;
our own program computes each segment,
lays out the first line and repaints it.
Pros:
before-enter unchanged;
layout declared by us,
whole-segment moves included;
no third-party code inside the shell.
Cons:
the first line is wrong until the next prompt after a wrapped input line,
a completion listing,
clear screen or a late segment,
unless we build fixes for each;
everything is ours to write."

## Which segments the first version shows, which shells, and how a value is transformed

Asked which segments the first version shows,
the owner chose every one offered:
"Folder and git branch (Recommended)",
"Git status",
"Masked gcloud account",
"Clock",
"Prompt character (Recommended)",
"Command duration",
"Tool version" and "Shell marker".
With them the owner typed:
"Also support fish,
zsh,
pwsh."

Asked whether the mask is a plain setting or a template,
the owner typed:
"Support `regex`,
like before-enter does."

## How the program reads Git status, and where PowerShell runs

Shown the three vets of reading Git,
the owner chose "Run git (Recommended)".
The option's text:
"Start git status --porcelain=v2 --branch --show-stash as a child process for the segment and parse it,
with optional locks off.
Pros:
Git's own answer in every case;
ending the process cancels it cleanly;
no new dependency or license question.
Cons:
each prompt pays for one process through this repo's git wrapper (about 0.06 to 0.07 s here);
an operation in progress needs its own check."

That option was marked "(Recommended)" before the gates of the `choosing-technology` skill were complete:
each candidate had stopped at source evidence,
none had been run for the vet,
and the question's line that running `git` "took about the same time here as gix did inside Starship" set timings from separate rounds side by side.
Rounds that alternated the two afterwards are in the planning record,
section `What was measured`:
`git` through the wrapper took less time than Starship's status command in each.
The owner was told so on 2026-12-20.

Asked whether PowerShell means Linux only or Windows too,
the owner chose "Windows too",
against the recommendation of Linux only.
The option's text:
"pwsh on Linux and on Windows.
Pros:
the same prompt wherever you use PowerShell.
Cons:
a second platform to build,
run git on,
and test in a terminal there,
before anything ships."

## Public reproduction repositories

Told that a readiness item had not been run because a reproduction repository needs the owner's permission,
the owner wrote:
"I'm permitting public repro repos."
The `troubleshooting-doc` skill now states it as a standing permission.
