# Which mvm repairs real use has met, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
Read only:
no case was provoked,
no service was started or stopped,
no machine was rented,
and no issue was closed or commented on.

## Sources and version times

- Read the rented-try logs that still stand below `/home/user/temp/agent/`,
  (files named `try-*.log`),
  from `2026-12-29T08:04:17` to `2026-12-30T10:04:42`.
- Read the `mvm` logger file-sink logs under `/home/user/.local/state/monochromatic/log`,
  from `2026-12-25T06:13:10.185Z` to `2026-12-30T10:05:33.897Z`.
  The project log folder in the main checkout held no `[mvm]` record.
- Read the run records under `~/.local/share/mvm/run-records/`,
  from `2026-12-25T10:17:13.903Z` to `2026-12-30T10:38:57.215Z`,
  the provider records and their `run-sweep-messages/`,
  and the kept machine-types file under `~/.cache/mvm/gcloud-machine-types/`.
- `mvm` runs from `main`.
  An installed version is that file's version on `main`,
  read at the latest commit touching `package/mvm/cli/package.json`
  before the log time,
  using commit date `%cI`.
  A repair is in use from the commit that brought it to `main`.

## Issue 7297: not met

The repair in `0.0.267` (`1ce279919b9`) came to `main` at `2026-12-25T05:56:07Z`;
a wait-line follow-up `0.0.269` (`ebb2f7d3dc4`) came at `06:34:14Z`.
A search of the `mvm` logs and try logs matched nothing for:
`refused for a full quota`,
`the quotas of`,
`not trying the ... provider for this run-commit`,
and `runCommitOverChain`.
The only lines naming `--backend local-beam-gcloud` are from single-provider
waits between `2026-12-25T07:04:54Z` and `07:35:26Z`,
under `0.0.270` (`0b87987afdc`);
one reads
`to start on whichever of this workstation, Beam and Google Cloud has room first, use --backend local-beam-gcloud`.
They are not a `run-commit` over the chain.
The fault was at `2026-12-24T23:18-05:00`,
that is `2026-12-25T04:18Z`,
before the earliest kept `mvm` log at `06:13:10Z`;
I could not run the search over the fault's own time.

## Issue 7302: not met

The repair in `0.0.279` (`531170d2564`) came to `main` at `2026-12-25T09:17:06Z`.
A search of the `mvm` logs and try logs matched nothing for:
`asking for the machine types once more`,
`did not finish before its deadline`,
`printed JSON that is cut off or damaged`,
and `machine-types list`.
The kept machine-types file was written at `2026-12-25T12:06:17Z`
and again at `2026-12-29T10:51:06Z`,
but no line says a cut-off list was asked again or the kept list stood in.
The fault was from `2026-12-24T23:39-05:00` to `2026-12-25T00:15-05:00`,
that is `04:39Z` to `05:15Z` on 2026-12-25,
before the earliest kept `mvm` log at `06:13:10Z`.
The fallback log files named for `04:00` to `05:59Z` that day held none of those words;
I could not show the message search over the fault's own time.

## Issue 7303: met and went well

The repair in `0.0.282` (`49a18408fb3`) came to `main` at `2026-12-25T09:43:04Z`;
the wider push and pull change,
`0.0.298` (`0099b9aeb46`),
came at `12:43:45Z`.
The met cases are the failure branch on absent paths.
At `2026-12-25T17:03:42Z`,
installed `0.0.318` (`b72381cf5e6`),
the `gcloudRunCommit` log reads:
`could not bring back <file>: pulling <guest path> from <machine> failed in both ways`.
It then reads:
`What stands at that path on the machine:`,
followed by `No such file or directory`;
the machine is destroyed after that error line.
Further cases at `2026-12-25T20:21:58Z` (installed `0.0.328`),
`20:25:34Z` (installed `0.0.329`),
and `2026-12-27T00:30:33Z` (installed `0.0.384`,
`44f05020dfb`) say the same.
Google Cloud pull attempts at `2026-12-28T02:36:18Z`,
`02:39:08Z` and `02:53:59Z`,
under `0.0.410` (`f52c78322e2`),
warn `could not copy <guest path> by root ... so root reads it over SSH`
and `could not read ... over SSH either` because the path was absent.
The latest line at `2026-12-28T02:53:59Z` went as the wording intends:
both ways failed on the absent path and the message said what stood there.
The first case was at `2026-12-25T17:03:42Z`.
No post-install line shows a file below `/root` that was there coming back;
successful pulls log nothing,
so that part is not shown.

## Issue 7304: not met

The repair in `0.0.288` (`b90b52b1128`) came to `main` at `2026-12-25T11:05:01Z`;
the part that keeps the status and pulled files,
`0.0.379`
(`b6a455d7443`),
came at `2026-12-26T21:35:16Z`.
A search of the `mvm` logs and try logs matched nothing for:
`received message larger than max`,
`ResourceExhausted`,
`printed output larger`,
`exit status was lost`,
`larger than Beam`,
and `16777216`.
The issue gives only the day 2026-12-25 for the fault;
a search of all kept fallback logs for the fault words found none,
so I could not show a positive control over its own time.

## Issue 7311: one leftover machine was ended; later listings could not be read

The repair in `0.0.296` (`1073eb594ca`) came to `main` at `2026-12-25T12:13:53Z`.
It went well at `2026-12-28T11:04:04.204Z`,
installed `0.0.415` (`9ac218e8478`):
`[info] [mvm] [workOnEndedRunMachines] ended <machine> on the libvirt backend, which a run that ended left behind`.
The same log has `destroying VM <machine>` and `VM <machine> destroyed`.
A listing could not be read in the hyper-v pending message file,
mtime `2026-12-28T23:01:21.565Z`,
installed `0.0.417`
(`4c108d83767`):
`could not read the hyper-v listing to find machines a run left: ... Connection timed out during banner exchange ...`;
and `their records are kept for the next command`.
The latest such case is in the ovh pending message file,
mtime `2026-12-29T03:01:08.160Z`,
installed `0.0.418`
(`df9542288c8`):
`could not read the ovh listing to find machines a run left: ... answered 403: This credential is not valid`;
and `their records are kept for the next command`.
Keeping the records is what the repair asks for when a listing cannot be read.
The records themselves were read on 2026-12-30.
Thirty of the hyper-v records name the worktree `work`,
and no machine stands behind them:
they come from two unit test files,
`package/mvm/cli/src/backend/hyper-v/windows-run-commit.unit.test.ts` and `run-commit.unit.test.ts` beside it,
which write into the home of whoever runs them.
Run with an empty throwaway home,
each of the two left one record of the same shape there.
One more hyper-v record,
of a worktree `slow-fetch-win`,
is not explained by these tests;
it stays until the Windows computer answers.
Two ovh records of `2026-12-28T21:57-05:00` have the shape two ordinary unit tests leave,
`package/mvm/cli/src/backend/ovh/exec.unit.test.ts` and `lifecycle.unit.test.ts` beside it,
which answer for OVHcloud with a stand-in and rent nothing.
The owner looked at OVHcloud on 2026-12-30:
"I've checked OVH manually and there's nothing costing money in it."

## Issue 7333: met and went well

The repair in `0.0.414` (`2dc91fde6ab`) came to `main` at `2026-12-28T05:31:23Z`.
It was met in a rented-try log at `2026-12-29T18:41:03.240Z`,
installed `0.0.418` (`df9542288c8`):
`[info] ... [mvm] [streamBeamCommand] the machine did not answer the question whether the command started;`
and `mvm goes on waiting for it`.
That line comes 20.855 seconds after the machine is reported ready.
Five seconds later the log reads
`the spot machine <machine> on beam was taken back by Beam ... the command is lost with the machine`,
with status 121;
the wrapper then rented a Google Cloud machine and that try passed.
No line with `so it is sent again` or `did not start ... after 2 sendings` appears,
so the issue's closing sign,
a real start hung and was sent again,
is not shown.
The fault was observed from `2026-12-27T22:26:45-05:00`,
that is `2026-12-28T03:26:45Z`;
the kept logs in that window hold a template bake and no run-commit,
so I could not show the search over the fault's own time.

## Issue 7336: not met

The repair in `0.0.416` (`91922eecb45`) came to `main` at `2026-12-28T12:07:05Z`,
carrying `141535a72af` and `85f0acee328`.
A search of the `mvm` logs and try logs after that time matched nothing for:
`removed the local run-commit template`,
`remove-template`,
`backing link`,
and `leftovers`.
The only `remove-template` lines in the fallback logs are Google Cloud removals on 2026-12-25,
before this repair,
and no local libvirt removal line appears anywhere I read;
I could not show a positive control for that message.
The issue comment says the real case was checked at 12:08 UTC on 2026-12-28.
The run-commit folder's mtime is `2026-12-28T12:08:00.901Z`,
and it holds no template named in the issue and no hidden link,
but that is not a log line.
No kept log line names this repair in use.
