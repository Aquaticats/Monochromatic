NAME: pnpm-shadow-readme-says-what-it-adds-to-the-environment-and-which-argv0-the-real-pnpm-sees
KIND: docs
ISSUES: 6757
TITLE: One README passage says what the shadow adds to the environment and which argv[0] the real pnpm sees, each sentence checked against a run
PROCESSOR: 400
MEMORY: 12G
QUOTE: package/pnpm-shadow/cli/README.md :: For every command line except a lone version or help word, the shadow replaces itself with pnpm (`exec`): no wrapper process stays resident, and pnpm's exit status and signals are pnpm's own.
REPORT: whether the finding held and what showed it; the passage you added, whole, and where it stands; which sentence rests on which run or source line; what a compiled program and a script each printed for argv[0]; the two variables' contents as measured, masked; what you did not verify
BODY:
## What this is

`package/pnpm-shadow/cli` is `pnpm-shadow`, one of the four shadow tools of this repository: a program that stands in front of another on `PATH`.
Started as `pnpm` it warns on standard error about a workspace manifest whose dependency version is not `catalog:`,
`catalog:<name>` or `workspace:*`,
then runs the real `pnpm` with the arguments untouched;
every other command goes straight to pnpm.
Its record is `package/pnpm-shadow/cli/README.md`;
the package has no `SPEC.md` and no `doc/` folder,
so that README is everything a reader has.

`README.md:140` to `148` says how the shadow hands over:
"For every command line except a lone version or help word, the shadow replaces itself with pnpm (`exec`):
no wrapper process stays resident,
and pnpm's exit status and signals are pnpm's own."
Nothing there,
or anywhere else in one place,
says what the real `pnpm` receives besides its arguments.

The project decided on 2026-11-30
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of 2026-11-30 at about 07:40",
subsection at line 2712):
"every finding of the two reads is filed as an issue and gets a round,
and each fix goes out as an alpha with a read" (lines 2725 and 2726).

The finding is issue 6757,
which carries the measurements and the lines.
Read it whole before you write.

## Your task

One thing: the README says what the shadow adds to a `pnpm` call, in one passage a reader meets before they need it.

- The two variables: `PNPM_SHADOW_GUARD`, which holds a mode word,
  the process number,
  the hop count and a resolved local path,
  and `MONOCHROMATIC_SHADOW_STARTED_BY`, which holds a mode word,
  a process number,
  a birth time,
  the crate name and the version.
  They are added on every start,
  and nothing is stripped from the environment.
  The README names each once today, in two separate sections (`README.md:187`, `:217`), and never says what a program receives.
- `argv[0]`: a compiled `pnpm` started through the open file sees its own absolute path,
  where a plain start gives it `pnpm`;
  a script's `$0` is its path either way.
- What a `pnpm` the real one starts inherits: both variables.

Two things this brief does not decide and your report must:

- whether the passage belongs in "How it hands over" or in a section of its own.
  Put it where the reader who wonders what their program saw will find it,
  and say why there.
- whether the two sections that name a variable keep their mention.
  They explain the loop guard and the arrival marker,
  and a reader of those needs the name;
  a pointer from them to the new passage, or the passage standing beside them, is yours to choose.

## What the build has to meet

- **A control shown red first**: this task changes documents only, so the red is a check rather than a test.
  Before your change, search the README for each of the three things a reader needs
  (the two variable names with their contents, the `argv[0]` a compiled pnpm sees, that nothing is stripped)
  and show that at least one of them is not findable in one place;
  quote the search and its answer.
- **A fixture with its own `HOME` and `PATH`**: every sentence you write that claims what a program receives is checked against one run of the shadow in a folder of the round's own,
  with `HOME`, `XDG_RUNTIME_DIR` and `PATH` made for it,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  a stand-in `pnpm` that prints both variables and their child's copy,
  and a compiled stand-in that prints `argv[0]`.
  A control without the shadow in front tells you what a plain start gives.
  Say in your report which sentence rests on which run;
  a sentence you cannot check that way rests on a source line you name.
- **What a person sees afterwards**: a reader who wonders what their program received finds,
  in one place reachable from "How it hands over",
  both variable names,
  what each holds,
  that nothing is stripped,
  that the real pnpm's own children inherit them,
  and the `argv[0]` a compiled and a script `pnpm` each see,
  with no sentence that a run contradicts.
  Mask any local path you quote; do not paste a listing of the environment.
- **The package tasks, once after the last change**: `mise run //package/pnpm-shadow/cli:lint`.
  No code changes, so `lint:clippy` and `test` are not yours to run;
  say in your report that they were not run and why.
- **Render the README once** (`pandoc --from=gfm --to=html5`) and read the passage in the output,
  because a Markdown rule about code spans or line breaks is invisible in the source.

## What the report must say

Whether 6757 held and what showed it;
the search that showed the gap before your change, and its answer;
the passage you added, whole, and where it stands relative to the sections around it;
which sentence rests on which run, and which on which source line;
what a compiled stand-in and a script each printed for `argv[0]` through the shadow and through the control;
the two variables' contents as measured, with any local path masked;
the render's answer;
the tasks you ran and the ones you did not, and why;
what you did not verify, and why;
and that every process and unit your round started is gone.

**The rules this brief keeps**,
quoted from `AGENTS.md`:

- `BRQ`: "Briefs and notes carry as requirements only what the user decided, stated as the project's own, citing its record, implying no human owner; own ideas are suggestions; inferred ones: ask first."
- `DQB`: "Before briefing work on a component, grep `doc/decision/` and `doc/planning/` for its records; state each decision and amendment bearing on the task as the project's own, with path and lines."
- `DQK`: "Before briefing work on a package, grep that package's own `SPEC.md` and `doc/` for the behaviour the task touches; a brief never contradicts them, and quotes the lines that decide."
- `NHX`: "Never rush an agent or give it a due date, not even by hint ("asap", "urgent", a release waiting on it); any sense of hurry lowers its work. Briefs ask for the best result."
- `A1T`: "One agent gets one thing: a brief holds a single task, and a different task goes to a fresh agent, never into a running or resumed one."

This brief leaves out every rule that `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` already carries,
which you read first.
Write no commit line that closes an issue, and close no issue:
the owner declares completion.
