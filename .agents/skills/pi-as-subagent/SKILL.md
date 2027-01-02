---
name: pi-as-subagent
description: >-
  One agent gets one task and one hour: split the work before the start.
  On starting or resuming work, send independent side tasks to agents that turn when they benefit
  from parallel work. Keep decisions, integration and edits cheaper to check directly in the main session.
  Use also before starting any subagent, fork or Pi run, arranging a review or audit, or calling a review
  independent. Writing, investigation, routing and brief-writing run on Pi over RPC. A reviewer is a Claude subagent on Sonnet.
  Other Claude subagents are for a writer Pi's pools refuse or work only this session's context can do.
---

# Pi as a subagent

History,
owner quotes and incidents behind this skill:
[The history behind the Pi brief rules and the Pi subagent skill](../../../doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md).

Pi is a second subagent runtime here beside Claude Code native subagents;
a rule saying "subagent" without naming a runtime binds it too.
Drive `pi --mode rpc` through `package/pi-shared/subagent-driver` with the models named at "Who writes and who reviews",
started in the repository where Pi loads `AGENTS.md` (from another folder rule `ATH` is not in its context).
Real coding tasks always go through the driver;
never `--print`.

Every prompt cites rule `ATH` (the model writes scratch to `/tmp` unprompted) and quotes the synthetic-load ban (`NLD`).
Also tell every agent,
in every prompt:

- Run Git only as plain `git`,
  never real Git:
  no `/usr/bin/git`,
  no other absolute path to a Git binary,
  no other route around the wrapper that plain `git` reaches (real Git skips every guard and commit policy).
- Never print the environment (`env`,
  `printenv`,
  `set`,
  even through a filter),
  never read another process's (`/proc/<pid>/environ`,
  `ps e`),
  and name the one variable it wants.
  The driver removes environment variables whose names hold `TOKEN`,
  `SECRET`,
  `KEY`,
  `PASSWORD`,
  `CREDENTIAL` or `AUTH` from Pi's environment;
  keep the sentence because a command can print a token found in a file.
- When it writes code,
  which skill and guide to follow:
  the language's coding skill (`dum-dum-non-ts` for any language but TypeScript,
  `testing-practices` for TypeScript tests) and the package's own guide where one exists,
  named by its path on `main` (git wrapper:
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`).
  Pi lists the skills but loads one only when told.
- If it has a worktree,
  its path,
  and to run every command and make every edit inside it.
- If it runs plain `git` in a throwaway repository,
  to give that run its own `HOME` and `XDG_RUNTIME_DIR` under its run folder,
  and to unset `DBUS_SESSION_BUS_ADDRESS` or point it at a private `dbus-daemon` of the run's own (the wrapper hands pushes to the commit service of the session it runs in,
  and a fixture's directories do not keep a program off this machine's session bus).
- Never to ask the system service manager to act:
  no `systemctl` verb that changes or signals a unit unless it carries `--user` and names a unit the agent started;
  no call on the system bus;
  no `pkexec` or `run0`;
  `--no-ask-password` on every `systemctl`.
  A request needing authorization puts a password dialog on the owner's desktop and waits;
  take its answer from source or measure it in a guest.
- To leave `--tools` unstated:
  it is an allowlist for every tool,
  extension tools included,
  so naming some removes the rest.

Pi saves the session by default and the owner wants that kept,
so a run can be read back or resumed with `--session <path|id>`.
Pi may commit directly on `main`,
which auto-pushes,
and may equally work in a worktree;
worktrees are allowed,
not required.

## Rules for briefs, agents and reviews

DQB:
Before briefing component work,
grep [`doc/decision/`](../../../doc/decision/) and [`doc/planning/`](../../../doc/planning/).
State each decision and amendment bearing on it as the project's own,
with its path and lines.

DQK:
Before briefing package work,
grep that package's `SPEC.md` and `doc/` for the behavior involved.
Quote the deciding lines and never contradict them.

DQP:
Before briefing work,
list the packages' descriptions
(`git ls-files 'package/**/Cargo.toml' 'package/**/package.json'`)
and name in the brief each package that already does part of it.

A1T:
One agent gets one task:
one question answered or one change made.
When half of it could go to another agent with nothing lost,
it is several:
split it first,
even when one file collects the answers.

K1T:
Building code,
vetting a dependency,
a trial on a real machine,
clearing lint errors and writing a record are five tasks for five agents,
also when they serve one feature.

1HR:
One agent gets one hour,
projected from finished runs of the same kind.
A longer start is refused:
`--no-enforce-task-time-limit` is only for a task nobody can split.
Never tell the agent the hour.

H1R:
A run that reaches its hour,
or a finding that adds a second result,
is split and never resumed whole:
each open result gets a fresh agent,
the branch and what stands on it.

V1C:
Each candidate of a vet is its own task and its own agent,
even when the candidates share one report.

FBR:
Briefs of one shape start with one run.
Read its answer as its user would,
with the source open behind each conclusion.
Start the rest when the conclusions hold:
filled-in rows show only that it ran.

RDT:
A brief for a fault names the test that is red because of it,
or asks for that test first.
It gives a cause only as a guess,
unless somebody measured it.

1PC:
A brief for new code says:
write one small piece,
compile it,
run it,
commit it,
then the next.
Before the start,
check that the branch it begins on compiles.

SWK:
On starting or resuming work,
send independent side tasks to agents that turn when they benefit from parallel work.
Keep decisions,
integration and edits cheaper to check directly in the main session.

1FA:
A different task goes to a fresh agent,
never a running or resumed one.
A resumed author answering the review of its own change keeps its task.

NHX:
Ask agents for their best work.
Never give a due date,
rush them or hint at urgency ("asap",
"urgent"),
not even by mentioning a release waiting on them.

NLD:
Quote the ban on synthetic host load in every subagent brief.
Before closing its worktree,
check `ps` and `systemctl --user list-units`,
and stop every process and `systemd-run` unit it left.

PFW:
Run reviews and audits in the background beside the `advisor` tool,
never instead.
Reviewers read whole files named in the prompt and the diff,
never prose.
Never poll or kill it;
it may never return.

IRW:
Independent review means a reviewer from another model vendor than the author,
or the user.
A same-vendor subagent is a second pass:
label it so.

## Agents at once

A loaded computer never holds back the start of an agent:
it thinks in the cloud,
and it sends its own heavy commands out as `AGENTS.md` rule `LXO` says.
Work goes on:
only the heavy command goes elsewhere,
the session's own included.
There is no agent count.
Pi doesn't have a limit to number of concurrent subagents.
Start each independent queued item as soon as it is queued,
each start standing for itself,
and keep the slots filled,
because dozens of agents at once is normal operation.
Runs on briefs of one shape are the exception:
the others are ready only when the first one's answer has been read and holds.
Each provider pool's own measured limit still bounds its runs
(`package/pi-shared/subagent-driver/src/pool-limits.ts`).
Work that fills free slots is the Git wrapper's and nothing else unless the owner names it (scope in `doc/handover/cli-git-rust-implementation.md`).
A tool that slows down with dozens of agents has a defect to fix;
the number of agents is never the explanation and never a reason to start fewer.

Each run is its own driver process with its own run folder and unit name.
Runs in one checkout share its files,
so two in one crate build each other's half-finished edits;
give a run its own worktree whenever anything else is working in the same packages.
Start a run for every independent queued item;
resource limits that add up to more than the host has are ceilings,
not usage,
and are no reason to hold work back.

Check in regularly on subagents that should have finished (past the 90th percentile of estimated time) and have not returned.
`watch-overdue-pi-runs` is that check in the shape rule `MWK` asks for:
it ends when a run is past the 90th percentile of finished runs in `--runs-folder`,
or when `--deadline-seconds` passes,
prints one line per run to act on and nothing else,
and computes the limit itself.
When a line names a unit,
`check-in-on-pi-runs --runs-folder=<folder> --unit=<that unit>` prints its open tool call and the processes under the agent with their age,
state and kernel wait.
Both commands and their options are in `package/pi-shared/subagent-driver/README.md`.

A run sitting in one tool call past the limit its own driver computes is named by that driver with no watch running,
because every start prints what every run going holds open and `check-in-on-pi-runs` prints it too.
Read that run's folder with `check-in-on-pi-runs`,
send it a message as step 5 of "Start a run" says,
and end the hung process by process number.
A quiet feed is usually a long test run.
A message in `inbox/` reaches Pi only between tool calls,
so a tool call that will never return gets the message first,
then has its hung process ended by process number.

## Who writes and who reviews

A writer runs on DeepSeek through Pi and this driver,
and a reviewer runs on Claude Sonnet as a native Claude Code subagent.
This holds for every next launch;
a run that is going ends on the model it started with.
The owner's words and what they replaced:
[DeepSeek writes and Sonnet reviews](../../../doc/decision/deepseek-writes-and-sonnet-reviews.md).

### A writer

A writer is a run that changes code or documents.
It runs on Pi's virtual writer,
`--provider=rate-limit-fallback --model=writer`,
started as "Start a run" says.
No branch has two writers.

A writer that every Pi pool refuses runs on Claude Sonnet,
until Pi takes one again.
A start that had to wait its turn was not refused.
Pi comes first because Sonnet draws far more quota.

Pi has no Claude provider,
so a writer on Sonnet is a native Claude Code subagent the session starts with the Agent tool,
`subagent_type: "general-purpose"` and `model: "sonnet"`.

- Its worktree is made for it under `.claude/worktrees/` before the start.
- Its brief names `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` to be read whole,
  and says in words what the driver enforces for a Pi run:
  no printed environment,
  no edit outside its worktree,
  and no rented machine.
- It has no `pi-` unit and no run folder,
  so the session names it to the branch's merge owner when it starts and when it ends.
- Nothing ends it at its hour:
  start a one-hour wait beside it,
  and when that ends first,
  stop it,
  read what it committed and split what is left.
- It reads its whole context on every answer.
  Start a fresh agent from a brief of at most 1,500 words
  when the context read with an answer passes 250,000 tokens
  (`pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer.ts --mark-tokens=250000 <transcript files>`).
- When it has ended,
  add a section to [how Sonnet 5.6 does as a writer](../../../doc/agent/how-sonnet-5-6-does-as-a-writer.md).

### A reviewer

A long review judges a chunk of changes by many writers that interlock,
all of them together,
such as an integration pass before main or a release.
A single change gets no review:
the session reads the diff itself before it merges.
Judging code that already stands,
such as the findings of a tool,
is investigation and not a review,
however much of it there is.
A design still goes to another vendor's model before the owner confirms it,
as `AGENTS.md` says.
That holds for good
([the owner's answer](../../../doc/decision/sonnet-writes-and-deepseek-reviews.md)).

Every review runs on Claude Sonnet,
as a native Claude Code subagent the session starts with the Agent tool,
`subagent_type: "general-purpose"` and `model: "sonnet"`.
`write-a-brief-for-a-review` writes the brief for a range of commits;
its options are in `package/pi-shared/subagent-driver/README.md`,
"Reviewing a change".
No merge waits for a review
([why](../../../doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md)).
Rerun a reviewer's reproduction before believing a finding.

A Sonnet review of a change Sonnet wrote is a second pass,
labelled so.

### Other work on Pi

Investigation,
routing and writing briefs stay on Pi's virtual writer.

- The virtual writer and the virtual reviewer ask the same members in the same order.
  `package/pi-shared/model-pool/src/models-the-pi-pools-run.ts` is the only place that names them:
  read that file,
  never a copy.
- A `429` before any output moves the request to the next member with the same transcript
  (`package/pi-plugin/rate-limit-fallback/README.md`,
  "Order and refusal policy").
  A member whose window cannot hold the request is passed over for that request alone.
- The driver counts such a run in no pool,
  and no member's room bounds it.
- Work that needs a model which is neither DeepSeek nor Claude Sonnet,
  such as a judge of both,
  runs on Muse Ember 1.1,
  `--provider=vercel-ai-gateway --model=meta/muse-ember-1.1`
  ([the owner's words](../../../doc/decision/deepseek-writes-and-sonnet-reviews.md)).
- Never use the provider `deepseek`,
  standard Neuralwatt or Kimi:
  they are closed.

## Start a run

`pi` is on `PATH` from the checkout;
`command -v pi` finds it at `package/advisor/core/node_modules/.bin/pi`,
and `pi --version` run from `~/Monochromatic` prints a version.
A systemd user unit does not inherit the shell's `PATH`;
`start-pi-run-in-a-worktree` sets the unit's `PATH` and `HOME` itself,
and a launch without them fails in seconds with `spawn pi ENOENT`.
The driver asks the `git` that `PATH` resolves in the folder the run works in whether it is this repository's Git policy wrapper,
and refuses before Pi starts when it is not,
naming the program it found and the folder to put on `PATH`.
The wrapper is the `git` link in `.cache/monochromatic-git-policy-cli-bin` under the checkout,
which `pants --no-pantsd run //:chromapm.install` makes.
`start-pi-run-in-a-worktree` asks the same question before it starts a unit.

1.  From `~/Monochromatic`,
    check that `pi --version` prints a version.
2.  Choose the run's name and branch.
    `start-pi-run-in-a-worktree` makes the run folder `<runs-folder>/<name>-<n>`,
    which is `${HOME}/temp/agent/pi-runs/<name>-<n>` unless `--runs-folder` names another,
    and its scratch folder `${HOME}/temp/agent/<name>-scratch`,
    which it names to the run above the brief and clears beside `keep/` when the run ends.
    Tell the run that the run folder and prompt file belong to the driver and that it deletes only inside its scratch folder,
    with every `rm` path written literally.
    Choose where Pi works:
    its own worktree at `<checkout>/.claude/worktrees/pi-<name>` on `--branch`,
    or the main checkout with `--branch=none` for a small change with nothing else in those packages;
    the launcher makes the worktree and removes it once the run has finished with it.
    Tell the run not to run `pnpm install` in a new worktree:
    the wrapper's commit service relinks its `node_modules` after the add returns.
3.  Write the run's result and its check as one sentence,
    such as "`mvm leftovers` deletes nothing,
    shown by its unit test".
    When it needs an "and",
    split the run now,
    even when one part waits on the other.
    When it says "each",
    "every" or a count of things,
    it is that many tasks:
    split it,
    or write into the brief what an agent that saw only half of them would get wrong.
    Compare its size with finished runs of the same kind,
    which `totalMilliseconds` in their `summary.json` gives,
    and split again when it would pass an hour.
    Then write the prompt to a file.
    Beside rules `ATH` and `NLD`,
    give it the owner's words as the requirement,
    quoted;
    your own reading as a suggestion it may reject;
    the files it must not edit,
    including everything `file-enforcer` generates;
    that it commits its own work with explicit paths as `AGENTS.md` says on the branch checked out where it works;
    and a final report of each change,
    each commit,
    each disagreement and anything it could not do,
    because it cannot ask you.
    The report is its very last message,
    repeated whole if it sends anything after it:
    `summary.json`'s `lastAssistantText` keeps only the last message,
    and `longestAssistantText` keeps a longer message when a later one replaced it,
    so the report survives its answer to a notice.
4.  Start it with `start-pi-run-in-a-worktree`,
    the one start path,
    in the background.
    It makes the worktree,
    the run folder and the scratch folder,
    runs the start's checks,
    starts the driver as its own capped unit,
    waits for the unit to end,
    prints what the start and the unit answered,
    and exits with the unit's status.
    It sets the unit's `PATH`,
    `HOME`,
    slice,
    caps and mount rules itself,
    so this recipe passes no `systemd-run` call and no unit properties.
    The example starts a writer.
    `--name`,
    `--branch`,
    `--prompt`,
    `--cpu-percent`,
    `--memory`,
    `--tasks` and `--wall` are required;
    name the caps and the wall for the task.
    `--wall` stays at or under the time one task has to fit in,
    `TASK_TIME_LIMIT_SECONDS` in `package/pi-shared/subagent-driver/src/run-settings-of-one-run.ts`;
    the launcher refuses a longer one before anything is made unless the start carries `--no-enforce-task-time-limit`,
    which is only for one task nobody can split.
    The prompt names no time and no deadline:
    the driver tells the run when a fifth of its wall clock is left,
    asking it to commit,
    start nothing long,
    end its rented machines and write its report.
    When a fifteenth is left it cuts a tool call that is still open and asks for the report again.
    Long runs get less than those shares,
    by the ceilings in `package/pi-shared/subagent-driver/src/last-stretch-constants.ts`.
    When a quarter of `--turn-cap` is left,
    the driver sends one steering message naming the turns left,
    and at the cap it cuts any open call,
    asks for the report,
    takes one answer,
    and ends the run `turn-cap`.
    From the reserve on,
    a call still open is cut and the report asked for again,
    at most `REPORT_RESERVE_CUT_ROUNDS` times.
    A run that stays silent still ends on its wall clock,
    with no report.
    The driver gives each run's Pi its own temporary folder,
    `temporary-files-pi-wrote` inside the run folder (mode `0700`),
    and starts Pi with `TMPDIR`,
    `TMP` and `TEMP` naming a short path that stands for it,
    so Pi's spilled tool output stays out of `/tmp` with nothing passed here.

    ```sh
    # run from ~/Monochromatic
    node package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts \
      --name=<name> --branch=<branch, or none to work in the checkout> --prompt=<prompt-file> \
      --cpu-percent=<percent> --memory=<size> --tasks=<count> \
      --wall=<seconds, at most the time one task has to fit in> \
      --provider=rate-limit-fallback --model=writer --turn-cap=<sized from past runs>
    ```

    Pass `--turn-cap` when you sized it from past runs,
    or leave it out and the launcher sizes it from the runs folder's finished runs;
    a runs folder with no finished run refuses the start and requires `--turn-cap`.
    Size `--turn-cap` to the task from past runs at every launch:
    read what finished runs of the same kind used,
    narrowing by the run folders' names.

    ```sh
    # run from anywhere; <runs> holds the run folders, and the pattern picks the runs like this one
    jq --slurp '[.[] | select(.endReason == "idle" and (.turns | type == "number")) | .turns] | sort
      | {runs: length, median: .[length / 2 | floor], p95: .[length * 0.95 | floor], highest: .[-1]}' \
      <runs>/*-findings-fixed-*/summary.json
    ```

    Set the cap a quarter above `highest`;
    when too few runs of that kind have finished,
    read every run instead.
    A cap exists to end a run that stopped getting anywhere;
    one that fires on a working run costs a resume and leaves its work uncommitted.
5.  Read progress from `<run>/feed.jsonl` when asked.
    To steer,
    write the message to a file and send it with
    `node package/pi-shared/subagent-driver/src/send-a-note-to-each-run-named.ts --name=<one word>.txt --text=<file> --run-folder=<run>`,
    never by writing into `<run>/inbox/` by hand:
    the command refuses a run that has not started,
    where a file put there by hand makes the folder,
    the run then starts under the next number and never reads it.
    `list-the-notes-a-run-was-sent-and-whether-pi-took-each` says whether Pi took it.
    Pi gets it as a steer while it runs and as a new prompt while it is idle,
    and `--idle-seconds` is how long the driver stays up for one after Pi settles.
    It defaults to 0,
    and a message already in `inbox/` when Pi settles is still delivered.
    Pass a positive value only when you will steer a settled run.
    An entry must be an ordinary file:
    a named pipe is set aside rather than waited on.
    A message Pi refused,
    or an entry that cannot be read,
    stays there as `.failed-<name>`,
    and a later message of the same name that is also refused gets a number after it,
    so nothing replaces an earlier one.
    To end the run early,
    create `<run>/stop`.
6.  Read the result from `<run>/summary.json`,
    which appears last,
    so its presence means the driver has finished.
    `piExit` is there only when Pi's exit was seen,
    so a summary naming `pi-not-stopped` claims nothing about Pi having gone:
    the unit's own cleanup ends that process,
    and its `RuntimeMaxSec` is what bounds the driver when a file system call or a named pipe keeps it alive past the summary.
    `endReason` says how it ended:
    `idle` and `stop-file` exit 0;
    `prompt-rejected`,
    `pi-exited`,
    `turn-cap`,
    `wall-clock`,
    `driver-failed`,
    `model-error` and `pi-not-stopped` fail the unit;
    a Pi that left with a failing status after the run ended as `idle` fails it as `pi-exited`.
    `lastAssistantText` holds the last assistant message whole;
    `longestAssistantText` holds the longest message since its last prompt when a later short message replaced it,
    so the report survives an answer to a notice;
    `sessionStats` holds the cost and names the session file;
    `modelError` holds what the model said when it settled on an error nothing recovered from;
    `modelErrorAttempts` says how many attempts that took;
    `retries` counts the attempts after a model error;
    `rateLimitErrors` counts the model errors that named a rate limit or a quota;
    `feedProblem` names why the feed is incomplete when it is.
    The driver answers a transient model error with another attempt on its own:
    a provider server error,
    a request timeout,
    a dropped connection,
    or a rate limit is retried up to `--retry-cap` times with a growing wait;
    anything else ends the run on its first error.
    Each attempt is a `retry` line on `feed.jsonl`,
    and `summary.json` says what they were.
    A run that used up its attempts still ends `model-error`:
    start it again from the same session file as step 7 says.
7.  For a follow-up after the driver has exited,
    start it again with the launcher under a new name,
    a new prompt file,
    and `--session=<session file>`;
    the launcher makes a new run folder.
    The run works in the worktree of its new name,
    which starts from `--base` and holds nothing the first run committed only on its branch:
    to go on with that branch,
    keep the old name.
8.  Read what it committed with `git log` and `git show`,
    fix anything wrong with further commits,
    regenerate anything `file-enforcer` owns,
    and merge a worktree's branch into `main`.
    Read which suites the agent's report names instead of running them again.
    After merging `main` into the branch,
    run only the compile or type check,
    which is what the agent could not have run on the combined tree,
    and skip that too when `main` was already in the branch.
9.  The launcher removes a worktree it made once the run finished its work and holds nothing uncommitted;
    a worktree it kept stays for you to remove as soon as its unit has ended,
    whether or not its branch has landed.
    Remove it with the wrapper's `git worktree remove <worktree>`,
    without `--force`,
    which refuses a worktree holding uncommitted work.
    The branch stays,
    and a later run of the same name adds the worktree again from it.
    Leave a worktree whose unit is active,
    one a process still works in,
    and one with uncommitted work,
    and say which were left and why.

### Starting the driver by hand

The launcher's unit runs `drive-pi-subagent`,
and that program can be started by hand for a run that needs no launcher.
Give it the options its usage names,
listed under "Command line" in `package/pi-shared/subagent-driver/README.md`:
`--run-folder`,
`--working-folder`,
`--prompt-file`,
`--provider`,
`--model`,
`--wall-seconds` and `--turn-cap` are required,
and `--no-enforce-task-time-limit`,
`--scratch-folder`,
`--idle-seconds`,
`--last-stretch-seconds`,
`--report-reserve-seconds`,
`--session`,
`--retry-cap`,
`--retry-base-seconds`,
`--start-pause-seconds` and `--pi-argument` are optional.
A hand start has no launcher clean-up:
nothing builds a capped unit for it,
no worktree is made or removed for it,
no scratch folder is made or cleared beside `keep/` when the run ends,
and the driver is handed no `--scratch-folder`,
so its first prompt is the brief's text as it stands.
It also skips the launcher's preflight checks and its git-wrapper question,
so the `PATH` and `HOME` it starts with must hold `pi` and the wrapper's `git`.

## Protocol

- One JSON command per line on stdin,
  one JSON record per line on stdout,
  logs on stderr.
  Split stdout on LF only,
  because Unicode line separators are valid inside JSON strings;
  closing stdin ends the process.
- Every command takes an optional `id` that its `response` repeats.
- `{"id":"c1","type":"prompt","message":"..."}` answers `disposition: "started"`:
  accepted,
  not finished.
  A prompt sent mid-run needs `"streamingBehavior":"steer"` and answers `queued`;
  without it Pi rejects the prompt.
  `{"type":"steer","message":"..."}` and `{"type":"follow_up","message":"..."}` also queue during a run.
  `{"type":"get_last_assistant_text"}` returns `data.text`,
  or an empty object when the session has no assistant message.
- Wait for `agent_settled` before reading the final text;
  `agent_end` ends only one low-level run.
  Register that waiter before sending `prompt` or `abort`,
  because `agent_settled` can arrive before the response does.
- A dialog request (`extension_ui_request` with method `select`,
  `confirm`,
  `input`,
  or `editor`) waits for an answer,
  and the source leaves it pending forever unless a timeout field or an abort resolves it.
  Answer each with an `extension_ui_response` carrying the request's `id`;
  `{"type":"extension_ui_response","id":<the request id>,"cancelled":true}` declines it,
  and the driver declines all of them.
  The other UI methods (`notify`,
  `setStatus`,
  `setWidget`,
  `setTitle`,
  `set_editor_text`) need no reply.
- A prompt that cannot start (a missing key,
  for example) comes back as a `response` with an error text and no events,
  so a client that waits only for `agent_settled` waits forever:
  give it a deadline and an exit handler.
- A process holds one active session at a time;
  `fork`,
  `clone`,
  `switch_session`,
  and `new_session` replace it.
  `switch_session` to a file that does not exist still reports success.
  Parallel agents need separate processes.

## Pi quirks

- A Pi agent may end its turn while work it started keeps running (a build or a reproduction in its own scope);
  whoever drives it resumes the session when that work ends.
  Never brief a Pi agent to wait for long commands in one tool call:
  that rule exists only for Claude Code native subagents,
  whose turn end returns to the main agent.
  The driver keeps the run while it sees such work and sends the agent back when it ends;
  for work the driver cannot detect,
  see the rules file on running it in the foreground with a bound.
- A round a restart ended goes on from its own session,
  not from a fresh one:
  the package's resume commands (`resume-every-round-a-provider-error-ended`,
  `resume-one-ended-round-with-a-note-from-the-session`,
  and the resume loop) resume the newest session of its worktree and name the batch to start it.
  The session already holds its turns.
  A round that ended by itself has `summary.json` in its run folder and its report under its `keep/`.
- Before a restart of the machine,
  check that every round still going has a commit of its work on `origin` or a `state-so-far.md` in its `keep/`,
  since nothing under `${HOME}/temp/agent` is counted on to outlast one.
- Leave extensions loaded:
  some providers exist only because an extension registers them,
  and `--no-extensions` made `synthetic` unknown.
- `pi auth check` can print `invalid_state` while the same model works in a real run:
  trust a prompt that gets a reply.
- The repository's `ask-user-question` tool works only in the terminal UI and answers RPC with an unavailable-tool error,
  and `ui.custom()` returns `undefined` at once in RPC mode,
  so the subagent cannot put a question to the human.
- The owner's real home has a `thinking-default` plugin (`package/pi-plugin/thinking-default`) that sets the level on every start and model change,
  whatever the command line says:
  `xhigh` when the model offers it,
  and `high` when it does not (it never picks `max`).
  Leave the thinking level alone:
  pass no `--thinking` and send no `set_thinking_level`.
- In a throwaway folder,
  project `.pi/settings.json` was ignored with no message unless the child got `--approve`;
  other project resources were not tested.
- A multi-block `edit` is rejected whole when any one `oldText` does not match,
  and a `find` given a path as its pattern returns "No files found" with `isError` false,
  so a soft miss and a success look alike until the result text is read.

## DeepSeek V4.1 Flash quirks

- Run it at its middle thinking level (`high`);
  a provider reporting `xhigh` for it sends the same effort.
  Expensive models are not necessarily more trustworthy than cheap models.
- Unprompted,
  it declines a hard or open objective (such as "prove the Collatz conjecture"):
  phrase a hard objective as attempts to make,
  and steer with one concrete next attempt when it stalls.
- It recovers from its own tool-argument slips without help.
- Long thinking leaves the feed quiet:
  check the process state and the time of the last event before calling a run stuck.
- It finds and uses repo docs that already describe the problem,
  including ones that name the cause,
  so a good result may come from the doc and not from its own work.
- It builds more than the problem needs:
  read the diff's scope against the problem.
- Offer your reading as a suggestion to check,
  not an instruction;
  it may disagree and cite the commit that proves it right.
- It may write `.mjs` scratch files despite rule `NMJ`;
  rule `ATH` governs its scratch folder.

The driver's options and files are in `package/pi-shared/subagent-driver/README.md`.
Recorded experiments and protocol evidence:
`doc/agent/drive-pi-as-a-subagent.md`,
`doc/agent/drive-pi-as-a-coding-subagent.md`,
and `doc/agent/pi-goal-extension-driven-through-rpc.md`.
