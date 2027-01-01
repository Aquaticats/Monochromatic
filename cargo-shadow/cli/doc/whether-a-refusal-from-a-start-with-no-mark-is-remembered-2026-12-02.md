# Whether a refusal from a start with no mark is remembered

Unapproved and non-final.
The owner declares completion.
This page lays out choices and builds none of them.

Written on 2026-12-02 by one Pi run on branch
`fix/cargo-shadow-cli-issue-6879-the-scope-starts-mark-takes-a-descriptor-the-process-does-not-hold-so-a-caller-that-holds-9-has-its-command-run-once`,
from `main` at `002d87fb5e`.

## The question

`src/bounded_run_fallback.rs` remembers a manager's refusal of a scope's deadline
(`remember_the_deadline_refusal`,
line 239) only when the start's own mark shows that no command was reached
(`StartVerdict::DidNotRun`).
A start that has no mark at all answers `Unknown`.
So the run prints one line about a start it did not repeat,
hands the launcher's failure back,
and remembers nothing.
Every later bounded call of that process pays one refused start again,
and where the caller holds every number from 3 to 9,
every one of those calls runs its command no time.

That state is issue 6879's own.
Its sentences do not say which way it should go,
and the owner weighs it.
Every way that remembers the refusal from such a start drops the deadline from later calls on words not shown to come
from the manager.

## The ways

### The first: remember only a start shown not to have reached the command

How it works:
nothing changes.
The memory is written after the mark answered `DidNotRun`,
which is a start whose channel ended without a byte,
so no process of the start could have printed the words.
The reason is kept in `THE_DEADLINE_WAS_REFUSED` (`OnceLock<String>` in a release build,
a thread-local in a test build).
`contain` (`bounded_run_containment.rs:415`) answers the weaker path from it before it discovers anything.

What it stores:
one `String` per process,
and only from a start whose mark proves the command never began.

What it gives up:
in the state of issue 6879 a person's bounded calls stay unusable until a number of the range is freed.
Each call pays a refused launcher start and runs its command no time.
The evidence is unchanged,
which is why this is today's answer.

### The second: remember the words from a start with no mark as well

How it works:
`remember_the_deadline_refusal` is called before the `DidNotRun` branch,
so a whole-line refusal over this call's own derived deadline is kept whatever the mark said,
`Unknown` included.

What it stores:
the same one `String` per process.

What it gives up:
the deadline.
Every later call of the process runs in a process group with `RuntimeMaxSec=` on nothing,
and the words that bought that are not proof.
A command that prints the launcher's two sentences as its whole standard error,
over an assignment its own bound lets it compute,
ends the deadline for every later call of the process.
The tool's own stop then has no manager's deadline behind it,
and the run could not tell such a command from a refused launcher,
which is the whole reason the mark exists.

### The third: remember it after the same refusal comes back twice

How it works:
a start with no mark keeps the words and remembers them only when the next call's launcher answers the same sentence
again.
`bounded_run_fallback` would hold one `Option<String>` beside the existing memory,
the first refusal from a no-mark start filling it,
and the second one storing it as the process's answer.

What it stores:
one more `String` per process until the second refusal arrives.

What it gives up:
the same deadline,
on the same unproven words,
one call later.
It costs two refused starts and two commands that ran no time before the weaker path is taken.
A command could still make the second sentence match by printing it twice,
so the words are still not the manager's,
and the "twice" rule needs a control of its own.

### The fourth: ask the manager whether its scopes take the deadline

How it works:
before the first scope start of a process,
the route question asks the manager whether a transient scope accepts `RuntimeMaxSec=`,
with a one-second probe scope of its own and no command inside it.
The answer is remembered as a missing capability.
`control_group_route_one_ask.rs` already holds the one question a process asks its manager,
and this would be a second property on that ask.

What it stores:
the answer inside the route,
which every later call already reads.

What it gives up:
the property `README.md` states,
that no run asks the manager its version first.
A run on a healthy manager pays one probe scope before its first real scope,
measured at 127 ms against 66 ms for a discovery that reads a refusal instead
(`doc/the-discovery-of-a-route-timed-2026-12-01.md`).
It gives up nothing about the deadline,
because the answer is a positive statement about the manager and not words from a launcher:
a command cannot make it say yes or no.
The probe is itself a scope start that can be refused,
so it must be written not to need a mark.

## What is not decided

- The descriptor the mark may take is issue 6849's,
  still open,
  and not this page's.
- This page builds none of the four ways.
  `src/bounded_run_fallback.rs` still remembers a refusal only from a start shown not to have run the command.
