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

## Public reproduction repositories

Told that a readiness item had not been run because a reproduction repository needs the owner's permission,
the owner wrote:
"I'm permitting public repro repos."
The `troubleshooting-doc` skill now states it as a standing permission.
