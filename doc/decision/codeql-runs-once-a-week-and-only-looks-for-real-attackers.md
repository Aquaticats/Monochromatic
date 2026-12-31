# CodeQL runs once a week and only looks for real attackers

Decided by the owner on 2026-12-31,
in the question tool,
at about 07:52 and 08:11 -05:00.
The page was **written by Claude**.

## The answers

What should happen to the scan:

> 2. Weekly,
>    and only real attackers

The option said:

> It runs once a week,
> counts only what comes from the network as an attacker,
> and skips tests.
> I sort what is left once,
> so that a new finding stands out.

How a new finding reaches somebody:

> 3. The run fails

The option said:

> The weekly scan ends red while findings are open,
> and GitHub sends you an e-mail.

## What the scan does now

[`codeql.yml`](../../.github/workflows/codeql.yml) runs every Monday and by hand,
and no longer on pull requests.
It uses CodeQL's own default for who counts as an attacker:
[what comes over the network][threat-models].
GitHub's page says that the wider setting only works for Java,
Kotlin and C#.
The trial shows that it changes the results for TypeScript and Rust as well.

It does not read tests and what only tests use.
Claude also left out paused and deprecated packages,
because [they get no work](when-a-package-is-active-quiet-paused-or-deprecated.md),
and the scripts kept beside documents in `doc/`.

The last job fails while a finding is open on `main`.
Its log says only how many are open,
because the log is public and the findings are not.
GitHub [sends the e-mail about a scheduled run](https://docs.github.com/en/actions/concepts/workflows-and-actions/notifications-for-workflow-runs)
to the person who last changed its schedule,
if that person has e-mail for GitHub Actions turned on.

It also fails when GitHub could not process the newest result of a part.
That happened to the first such scan on 2026-12-31:
the job of the large Rust part ended green,
GitHub recorded "Unknown Error" for its result and kept the 2,221 older findings.

A finding is closed by repairing it or by dismissing it with a reason on the Security page.
Whoever reads a finding closes it in the same go:
the 77 findings of the Git wrapper were read on 2026-12-27 and stayed open.

## Why

The scan ran every night for about 155 machine minutes.
On 2026-12-31 it had 4,265 open findings,
2,359 of them in test files.
Nobody had dismissed one since 2026-05-14.

The setting `threat-models: local` counted the command line,
the environment and every file as an attacker.
So each tool that opens a file its user named was reported.
A trial without it
([run 52962931229](https://github.com/Aquaticats/Monochromatic/actions/runs/52962931229))
found 209 in place of 1,723 in TypeScript,
84 of them outside tests,
and 3 in place of 97 in the desktop music player.
The trial was ended before its largest Rust part finished.

Claude read 14 of the 84 in the code.
None was a security hole.

## Not chosen

- Turning the scan off,
  which Claude recommended because the 14 were false alarms.
- The same narrower scan every night:
  it finds the same for seven times the machine time.
- One GitHub issue that says how many findings are open,
  which Claude recommended because an issue stays until the work is done.
- A note at the start of a session.

[threat-models]: https://docs.github.com/en/code-security/how-tos/scan-code-for-vulnerabilities/configure-code-scanning/customizing-your-advanced-setup-for-code-scanning#extending-codeql-coverage-with-threat-models
