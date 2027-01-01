# Checking the cleanup deadline on the installed Cargo shadow

## Units-only pass at 2026-12-21T00:00:14-05:00

For [issue 6376][issue] Pi measured the installed `0.1.5-alpha.58` with
`cargo-shadow lean run --dry-run --only units --deadline-minutes 1`.
It took 134.247 seconds on 17 checkouts.
Work to collect toolchain pins ran before the selected pass could observe its deadline.
The units pass does not consume that information.

Codex verified the change in `1e2ae795e0c`.
The command skips those reads for mechanisms that do not use them.
Where it needs pins it observes the deadline and keeps an incomplete inventory from authorizing a removal.
An optimized build on ten checkouts ended in 60.117 seconds.
Codex dispatched [the alpha release][release] and verified [the published Linux archives][publish].
The toolchain update in `76123f30678` moved only the Cargo shadow entry and lock digest.

After the frozen install the checkout's normal `cargo-shadow` reported `0.1.5-alpha.59`.
The same command on five checkouts ended in 60.010 seconds.
It reported stopping after 229 of 45,742 profile directories.
These are wall times against the one-minute bound.
The sets of checkouts differed,
so the timings do not establish a speed ratio.
The runs used disposable state and cache directories,
removed nothing and did not restart the scheduled job.
The [systemd comparison][scope] records the separate evidence for empty-scope recovery.

## What the dry run records

The installed release printed "the next run continues after it" on the progress line,
then correctly reported "a dry run records no position" in the summary.
Only the summary knows whether a run saves progress.
Codex reproduced the contradiction with the stopped tree test and removed the promise from both progress lines.
The commands in `d64866b17cf` and `7103ad6a8de` leave cleanup behavior unchanged.
The focused nextest selection passed both tests and Clippy passed.
An optimized build ran the same dry run in 60.011 seconds.
Its progress line named the last directory and the summary said it saved no position.
This wording change postdates `0.1.5-alpha.59`.
This record cites no owner sign-off on issue 6376.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/6376
[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/50729842279
[publish]: https://github.com/Aquaticats/Monochromatic/actions/runs/50730024191
[scope]: ../../../../doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md

## Linux musl archive and Pi cleanup at 2026-12-21T00:02:20-05:00

Pi checked the x86-64 musl archive from the same release against the digest in `chromapm.lock.json`.
In a clean container its `--version` and `lean run --help` both exited 0.
The help named the deadline and dry run options.
Pi copied the output from the stopped container while the run was active.

Codex checked Podman's live record during that run.
The `pi-container-of` label named the outer driver service even though the commands ran in inner scopes.
The agent finished with an idle summary.
The launcher reported one removal,
Podman recorded the removal after the exit,
and a lookup by the same container ID confirmed it was gone.
This exercised the fix for issue 7052 in ordinary use.

## Scheduled use and the corrected release at 2026-12-21T00:29:02-05:00

The scheduled service started at 2026-12-21T00:17:33-05:00 without intervention.
Codex matched its `MainPID` to the executable under the installed `0.1.5-alpha.59` directory.
That is evidence of adoption by the actual job.
The one-minute bound was measured separately on the installed command.

Codex dispatched [the wording correction][release60],
verified [the published Linux artifacts][publish60] and installed `0.1.5-alpha.60`
through the frozen lock at `d9c1f33b1a6`.
Only the Cargo shadow row and the lock digest changed.
The installed command reported the release and ran the same one-minute dry run in 60.009 seconds.
It saw four checkouts and stopped after 479 of 45,749 profile directories.
The progress line named the last directory.
Only the summary described the next run and it said no position was saved.
The existing scheduled process was left running.

[release60]: https://github.com/Aquaticats/Monochromatic/actions/runs/50734320096
[publish60]: https://github.com/Aquaticats/Monochromatic/actions/runs/50734550360

## Scheduled passes checked at 2026-12-21T12:05:25-05:00

Codex read the scheduled service's journal from 00:17 through 11:15 on December 21.
Grouping the final free space lines by executable and process showed one pass on `0.1.5-alpha.59`
and seven on `0.1.5-alpha.60`.
The pass ending at 11:14:27 listed 45,771 profile directories in 48 seconds.
Its older compiler sweep read all 45,771.
The access time pass reported 11,466 units removed (8.59 GiB).
The report listed 76 checkout targets outside that profile count and kept unreadable units.
Systemd measured one hour,
27 minutes and 25 milliseconds for the whole invocation.
The one-minute bound applies to the separate dry run.
The next scheduled process started at 11:15:27 and used the installed `0.1.5-alpha.60`.
Codex [reported the results][scheduled] without restarting the service.
This check cites no owner sign-off on issue 6376.

[scheduled]: https://github.com/Aquaticats/Monochromatic/issues/6376#issuecomment-7920149028
