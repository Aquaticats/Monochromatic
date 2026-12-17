# The answer that is only a call written as text, 2026-12-08

Recorded 2026-12-08T12:03:22-05:00,
extended 2026-12-08T12:09:12-05:00 with the second run that met the same state,
and extended 2026-12-08T20:58:51-05:00 with the third and fourth,
and extended 2026-12-08T22:47:16-05:00 with the way out the line gives a run whose work is finished.
This record holds the first two runs' last assistant messages whole,
and names the third and fourth with what is known of them,
so a fixture can copy the shapes after the run folders expire:
`src/a-call-written-as-text-fixture.ts` is that copy of all four,
and a script compared each of its first two texts with the run's own `summary.json` and with the text this page keeps,
and found each equal but for the home folder's name in one path,
which this page and the fixture hold as `someone` in all four texts,
so that no path under a real home folder is committed.
The page's two blocks are the whole text of the first two only,
because the other two are each the length of the second and the fixture holds them.

## What the state is

A run whose last assistant message ends in a tool call written out as text,
with a sentence of prose before it or with none,
has made no call:
the model wrote the element that names a call and the elements that name its parameters as characters,
so nothing ran,
Pi settled,
and the driver took the end of the turn for the end of the run.
The run ends `idle`,
which a coordinator reads as an agent whose work is done and readable,
and the round's time and one resume by hand are what that costs.

## The first run that met it

Run `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1`,
run 1 of the round `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file`,
started on the `rate-limit-fallback` provider with the `writer` model.
Its `summary.json` was written 2026-12-08T09:33:02-05:00 and reads `endReason` `idle`,
`totalMilliseconds` 492902,
101 turns,
one settle,
and 105 tool calls in `sessionStats.toolCalls`.
The message it ended on made none of those calls:
it wrote a `bash` call out as characters.

Read with

```sh
# in the package folder of this repository
mise run //package/pi-shared/subagent-driver:print-the-whole-final-message-of-a-run \
  -- --run-folder=${HOME}/temp/agent/pi-runs/git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1
```

that task printed 344 characters,
which it trims.
The driver's own join of the same message is those characters with one newline in front of them,
345 characters,
because the message's first text part is empty and `textOfParts` joins a message's text parts with a newline
(`src/previews-of-pi-messages.ts`).
That longer text is what the run's `summary.json` keeps under `lastAssistantText`,
and it is the text a fixture copies,
because it is what the driver's own reading of the message sees.
The block below and the fixture hold the home folder's name in the one path of the message replaced by `someone`,
which makes the text three characters longer than the lengths this section gives for what the run wrote.

```text
<｜DSML｜ invoke name="bash">
<<｜place▁holder▁no▁572｜> parameter name="command" string="true">cd /home/someone/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file && sed -n '1055,1120p' doc/planning/cli-git-source-layout-target-tree-files.md</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>
```

The markup names `bash` and one parameter called `command`,
whose value is a `cd` into that round's worktree and a `sed` over a planning file.
It is written with the model's own marker before `invoke`,
`｜DSML｜`,
and it ends with a closing `calls` element that no opening one stands in front of.
The parameter element's opening is itself broken:
an extra `<` and a marker word stand before the word `parameter`,
which is the shape the model wrote,
and the reading of this state takes it as one element.

## The second run that met it

Run `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-1`,
run 1 of the round this record was written in,
started on the same `rate-limit-fallback` provider with the same `writer` model.
That run was working on this very package,
and its last message was an `edit` call written out as text,
so the edit it had built was never made and the run ended `idle` after 68 turns.
Its `summary.json` was written 2026-12-08T12:04:09-05:00 and reads `endReason` `idle`,
`totalMilliseconds` 518581,
68 turns,
one settle,
and 78 tool calls in `sessionStats.toolCalls`,
while the message it ended on made none of them:
it wrote one `edit` call out as characters.

Read with the same task and its own run folder,
it printed 2128 characters,
and the driver's own copy in that run's `summary.json` is 2129,
one newline in front for the same reason.

```text
<｜DSML｜ invoke name="edit">
<｜DSML｜ parameter name="edits" string="false">[{"newText": "/**\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\n */\nconst RECOVERED_REPLY_TEXT = 'recovered';\n\n/**\n The last answer of the run `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1`.\n\n Copied from the driver's own copy of that message, `lastAssistantText` in that run's `summary.json`, which is the text the driver's\n reading of the message joins: the model wrote a `bash` call as the characters of its own call markup, so nothing ran. The record\n `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md` keeps the message whole and says why this copy holds one\n newline more than the package's `print-the-whole-final-message-of-a-run` task prints.\n */\nconst A_CALL_WRITTEN_AS_TEXT = `__CAPTURE_OF_A_CALL_WRITTEN_AS_TEXT__`;\n\n/**\n A last answer that is a report quoting call markup inside its prose, which says something about the run and is no answer that is only\n a call written out as text: the control of the reading's scope, green before the state was read and after it.\n\n The markup in it is a stand-in, written here in the shape the capture above holds rather than copied from a run of its own.\n */\nconst A_REPORT_QUOTING_CALL_MARKUP = 'The call below was written out as text, so nothing ran:'\n  + '\\n\\n'\n  + '<｜DSML｜ invoke name=\"bash\">\\n'\n  + '<｜DSML｜ parameter name=\"command\" string=\"true\">git status --short</parameter>\\n'\n  + '</｜DSML｜ invoke>\\n'\n  + '\\n'\n  + 'Nothing about the tree changed, and the report is whole.';\n", "oldText": "/**\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\n */\nconst RECOVERED_REPLY_TEXT = 'recovered';\n"}]</｜DSML｜ parameter>
<｜DSML｜ parameter name="path" string="true">/home/someone/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run/package/pi-shared/subagent-driver/src/watch-pi-run.unit.test.ts</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>
```

This shape differs from the first:
the marker stands before each element's name,
both parameters are closed,
and the call is an `edit` of two parameters rather than a `bash` of one.
The value of the first parameter is a JSON payload,
and the placeholders it holds are that round's own work in progress,
copied here with the message because this record keeps the text whole,
which shows that a parameter's value may hold anything at all,
call markup of its own included.

## The third and fourth runs that met it

Both runs are runs 2 and 3 of the round this record was written in,
started on the same `rate-limit-fallback` provider with the same `writer` model,
and both worked on this package.
Each last message was read with the package's own task
(`mise run //package/pi-shared/subagent-driver:print-the-whole-final-message-of-a-run -- --run-folder=<the run folder>`),
and the fixture holds what the task printed with its heading line and the newline it ends with taken out.

Run `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-2`:
its `summary.json` was written 2026-12-08T19:53:52-05:00 and reads `endReason` `idle`,
`totalMilliseconds` 27962077,
38 turns,
and 117 tool calls.
Its last message is 3672 characters,
and prose stands before the markup:
one sentence,
"Now I'll add the imports,
the prose constant,
the answering connection,
and the two controls.",
and then an `edit` call written out as characters to the last character of the message.
The driver took it for a finished run after 38 turns,
and the reading as first built here,
which took a message for a call that was not made only when its whole text was markup,
did not take it for one.
Its `summary.json` keeps the same 3672 characters,
with no newline in front,
which fits a first text part that holds the sentence.

Run `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-3`:
its `summary.json` was written 2026-12-08T20:06:38-05:00 and reads `endReason` `idle`,
`totalMilliseconds` 73456,
8 turns,
and 125 tool calls.
Its last message is 3575 characters,
an `edit` call written out as characters and nothing in front of it,
and its `summary.json` keeps 3576,
one newline in front of the text,
for the reason the first run's section gives.

Each of the four messages holds one path under a home folder:
the `cd` of the `bash` call and the `path` parameter of each `edit` call,
which is the folder the model worked in.
The fixture and this page hold `someone` where that home folder's name stood,
in all four texts,
because the scan a merge owner runs refuses a branch that adds a path under a real home folder.
It is the only change of a text,
and a script showed it:
undoing it on each fixture text gives the text the task printed
(and,
for the first two,
the run's own `summary.json` text),
and the third's own `summary.json` text equals one newline and the printed text.

## What the runs' feeds record of them

Each feed holds one `assistant` line per turn:
101 in the first run and 68 in the second.
The last of them holds `"toolCalls":0` and `"stop":"stop"` in both,
and the line before it holds `"toolCalls":1` along with `"stop":"toolUse"`.
So the driver already counts the calls a message's parts name,
and the question it asked about these messages,
whether they held any words,
answered no while the message said nothing writable:
`lastAnswerWasEmpty` is `(message.text === '')`,
and both texts are longer than a thousand characters
(`src/observe-pi-events.ts`).

## What the driver does with it

The driver reads each assistant message for this shape,
and a run whose last message ends in a call written as text is sent one line instead of ending `idle`:
that no call was made and nothing ran,
that the call is to be made again if the agent meant to make it,
and where a run only quoted the call and its work is finished,
that it makes no call and answers in words that it is finished.
That last clause is what the false reading below costs a run at worst:
if a model is told only to make the call again it could run a call nobody meant to run,
and any answer in words already ends a run `idle`.
The package's README says it in its section "How a run ends",
and `src/an-answer-that-ends-in-a-call-written-as-text.ts` holds the reading,
which is true for all four texts above,
and for the same texts with words in front of them,
and false for a report that quotes the same markup and goes on with words after it.
Issue 7008's rule of 2026-12-16: no own tool call, and text ending, white space aside, in a call markup closing tag.
The session decided on 2026-12-08 that a last answer which ends in a call written as text is a call that was not made,
whatever prose stands before it,
because the second run of this round ended on exactly such an answer;
its price is that a true report which ends by quoting a call is sent the line once and ends `idle` one turn later,
and the line tells such a run it may answer in words that its work is finished and make no call.
This record is what that reading's definition was taken from:
it covers the marker `｜DSML｜`,
the element names `invoke`,
`parameter` and `calls`,
and a message whose text ends in a call made of them.
It does not cover another model's way of writing a call as text,
because no run has shown one.

## The controls that hold the line

Four controls stand in the region "A last answer that is only a call written as text" of
`src/watch-pi-run.unit.test.ts`,
each of them sending the line to a run whose last answer ends in a call written as text:

- The way-out control answers the line in words that the work is finished,
  reads the end as `idle`,
  and reads the sentence the line ends with out of `LINE_THAT_ASKS_FOR_THE_CALL_AGAIN`:
  that sentence must say the run makes no call and that its work is finished.
- The silence control lets Pi answer nothing after the line,
  and reads `empty-answer` at the next look.
- The deadline control lets the run's own deadline pass while the line's turn has not settled,
  and reads `wall-clock`.
- The exit control lets the agent program leave while the line waits,
  and reads `pi-exited`.

Each of the last three reads the line as sent once and counted once,
and each refuses `idle`.
They passed on the code as it stood before the way out was written,
which is what makes them guards of behaviour that code already had;
each was shown able to fail by one plant,
taken out again:

- For the silence control,
  the idle arm answered `idle` where `whatASettledRunEndsWith` answered `empty-answer`.
- For the deadline control,
  the deadline arm answered `idle` where `progressAgainstLimits` answered `wall-clock`.
- For the exit control,
  the exit arm answered `still-running` where `progressAgainstLimits` answered `pi-exited`.

The deadline plant first answered `still-running`,
and a run that no bound the watch reads can end never ends:
the scope that ran the suite ended it with SIGTERM after 1795.88 s,
and its unit reported a bound of thirty minutes and `Result=timeout`,
so that plant was replaced by the one above.
Why the unit's bound read thirty minutes where the command named fifteen is not established.

## What was run on the merged tip

The whole unit suite of the package,
on the tips the round's last merges of `origin/main` made:
`52550ba01f`,
`d926119f68`,
and `f8d0fe119a`.
Each ended exit 0,
with 532 PASS lines,
no FAIL line,
and took 467.51 s,
488.50 s,
and 470.51 s.
One earlier run on `f8d0fe119a` ended red:
the guard-copy fixture's removal met a maintenance work item that the git wrapper wrote into the `.git` folder after the walk had passed,
so the removal answered `ENOTEMPTY`,
and the case that refuses a copy of a folder lacking a file of the guard failed.
That file alone passes,
and so does the whole suite again on the same tip,
so the red reads as the fixture's race with the wrapper,
not as the line.
Its type check exits 0 on those tips,
and exits 1 with `error TS2322: Type 'string' is not assignable to type 'number'.` on a line planted for it.
Its oxlint run reads 0 warnings and 0 errors,
beside one parse warning about `task.ts`,
which this round did not touch.
The check that a round still starts after a merge to the driver's source exits 0,
printing a round that started with `endReason` `idle` over one turn.
No real model read the line.

## The searches that found no issue

Each was run against this repository on 2026-12-08,
with `gh issue list --state all --search`,
and none of their answers names this state:

- `tool call written as text`:
  23 issues,
  about other subjects.
- `call markup`:
  14 issues,
  about other subjects.
- `DSML`:
  no issue.

So no issue was closed by the change this record was written for.

This record is unapproved and non-final:
it holds what was read,
and the owner declares the work complete.
