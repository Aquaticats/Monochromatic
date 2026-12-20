# Owner answer of 2026-12-20: the Pi launcher's CPU option carries its unit

On 2026-12-20 eight Pi run starts of one session ended without a run,
because their batch lists said `"cpu": 2`:
the session meant two processors,
and the launcher of `package/pi-shared/subagent-driver` reads the value as a percentage of one processor.
A change that landed the same day refuses a value under 25 and makes a throttled start say that it was throttled
(`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`).
That floor cannot catch a wrong unit above it,
so the owner was asked,
through the question tool at about 10:30 (-05:00),
whether the option's name or value should carry its unit.
The answer covers only what its option's text said;
the text is quoted here.

## The option is renamed

The owner chose "Rename to --cpu-percent (Recommended)".
The option's text:
"How:
the option becomes `--cpu-percent` and the batch field `cpuPercent`;
the old names are refused with a sentence naming the new ones.
Pros:
nobody can write the option without reading its unit.
Cons:
every batch list,
frame call and README example changes at once,
and lists already written by this session and the CLI git session are refused at their next start until rewritten."
The two options not chosen were "Require a unit in the value" and "Keep --cpu as it landed".

This follows the owner's rule of the same day that misuse is met in what the project ships,
before and after
(the section on misuse in `doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`).
