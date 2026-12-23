# Who makes the Windows job object for async-prompt: technology vet (2026-12-20)

Not final and not approved.
This report scored `win-custody` `0.1.7` first as its non-final result after scoring every validated finalist;
the owner chose `windows` `0.101.0` on 2026-12-21 against that suspended order
(see section `Status and lifecycle phase`).
The adoption record is [the adoption record][adoption record].
No product,
dependency or configuration changed.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

The owner chose `windows` `0.101.0` on 2026-12-21 against the suspended scored order.
The scored order put `win-custody` `0.1.7` first at 97/112 = 86.6,
with `windows-sys` `0.101.0` second at 93/112 = 83.0
and `windows` `0.101.0` third at 92/112 = 82.1;
the owner's choice,
not the arithmetic,
decided.
The lifecycle phase is `Adopted`.
The adoption record is [the adoption record][adoption record].

The recommendation in section `Weighted scoring` was suspended as of 2026-12-21T03:50:00-05:00,
pending the owner's preference:
of the frozen weights,
only C1 and C2 name a source (the owner's requirement);
the skill gives every other criterion weight 1 and has each raised from 1 to 5.
The coordinating session ran that matrix over the published ratings,
which reproduce this report's totals.
At weight 1 for C3 to C7 the baseline order is unchanged,
with `win-custody` at 86.7,
`windows-sys` and `windows` at 85.0;
raising C5 alone to 3 or more puts `windows-sys` first,
raising C6 alone to 3 or more puts `windows` first,
and under the frozen weights lowering C3 alone to 1 puts `windows-sys` first.
By the skill's section `Sensitivity`,
the controlling preference goes to the owner;
it was asked on 2026-12-21 and the owner answered on 2026-12-21 with "windows (Recommended)".

- Status:
  report created 2026-12-20 with context,
  frozen criteria,
  candidate ledger,
  screening,
  and targeted source evidence for every candidate;
  updated by the discovery,
  category screening and owner-constraint runs recorded in the report metadata;
  updated 2026-12-21 by the scoring run `score-the-windows-job-object-finalists-1`
  with the validation outcome of every finalist,
  ratings against the frozen criteria and weights,
  score arithmetic,
  the complete sensitivity matrix,
  pros and cons,
  the complete ranking and adjacent reasons,
  and the recommendation;
  updated 2026-12-21T12:03:00-05:00 by the adoption-record run
  `adopt-windows-for-async-prompts-job-object-1`
  with the owner's choice of `windows` on 2026-12-21 against the suspended scored order,
  lifecycle phase `Adopted`,
  and the adoption record;
  not final and not approved.
- Lifecycle phase:
  validated and scored;
  every finalist has a finalist-validation record whose outcome is recorded in section `Finalist validation outcomes`;
  the frozen criteria and weights in section `Frozen criteria and weights` were applied unchanged;
  the complete ranking is stable under every defined one-at-a-time sensitivity test;
  the owner chose `windows` `0.101.0` on 2026-12-21 against the suspended scored order;
  lifecycle phase `Adopted`,
  with the adoption record at [the adoption record][adoption record].
- Candidate ownership:
  this report owns every candidate in its ledger and records each candidate's
  screening,
  targeted source evidence,
  validation outcome and score in this report.
- Recommendation and scoring:
  the report's non-final scored recommendation was `win-custody` `0.1.7`;
  score 97/112 = 86.6;
  runner-up `windows-sys` `0.101.0`,
  93/112 = 83.0;
  the owner chose `windows` `0.101.0` on 2026-12-21 against that suspended order;
  ratings,
  arithmetic,
  sensitivity,
  pros and cons,
  ranking and adjacent reasons are in section `Weighted scoring`.
- What was done and checked:
  earlier runs read the context and design,
  froze criteria and weights,
  ran discovery and screening,
  wrote targeted source evidence,
  applied the owner's worker-self-assignment constraint,
  and wrote the finalist-validation records in the report's finalist-validation folder;
  this run read the Pi brief rules and governing skill,
  checked each finalist's validation record against the skill's failing-suite rule,
  recorded every finalist's outcome with its evidence,
  rated C1 to C7 from 0 to 4 with evidence and confidence,
  computed earned and normalized scores,
  ran the one-at-a-time sensitivity matrix,
  wrote pros and cons for every finalist,
  sorted the complete ranking with an adjacent reason for every step,
  and wrote the recommendation;
  this run ran no candidate code and made no product,
  dependency,
  configuration or decision change;
  the adoption-record run `adopt-windows-for-async-prompts-job-object-1`
  read the owner's 2026-12-21 answer,
  wrote the adoption record,
  and updated this status without changing the criteria,
  weights,
  ratings,
  arithmetic or ranking.
- What is open:
  the Windows worker implementation and the PowerShell pipe implementation and worker pipe watcher in section `Unresolved preferences`;
  real interactive PSReadLine prompt validation,
  nested outer job hosts,
  console close events and the start-to-assignment window in section `Evidence limits and what was not done`;
  a second review;
  transitive license closures not audited by the validation records.

## Report metadata

- Subject:
  who makes the Windows job object for async-prompt.
- Scope:
  the Windows job object that ends the async-prompt worker and every process
  it starts when the prompt ends and when the PowerShell host exits or is killed,
  for the accepted design in
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`.
  This report covers the PowerShell hook making the job object,
  the program making it through `windows-sys`,
  `windows`,
  `win32job` and `process-wrap`,
  every new candidate found by the frozen broad discovery,
  and the other candidates named by sources read.
  It reaches saturated discovery,
  category fit screening of the new candidates from their own manifests,
  the targeted source evidence in the report's targeted-evidence folder,
  the Windows guest validation evidence in the report's finalist-validation folder,
  applies the owner's 2026-12-21 worker-self-assignment constraint,
  records every finalist's validation outcome,
  scores every validated finalist against the frozen criteria and weights,
  runs the sensitivity matrix,
  and gives a complete ranking and recommendation;
  the compatibility fingerprint and its printed input remain the ones frozen when the report was created,
  so the report keeps its identity as it advances in lifecycle.
- Started:
  2026-12-20T19:16:46-05:00.
- Last updated:
  2026-12-21T12:03:00-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Compatibility fingerprint:
  `309ac701816422cdeadaebf1a9cfaabfceff42f2833c752706e4c946dc0f49b1`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input printed in section `Fingerprint input`.
  All strings are ASCII;
  set-valued arrays are sorted by raw UTF-16 code-unit order;
  object keys are sorted recursively;
  no value repeats.
  The computation ran from the same printed input and produced that value.
- Active audit owner:
  the Pi scoring run `score-the-windows-job-object-finalists-1`
  in the worktree `/home/user/Monochromatic` on branch `main`;
  earlier runs were `apply-the-worker-holds-its-job-to-the-job-object-vet-1`,
  `pi-rescreen-new-job-object-candidates-by-category-1`,
  `pi-discover-ways-to-make-the-windows-job-object-1`,
  and `pi-vet-who-makes-the-windows-job-object-for-async-prompt-1`;
  updated 2026-12-21 by the adoption-record run
  `adopt-windows-for-async-prompts-job-object-1` in the same checkout.
  No second agent reviewed this report;
  other sessions wrote the finalist-validation and targeted-evidence records.
- Prior compatible report:
  none.
  No other file under `doc/audit/` carries the subject slug
  `tech-who-makes-the-windows-job-object-for-async` before this report.
  Repository precedent is recorded in section `Query schedule and discovery records`.
- Report lock:
  `~/temp/agent/technology-vet-locks/c5c6bd099af22265b77f9c3a233927b609f02b76de92873a14d8c9718272b012.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  with one `owner.json` record created for this write and removed after the lock is released.
  The report path is created with create-new semantics.
- Other candidate files linked from the ledger:
  none.
  This report owns every candidate.

## Fingerprint input

```jsonc
// doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
{
  "baseCategories": ["inspectable open-source local technology"],
  "decisionScope": "Choose who makes and holds the Windows job object that ends the async-prompt worker and every descendant when the prompt ends and when the PowerShell host exits or is killed, for the design in doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md; this report stops at targeted source evidence before finalist validation, recommends nothing, and scores nothing.",
  "deployment": {
    "architecture": "x86_64",
    "license": "LGPL-3.0-or-later",
    "os": "Windows x86-64",
    "repository": "Monochromatic checkout",
    "shell": "PowerShell 7.7.1 with PSReadLine 2.4.5 on Windows",
    "usage": "shell prompt worker on the owner's workstation"
  },
  "hardConstraints": [
    "H1 the worker and every descendant, git and its children included, end when the prompt ends and when the PowerShell host exits or is killed",
    "H2 the worker and every process it starts are one job object that ends its processes when closed, on Windows x86-64",
    "H3 the job does not need a process number stored by the shell, does not change $!, the background-job count or job control, and does not keep a process between prompts",
    "H4 the source is inspectable, the license is compatible with LGPL-3.0-or-later, and any prebuilt artifact maps to source",
    "H5 follows the accepted design's prompt cycle: one worker per prompt started by the PowerShell hook with asynchronous result output, and any extra process or shell change the design does not have is stated for the owner before adoption"
  ],
  "incumbent": null,
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "multi-platform or browser-baseline claim",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ],
  "schemaVersion": 1,
  "subject": "who makes the Windows job object for async-prompt",
  "trustBoundary": "PowerShell prompt hook and its Rust worker on Windows; the job object owns the worker, the git status child and tool-version children, and tool commands run from configuration; no credentials or network required"
}
```

## Context and hard constraints

The binding requirements are in
[`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
accepted by the owner on 2026-12-20 as the plan to build from.
The relevant owner requirement is "each segment needs to be async vs each other and displayed async vs each other too."
The design's section `When a prompt starts and ends` says:

- "The worker and every process it starts are one group:
  a process group on Linux,
  and a job object that ends its processes when closed on Windows,
  which ended a worker's children and grandchildren in its prototype."
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:148-153`).
- "The shell does not name the worker by a process number it stored.
  The worker holds a pipe whose other end the shell holds open for that prompt;
  the shell ends the worker by closing its end,
  and the worker ends its group and itself when it sees the pipe closed.
  A shell that exits closes the pipe too,
  so no worker outlives its shell."
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:154-160`).
- "The worker ends by itself when every segment has its result."
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:169`).
- The hook that runs before each new prompt first ends the worker of the prompt before,
  then runs `async-prompt start`
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:130-135`).
- A command starting also ends the worker:
  in PowerShell a key handler for Enter that then does what Enter did before
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:136-143`).

The design's section `Each shell`,
subsection `PowerShell on Windows`,
says the shell starts the worker as a .NET `Process` object,
reads its standard output with `BeginOutputReadLine()`,
and registers its `OutputDataReceived` event with `Register-ObjectEvent`.
It says the worker and its children are in a job object that ends its processes when closed,
and a key handler for Enter asks PSReadLine whether the input is complete,
closes the job object when it is,
notes the command start time,
and accepts the line.
The prototype started one worker for the whole session,
not one for each prompt,
and `Ctrl+C` at the prompt ran no Enter handler
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:596-626`).

The design's section `How it is built` leaves open
"whether the job object is made by the PowerShell hook,
as the prototype made it,
or by the program through a Windows library"
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:844-850`),
and section `Not decided` lists "who makes the job object on Windows"
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:866-867`).
The handover names the same open choice and says finalist validation in a Windows guest follows,
one task per finalist,
then the owner's choice
(`doc/handover/bash-prompt-to-replace-starship.md:165-171`).

The PowerShell on Windows prototype is recorded in
[`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md).
It ran `pwsh` 7.7.1 with PSReadLine 2.4.5 and .NET 11.0.1 in Windows Server 2025 Standard Evaluation,
Windows NT 10.0.26100.0,
on two local `libvirt` guests.
It created the job object with `Add-Type` C# P/Invoke declarations,
assigned the worker immediately after `Process.Start`,
and closed the job in an Enter key handler.
A listing before stopping showed 7 worker processes,
including children and grandchildren,
and a listing after showed 0
(`.../repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:3383-3392`).
Its own limits say the job was assigned immediately after `Start`,
so a child created before that assignment would escape the job,
and `Ctrl+C` at the prompt did not invoke the Enter handler
(`.../repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:158-166`).

Repository facts measured on 2026-12-20:

- The repository and `package/async-prompt/cli` are licensed `LGPL-3.0-or-later`
  (`package/async-prompt/cli/Cargo.toml:18`,
  `LICENSE:1-5`).
- The Rust dependency catalog holds `windows = ">=0.101.0"`
  (`rust-catalog.toml:159`) and the repository decision requires every registry dependency to come from the catalog
  (`doc/decision/rust-dependency-catalog.md:53-60`).
- `package/async-prompt/cli/Cargo.lock` already contains `windows-sys` `0.101.0` and `windows-sys` `0.61.2`
  (`package/async-prompt/cli/Cargo.lock:354-381`).
  `windows-sys` `0.101.0` is pulled by `anstyle-query` and `anstyle-wincon`;
  `windows-sys` `0.61.2` is pulled by `rustix`,
  `tempfile` and `errno`.
  `windows` `0.101.0` is not yet in that lockfile.
- Repository precedent for a job object in planning research says "job objects manage processes as a unit",
  "children join the job by default unless breakaway limits are set",
  and `TerminateJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` end whole trees
  (`doc/planning/monorepo-manager-route-research/from-scratch-inputs.md:1612-1616`).
- Repository precedent for `process-wrap` is the watchexec vet
  (`doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.targeted-evidence/watchexec.md:701-702`):
  watchexec's default wrap mode means a new process group on Unix,
  a session on macOS,
  and a job object on Windows.
- Repository precedent for `process-wrap`,
  `processkit`,
  `command-group` and `kill_tree` also appears in
  [`doc/planning/monorepo-manager-route-research/stack-rust-crates.md`](../planning/monorepo-manager-route-research/stack-rust-crates.md)
  and
  [`doc/research/wrapper-git-free-jobs-and-published-crates.md`](../research/wrapper-git-free-jobs-and-published-crates.md).
  Those records are about other jobs and are counterevidence on dependency surface and maintenance,
  not job-object evaluations.

Primary Windows API behaviour checked on 2026-12-20 in Microsoft Learn:

- `Job Objects`,
  section `Creating Jobs` and `Managing Processes in Jobs`:
  after a process is associated with a job,
  by default any child process it creates using `CreateProcess` is also associated with the job;
  the default can be changed with `JOB_OBJECT_LIMIT_BREAKAWAY_OK` or `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`
  (<https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects>).
- `Job Objects`,
  section `Managing Job Objects`:
  with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set,
  closing the last job object handle terminates all associated processes and destroys the job;
  for a nested job the close terminates processes in the job and its child jobs.
  `CreateJobObjectW` with `lpJobAttributes` NULL gives a non-inheritable handle.
  `CloseHandle` closes a job handle
  (<https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-createjobobjectw>,
  <https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle>).
- `JOBOBJECT_BASIC_LIMIT_INFORMATION`,
  `LimitFlags`:
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is `0x00002000`
  (<https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information>).
- `AssignProcessToJobObject`,
  `Parameters` and `Remarks`:
  the target process handle needs `PROCESS_SET_QUOTA` and `PROCESS_TERMINATE`;
  if the process is already associated with a job,
  the job specified by `hJob` must be empty or in the nested job hierarchy;
  child processes inherit the immediate job and the parent job chain;
  nesting exists since Windows 8 and Windows Server 2012
  (<https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-assignprocesstojobobject>,
  <https://learn.microsoft.com/en-us/windows/win32/procthread/nested-jobs>).
- `TerminateJobObject` terminates all processes currently associated with the job
  and all of its child jobs;
  processes cannot postpone or handle it
  (<https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-terminatejobobject>).

Hard constraints:

- H1:
  the worker and every descendant,
  `git` and its children included,
  end when the prompt ends and when the PowerShell host exits or is killed.
- H2:
  the worker and every process it starts are one job object that ends its processes when closed,
  on Windows x86-64.
- H3:
  the job does not need a process number stored by the shell,
  does not change `$!`,
  the background-job count or job control,
  and does not keep a process between prompts.
- H4:
  the source is inspectable,
  the license is compatible with `LGPL-3.0-or-later`,
  and any prebuilt artifact maps to source.
- H5:
  follows the accepted design's prompt cycle:
  one worker per prompt started by the PowerShell hook with asynchronous result output,
  and any extra process or shell change the design does not have is stated for the owner
  before adoption.
  A candidate that needs an extra supervisor process records that as a design change for the owner,
  not as a liberty to add one.

Base component and overlays:

- Base category:
  inspectable open-source local technology.
  The PowerShell hook candidate is the project's own hook code,
  still inspectable local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native or generated-code boundary for Win32 FFI and generated bindings;
  multi-platform claim because `async-prompt` targets Linux and Windows.

## Frozen criteria and weights

The criteria were frozen before any candidate-specific rating.
They apply to every candidate in the ledger.
Hard gates are outside arithmetic and cannot be offset by points.
They are unchanged from their freeze:
the ratings,
scores and sensitivity in section `Weighted scoring` apply these exact criteria and weights.

- C1 Job membership and end at prompt end,
  weight 5:
  whether the worker and every descendant,
  including `git` and its children,
  are in the job before any descendant can spawn,
  and how the job ends the tree at prompt end.
  Priority comes from the owner's accepted design and requirement.
- C2 PowerShell host exit or kill,
  weight 5:
  what happens to the worker and descendants when the PowerShell host exits or is killed,
  including on abrupt process termination and nested job hosts.
  Priority comes from the owner's requirement.
- C3 Changes required in the shell hook and the program,
  weight 4:
  what the PowerShell hook must create,
  hold,
  close and watch,
  what `async-prompt` must implement,
  and whether the design's pipe and result routes remain.
- C4 Fit to the accepted design,
  weight 4:
  one worker per prompt,
  no extra process,
  no process number stored,
  no change to shell jobs,
  and failure leaves a plain prompt.
- C5 Dependency surface,
  provenance and source size,
  weight 4:
  direct and transitive dependencies,
  Windows-only gating,
  generated or native code,
  release provenance and the auditable source surface.
- C6 License and repository dependency policy,
  weight 3:
  license compatibility with `LGPL-3.0-or-later`,
  catalog fit and the crate's ability to enter the repository's Rust catalog.
- C7 Upstream tests,
  CI and maintenance,
  weight 3:
  upstream tests of job creation,
  assignment and kill,
  Windows CI coverage,
  issue and pull-request responsiveness,
  release recency and abandonment or succession.

Weights are 1 through 5 from the owner's requirement and the active overlays.
No criterion is removed from any denominator.

## Unresolved preferences

- The owner's 2026-12-21 choice that the worker creates the job and assigns
  itself before starting children resolved the supervisor question,
  ruled out the PowerShell hook route and the .NET libraries,
  and makes worker self-assignment before children the acceptance test.
  Candidates that exit under it are recorded under `Owner constraint: the worker holds its own job`.
- How the PowerShell hook creates and holds the pipe on Windows
  for the program-made candidates,
  since the prototype used no pipe and closed its job at Enter instead.
- Whether the worker's pipe watcher is the only prompt-end path on Windows
  for the program-made candidates,
  or whether the shell also closes something job-related.
- None for scoring,
  sensitivity,
  ranking or the recommendation:
  every finalist was validated and scored against the frozen criteria,
  and every defined one-at-a-time test preserves the order.
  The PowerShell pipe questions remain open implementation choices for adoption.

## Query schedule and discovery records

The owner chose on 2026-12-21 that a Pi run does the broad search
([`doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `Who runs the broad search for the Windows job object`).
The frozen schedule in the next subsection was written into this report before its first query.
The 2026-12-20 targeted-evidence discovery and its exploratory crates.io query follow as precedent;
they are not counted as a saturated class.

### Frozen query schedule as of 2026-12-20T19:47:13-05:00

Context fixed before the schedule:
the subject,
scope,
hard constraints H1 to H5,
base category,
overlays in section `Context and hard constraints`
and preferences in section `Unresolved preferences`;
no incumbent;
Windows x86-64 only;
`LGPL-3.0-or-later` license compatibility;
a Rust `async-prompt` worker started by the PowerShell 7 hook;
one worker per prompt;
no process kept between prompts;
inspectable source and prebuilt artifacts mapped to source.
No candidate is scored or recommended by discovery.

Literal query set for round 1,
frozen:

- `job object`
- `JobObject`
- `kill on job close`
- `AssignProcessToJobObject`
- `process tree kill windows`
- `process group windows`

Source class:
crates.io API.
For each round 1 term,
`q` is the literal term,
URL-encoded;
the request is `GET https://crates.io/api/v1/crates` with `sort=relevance`,
`per_page=100`,
`page=<n>` and header `User-Agent: monochromatic-vet (discovery)`;
no category,
keyword,
`include_yanked` or other filter is set.
The API default excludes yanked crates and yanked versions,
which can hide yanked-only hits.
Category-scoped queries frozen with round 1:
`q=job object` with `category=os::windows-apis`,
and `keyword=job-object`;
both use `sort=relevance`,
`per_page=100`,
`page=<n>` and no other filter.
Continue pages until two consecutive complete pages add no new screening survivor,
or the response has no `meta.next_page`.
Record the result count as `meta.total` and each page's item count.

Source class:
GitHub through `gh`.
Repository search:
for each round 1 term,
`gh api --method GET search/repositories` with `q=<literal term>`,
`per_page=100`,
`page=<n>`;
no qualifier,
include or exclude filter;
GitHub best-match sort and descending order as the API defaults.
Topic search:
`gh api --method GET search/repositories` with
`q=topic:job-object`,
`topic:jobobject`,
`topic:windows-job-object`,
`topic:process-tree`,
`topic:process-group` and `topic:windows-process`,
each with `per_page=100`,
`page=<n>` and API default sort and order.
Code search:
for each round 1 term,
`gh api --method GET search/code` with
`q=<literal term>`,
`per_page=100`,
`page=<n>`;
no qualifier or filter;
API default sort and order.
Follow each query's pages until two consecutive complete pages add no new screening survivor,
or `page * 100 >= total_count`,
or the provider cap of 1000 search results is reached.
A cap reached first marks that query blocked unless an alternative uncapped enumeration
completes the class.
Releases:
for each new repository candidate read
`gh api repos/<owner>/<repo>/releases` with `per_page=100`,
`page=<n>`.
Organization-owned projects are covered by the same repository search,
which is not owner-limited.

Source class:
web search.
For each round 1 term,
one Pi `web_search` call with `query=<literal term>`,
no date filters and no domain include list;
provider default order is DeepSeek first,
Exa fast fallback,
Linkup standard fallback;
one response page per query because the tool exposes no page cursor;
if a response reports a next cursor it is followed.
Record `resolvedSearchType`,
result count and provider metadata.
Provider exhaustion is the response end when no cursor is returned.

Source class:
this repository's records.
For each round 1 term,
`rg -n -i --fixed-strings '<term>' doc package` with
`--glob '!**/node_modules/**'` and `--glob '!**/Cargo.lock'`;
default file order,
no pagination,
count of matching lines recorded.
For every new candidate name found,
`rg -n -i --fixed-strings '<name>' doc package` with the same globs;
every verdict found becomes counterevidence on that candidate.
Prior vet reports were checked with `ls doc/audit` at the start.

Screening and expansion rules:

- Every new candidate is screened by metadata and source against the skill's screening hard gates
  and this report's H1 to H5 before further work.
- Every serious candidate is cloned under the run scratch folder with
  `gh repo clone <owner>/<repo> <scratch>/<name> -- --depth 1`.
- After round 1,
  collect every new term or name the results introduce,
  remove duplicates against round 1 (case-insensitive) and within the round,
  append one expansion round across each applicable source class with the same per-class rules,
  then freeze it before running it.
  No later term is appended.
- A screening survivor has no known hard-gate failure,
  each screening gate pass or pending targeted evidence,
  plausible category fit,
  and apparently inspectable source and execution where required.
- A source class is saturated only when its frozen schedule and page rule finish.
  Discovery is saturated only when every required source class is saturated.
- The terminal result is saturated with at least two survivors,
  saturated with one survivor,
  saturated with zero survivors,
  or blocked by an unenumerable required source.

### Earlier discovery records from 2026-12-20

Literal commands and reads run for discovery and precedent on 2026-12-20,
with working directory `~/Monochromatic` unless noted:

- `rg -n -i 'job object|createjobobject|jobobject|win32job' doc/planning doc/decision doc/handover --glob '!doc/audit/**'`
  found the async-prompt design's job-object lines,
  the handover's open choice,
  and the PowerShell prototype record.
  It found no prior job-object vet report.
- `rg -n -i 'process.?wrap|job object|JobObject|Win32|kill_on' doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.targeted-evidence/`
  found the watchexec line naming the Windows Job Object at default wrap mode.
- `rg -n -i 'command-group|jobobject|windows-job|win32job|processkit|shep-tree|windows-spawn|kill_tree|taskkill|job object' doc package .agents --glob '!**/node_modules/**' --glob '!**/Cargo.lock'`
  found repository research naming `processkit`,
  `command-group`,
  `kill_tree`,
  `process-wrap` and `pueue`,
  plus the async-prompt design and prototype record.
- `ls doc/audit | grep -F 'who-makes-the-windows-job-object'` returned nothing,
  so no report with this subject slug existed.
- `gh repo clone microsoft/windows-rs <clone> -- --depth 1`
  then fetched tag `101`;
  used for `windows-sys` and `windows` source at `0.101.0`.
- `gh repo clone ohadravid/win32job-rs <clone> -- --depth 1`
  then fetched tag `v2.1.0`;
  used for `win32job` source at `2.1.0`.
- `gh repo clone watchexec/process-wrap <clone> -- --depth 1`
  then fetched tag `v11.1.0`;
  used for `process-wrap` source at `11.1.0`.
- `gh repo clone watchexec/watchexec <clone> -- --depth 1` used to read how watchexec calls `process-wrap` at commit
  `779c9f694c52ebeb2dd3b491283e5b916ce6a8fe`.
- `gh repo clone watchexec/command-group <clone> -- --depth 1`
  then fetched tag `v5.0.1`;
  used for `command-group` source at `5.0.1` and default-branch succession notice.
- `gh repo clone ZelAnton/ProcessKit-rs <clone> -- --depth 1`
  then fetched tag `v3.3.4`;
  used for `processkit` source at `3.3.4`.
- `gh repo clone oneofthezombies/kill-tree <clone> -- --depth 1`
  then fetched tag `v0.2.4` from the redirected `harryplusplus/kill-tree`;
  used for `kill_tree` source at `0.2.4`.
- `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/<crate>`
  and the version endpoint for each candidate returned the licence,
  checksum,
  release date and repository recorded in section `Pinned releases and source records`.
- `gh api repos/<repo>` for each external repository returned licence detector,
  archive state,
  default branch,
  push date and open-issue count recorded in the candidate subsections.
- `gh issue list`,
  `gh pr list` and `gh api` for issues and pull requests
  returned the maintenance samples recorded in each candidate subsection.
- `curl -sS -A 'monochromatic-vet' 'https://crates.io/api/v1/crates?q=windows%20job%20object&per_page=30'`
  returned 30 results on page 1,
  sorted by relevance,
  with no filters.
  Newly discovered candidates entered into the ledger:
  `processkit` (already named in repository research and not entered again).
  The result names were recorded in the run's scratch records.
  The other names,
  including `bonsai-windows-process`,
  `windows-spawn`,
  `shep-tree` and `wht_corulix_process_win32`,
  are registry-only hits outside the brief's memory and repository-precedent candidate set.
  Metadata for `wht_corulix_process_win32` says `AGPL-3.0-only`,
  which is incompatible with the repository licence if it were a candidate.
  No screening survivor was added from this query.

The 2026-12-20 discovery result covered only the brief's fixed candidate source classes,
memory,
repository precedent,
and names in the sources read;
no broad registry or web discovery saturation was claimed there.
The owner's 2026-12-21 decision supersedes that limit with
`Frozen query schedule as of 2026-12-20T19:47:13-05:00`.

### Expansion query schedule frozen as of 2026-12-20T20:14:27-05:00

Every new taxonomy term named by the round 1 results,
de-duplicated case-insensitively against the six round 1 terms and against each other,
with the result it came from:

- `CreateJobObject` from the repository PowerShell prototype record
  and the Microsoft Learn job-object results.
- `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` from the repository prototype record,
  the Microsoft Learn results and the job-object crate metadata.
- `PROC_THREAD_ATTRIBUTE_JOB_LIST` from the Microsoft Q&A web result
  `Windows 11 Job Object exclusive lifetime control`.
- `STARTUPINFOEX` from the same Microsoft Q&A web result.
- `kill on close` from the web result title
  `v2.3.0 (Windows): kill-on-close Job Object kills detached processes`.
- `process supervision` from the web result product name `proc`
  and the crate descriptions of `proclease` and `tokio-process-tools`.
- `process containment` from the crate descriptions of `cellos-host-windows`,
  `confinery-sandbox` and `memcordon`.
- `job object wrapper` from `alonf/JobObjectWrapper` and `child-tree-windows`.
- `child process guard` from `iyulab/ChildProcessGuard`.

Each expansion term runs across every source class under the literal,
filter,
sort,
pagination and page rule of
`Frozen query schedule as of 2026-12-20T19:47:13-05:00`.
The GitHub topic literals derived from the expansion terms are
`topic:createjobobject`,
`topic:job-object-limit-kill-on-job-close`,
`topic:proc-thread-attribute-job-list`,
`topic:startupinfoex`,
`topic:kill-on-close`,
`topic:process-supervision`,
`topic:process-containment`,
`topic:job-object-wrapper` and
`topic:child-process-guard`.
No later expansion round is appended;
any later term is recorded without new queries.

### Discovery run records as of 2026-12-20T20:42:40-05:00

Every literal query below ran under the frozen schedules in sections
`Frozen query schedule as of 2026-12-20T19:47:13-05:00` and
`Expansion query schedule frozen as of 2026-12-20T20:14:27-05:00`.
No result was truncated or negatively filtered except the recorded `--glob` excludes;
the crates.io API default omits yanked crates,
and GitHub search default sort and order applied where not stated.
`new candidates` lists candidates entered into the ledger,
and `new screening survivors` lists those with no screening hard-gate failure.
Every survivor named here is a serious alternative pending targeted source evidence unless the report records it as a finalist earlier.

#### crates.io API round 1 records

- Literal `job object`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 5,
  100 items each;
  `meta.total` 4711;
  new candidates:
  `rightkit-child-process`,
  `win-custody`,
  `job-limits`,
  `shep-tree`,
  `memcordon-platform`,
  `memcordon-windows-launch-core`,
  `bonsai-windows-process`,
  `windows-spawn`,
  `aphrody-proc`,
  `subc-jobobject`,
  `cellos-host-windows`,
  `cosca`,
  `procstream`,
  `qubit-command`;
  new screening survivors:
  `win-custody`,
  `job-limits`,
  `shep-tree`,
  `memcordon-platform`,
  `bonsai-windows-process`,
  `windows-spawn`;
  stop:
  pages 3 and 4 added no new screening survivor.
- Literal `JobObject`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  page 1,
  14 items;
  `meta.total` 14;
  new candidates:
  `process-wrap` (already in ledger),
  `subc-jobobject`,
  `tokio-process-tools`,
  `rightkit-child-process`,
  `adk-sandbox`,
  `cellos-host-windows`;
  new screening survivors:
  `tokio-process-tools`;
  stop:
  provider end.
- Literal `kill on job close`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 8,
  100 items each;
  `meta.total` 1071;
  new candidates:
  `win-custody` (already entered),
  `process-tree-guard`,
  `winbelt`,
  `child-tree-windows`,
  `child-tree`,
  `job-limits` (already entered),
  `sandboxrs-windows`,
  `wincage` (from repository search later),
  `androidforge-process`,
  `crabpot`,
  `confinery-core`,
  `confinery-sandbox`,
  `sunaba`,
  `lipan-pty`,
  `procage`;
  new screening survivors:
  `process-tree-guard`,
  `winbelt`,
  `child-tree`,
  `crabpot`,
  `confinery-sandbox`,
  `sunaba`;
  stop:
  pages 7 and 8 added no new screening survivor.
- Literal `AssignProcessToJobObject`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  page 1,
  2 items;
  `meta.total` 2;
  new candidates:
  `job-limits` (already entered),
  `mcp-reaper-core`;
  new screening survivors:
  `mcp-reaper-core`;
  stop:
  provider end.
- Literal `process tree kill windows`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 9,
  100 items each;
  `meta.total` 1079;
  new candidates:
  `child-tree`,
  `windows-kill`,
  `process-tree-guard`,
  `cross-spawn`,
  `process-terminator`,
  `active-rpc-process-tree`,
  `standby`,
  `skippy-subprocess`,
  `tola-subprocess`,
  `offspring`,
  `procstream`,
  `process-guard-rs`,
  `verirun-platform`,
  `crosswin`,
  `a3s-sandbox`,
  `cocoon-sandbox`,
  `cageforge`,
  `process-tree-guard`;
  new screening survivors:
  `child-tree`,
  `process-tree-guard`,
  `active-rpc-process-tree`,
  `procstream`,
  `verirun-platform`,
  `a3s-sandbox`,
  `cocoon-sandbox`,
  `cageforge`;
  stop:
  pages 8 and 9 added no new screening survivor.
- Literal `process group windows`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 7,
  100 items each;
  `meta.total` 5676 at the final page;
  new candidates:
  `shep-tree`,
  `processkit` (already in ledger),
  `process-wrap` (already in ledger),
  `crumbkit-process`,
  `aster_forge_process`,
  `cargo-gamma-process`,
  `tokio-process-tools`,
  `cosca`,
  `procstream`,
  `rightkit-sandbox`,
  `qubit-command`,
  `crabpot`,
  `lipan-pty`;
  new screening survivors:
  `aster-forge-process`,
  `cargo-gamma-process`,
  `tokio-process-tools`,
  `cosca`,
  `procstream`;
  stop:
  pages 6 and 7 added no new screening survivor.
- Category-scoped query literal `job object` with `category=os::windows-apis`;
  filters none except the category;
  sort `relevance`;
  page 1,
  33 items;
  `meta.total` 33;
  new candidates:
  `cellos-host-windows`,
  `child-tree-windows`,
  `win-custody`,
  `child-tree`,
  `winbelt`,
  `bonsai-windows-process`,
  `windows-spawn`,
  `sandboxrs-windows`,
  `simee-winpipe`,
  `crumbkit-process`,
  `confinery-core`,
  `confinery-sandbox`;
  new screening survivors:
  `win-custody`,
  `winbelt`,
  `sandboxrs-windows`;
  stop:
  provider end.
- Keyword query `keyword=job-object`;
  filters none except the keyword;
  sort `relevance`;
  page 1,
  16 items;
  `meta.total` 16;
  new candidates:
  `bonsai-windows-process`,
  `cellos-host-windows`,
  `child-tree`,
  `child-tree-windows`,
  `job-limits`,
  `libsmol-reaper`,
  `memcordon-platform`,
  `ovid-native-process`,
  `process-tree-guard`,
  `shep-tree`,
  `tauri-kit-sidecar`,
  `verirun-platform`,
  `win-custody`,
  `win32job`,
  `windows-spawn`;
  new screening survivors:
  `job-limits`,
  `shep-tree`,
  `ovid-native-process`,
  `process-tree-guard`,
  `tauri-kit-sidecar`,
  `verirun-platform`,
  `win-custody`,
  `bonsai-windows-process`,
  `child-tree`,
  `memcordon-platform`,
  `sandboxrs-windows`;
  stop:
  provider end.

#### GitHub repository and topic search round 1 records

- Repository literal `job object`;
  provider GitHub `GET /search/repositories`;
  filters none;
  sort best-match descending;
  pages 1 through 3,
  100 items each;
  `total_count` 1110;
  new candidates:
  `jmderuty/JobObject.Net`,
  `alonf/JobObjectWrapper`,
  `williamb1024/fs-processes`,
  `tg123/jobobject`,
  `danielmarbach/JobObject`,
  `rymorrisj/wincage`,
  `HMBSbige/WindowsJobAPI`,
  `kolesnikovae/go-winjob`,
  `iyulab/ChildProcessGuard`,
  `clopnaz/jobber`,
  `ForNeVeR/jobo`,
  `goldshtn/jobrun`,
  `winlabs/gowin32`,
  `williamb1024/fs-processes`;
  new screening survivors:
  the job-object wrapper libraries among those rows,
  namely `JobObject.Net`,
  `JobObjectWrapper`,
  `fs-processes`,
  `tg123/jobobject`,
  `danielmarbach/JobObject`,
  `wincage`,
  `WindowsJobAPI`,
  `go-winjob`,
  `ChildProcessGuard`,
  `gowin32`;
  `jobber` and `jobo` fail H4 on missing licence;
  stop:
  pages 2 and 3 added no new screening survivor.
- Repository literal `JobObject`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  page 1,
  20 items;
  `total_count` 20;
  new candidates:
  `jmderuty/JobObject.Net`,
  `alonf/JobObjectWrapper`,
  `williamb1024/fs-processes`,
  `ShirasawaSama/Cake-Sandbox`,
  `tg123/jobobject`,
  `danielmarbach/JobObject`,
  `rymorrisj/wincage`,
  `udaken/JobObjectSharp`;
  new screening survivors:
  `Cake-Sandbox`,
  `JobObjectSharp` and the other C#/Go wrappers already named;
  stop:
  provider end.
- Repository literal `kill on job close`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  page 1,
  11 items;
  `total_count` 11;
  new candidates:
  `mokusatsu/win_safesubprocess`,
  `suimajian/winforms-dpi`;
  new screening survivors:
  `win-safesubprocess`;
  `winforms-dpi` is an article/demo,
  not a component,
  and exits on category mismatch;
  stop:
  provider end.
- Repository literal `process tree kill windows`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  page 1,
  21 items;
  `total_count` 21;
  new candidates:
  `Kikobeats/kill-process-group`,
  `KamelotWalker/quiet-kill-tree`,
  `happyx94/reap-tree`,
  `petrroll/jobexec`,
  `EnviralDesign/simple-rust-process-manager`,
  `SHOTBOTik/win-proc-guard`,
  `Chokqu/trexec`,
  `behaviorengineering/processconcierge`;
  new screening survivors:
  `processconcierge`;
  `kill-process-group`,
  `quiet-kill-tree` and `reap-tree` are Node.js process-tree killers without a Windows job object and exit on H2;
  `jobexec` and `simple-rust-process-manager` are standalone applications and exit on category mismatch;
  stop:
  provider end.
- Repository literal `process group windows`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  pages 1 and 2,
  100 and 62 items;
  `total_count` 162;
  new candidates:
  `Kikobeats/kill-process-group`,
  `shayne/go-winpeg`,
  `behaviorengineering/processconcierge`,
  `petrroll/jobexec`,
  `add20/mtimeout-scala`,
  `drhalto/devduck`;
  new screening survivors:
  `processconcierge`;
  `go-winpeg` and `mtimeout-scala` fail H4 on missing licence;
  stop:
  provider end.
- Topic literal `topic:job-object`;
  provider GitHub repository search;
  include filter `topic:job-object`;
  no exclude filter;
  sort best-match descending;
  page 1,
  18 items;
  `total_count` 18;
  new candidates:
  `TarunKurella/sandboxrs-windows`,
  `fujimogn/child-tree`,
  `Weidows/limit`,
  `PHPCraftdream/win-nice`,
  `y637F9QQ2x/partition-inject`,
  `y637F9QQ2x/silo-stash`,
  `DavoudTeimouri/service-limiter`,
  `naer-lily/win-daemon-runner`;
  new screening survivors:
  `sandboxrs-windows`,
  `child-tree`;
  `limit` and `win-daemon-runner` fail H4 on missing licence;
  `win-nice` sets job limits but no kill-on-close and exits on H2;
  stop:
  provider end.
- Topic literal `topic:jobobject`;
  provider GitHub repository search;
  include filter `topic:jobobject`;
  page 1,
  6 items;
  `total_count` 6;
  new candidates:
  `williamb1024/fs-processes`,
  `tg123/jobobject`,
  `rymorrisj/wincage`,
  `levitation-opensource/python_memory_limit`,
  `rymorrisj/wincage`;
  new screening survivors:
  already named wrappers;
  `python_memory_limit` reports `CC-BY-SA-4.0` and exits on H4;
  stop:
  provider end.
- Topic literal `topic:process-group`;
  provider GitHub repository search;
  include filter `topic:process-group`;
  page 1,
  14 items;
  `total_count` 14;
  new candidates:
  `Chokqu/trexec`,
  `Kikobeats/kill-process-group`;
  new screening survivors:
  none;
  stop:
  provider end.
- Topic literal `topic:process-tree`;
  provider GitHub repository search;
  include filter `topic:process-tree`;
  page 1,
  64 items;
  `total_count` 64;
  new candidates:
  `fujimogn/child-tree`,
  `Chokqu/trexec`,
  `happyx94/reap-tree`,
  `KamelotWalker/quiet-kill-tree`,
  `Weidows/limit`,
  `seoulpro/process-leash`;
  new screening survivors:
  `child-tree` (already named);
  stop:
  provider end.
- Topic literal `topic:windows-job-object`;
  provider GitHub repository search;
  include filter `topic:windows-job-object`;
  page 1,
  0 items;
  `total_count` 0;
  new candidates:
  none;
  new screening survivors:
  none;
  stop:
  provider end.
- Topic literal `topic:windows-process`;
  provider GitHub repository search;
  include filter `topic:windows-process`;
  page 1,
  8 items;
  `total_count` 8;
  new candidates:
  none that makes a job object;
  new screening survivors:
  none;
  stop:
  provider end.

#### GitHub code search round 1 records

- Literal `job object`;
  provider GitHub legacy `GET /search/code`;
  filters none;
  sort best-match descending;
  pages 1 through 3,
  100 items each;
  `total_count` 55050240;
  new candidates:
  `jmderuty/JobObject.Net`,
  `alonf/JobObjectWrapper`,
  `williamb1024/fs-processes`,
  `kolesnikovae/go-winjob`,
  `tg123/jobobject`,
  `rymorrisj/wincage`,
  `winlabs/gowin32`,
  `williamb1024/fs-processes`;
  new screening survivors:
  the same wrapper libraries already entered from repository search;
  app/internal hits such as `Ssssshaiiko/WHALEL2D` exit on category mismatch;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `JobObject`;
  provider GitHub legacy code search;
  filters none;
  pages 1 through 3,
  100 items each;
  `total_count` 186624;
  new candidates:
  `williamb1024/fs-processes`,
  `kolesnikovae/go-winjob`,
  `ohadravid/win32job-rs` (already in ledger),
  `ZelAnton/ProcessKit-rs` (already in ledger),
  `winlabs/gowin32`;
  new screening survivors:
  same wrapper libraries;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `kill on job close`;
  provider GitHub legacy code search;
  filters none;
  pages 1 through 3,
  100 items each;
  `total_count` 10158080;
  new candidates:
  none beyond the repo-search candidates;
  new screening survivors:
  none;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `AssignProcessToJobObject`;
  provider GitHub legacy code search;
  filters none;
  pages 1 through 3,
  100 items each;
  `total_count` 89216;
  new candidates:
  none beyond the repo-search candidates;
  app hits included `Ssssshaiiko/WHALEL2D`;
  new screening survivors:
  none;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `process tree kill windows`;
  provider GitHub legacy code search;
  filters none;
  pages 1 through 3,
  100 items each;
  `total_count` 2985984;
  new candidates:
  none beyond the repo-search candidates;
  new screening survivors:
  none;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `process group windows`;
  provider GitHub legacy code search;
  filters none;
  pages 1 through 3,
  100 items each;
  `total_count` 21659648;
  new candidates:
  none beyond the repo-search candidates;
  new screening survivors:
  none;
  stop:
  pages 2 and 3 added no new screening survivor.

#### Web search round 1 records

Each web query used the Pi `web_search` tool,
provider default DeepSeek first with Exa fast and Linkup standard fallbacks,
no include list,
no date filter,
provider default order,
page 1,
and no next cursor was returned,
so provider end was reached.

- Literal `job object`;
  result count 49;
  new candidates:
  `hcsshim/internal/jobobject` (Go),
  `navigera` (app),
  `firehazard` (later expansion result),
  `atrium` (later);
  new screening survivors:
  none new from this query.
- Literal `JobObject`;
  result count 48;
  new candidates:
  `hcsshim/internal/jobobject`,
  `deploymenttheory/go-bindings-win32`,
  `navigera`;
  new screening survivors:
  `go-bindings-win32` (binding library,
  later cloned),
  `hcsshim` screened out as an unimportable Go internal package;
- Literal `kill on job close`;
  result count 48;
  new candidates:
  `warrantor`,
  `aretw0/lifecycle`,
  `aretw0/procio`,
  `anomalyco/opencode` issue;
  new screening survivors:
  `warrantor` (Rust `warrantor-warrant` source);
  `aretw0/lifecycle` and `aretw0/procio` fail H4 on `AGPL-3.0`;
  `opencode` is an application issue and exits on category mismatch.
- Literal `AssignProcessToJobObject`;
  result count 49;
  new candidates:
  `bun_windows_sys`,
  `radicle-windows`,
  `brokk-bifrost-analysis`,
  `NousResearch/hermes-agent`,
  `agentmuxai/agentmux`;
  new screening survivors:
  none;
  `bun_windows_sys` is a generated binding layer in a browser runtime and exits on category mismatch;
  `radicle-windows` and `brokk-bifrost-analysis` are application components;
- Literal `process tree kill windows`;
  result count 49;
  new candidates:
  `kill_tree` (already in ledger),
  `proc-cli`,
  `kody-hq/kody`,
  `@fengmk2/ps-tree`;
  new screening survivors:
  none;
  `proc-cli` and `kody` are applications and exit on category mismatch;
- Literal `process group windows`;
  result count 50;
  new candidates:
  `processkit-py`,
  `process-wrap` (already in ledger),
  `processkit` (already in ledger),
  `agent-framework-tools`,
  `onepipeline`,
  `muster`;
  new screening survivors:
  none;
  `agent-framework-tools` and `onepipeline` are application components and exit on category mismatch;

#### Repository records round 1 records

All queries used `rg -n -i --fixed-strings --glob '!**/node_modules/**' --glob '!**/Cargo.lock' -- <term> doc package` from the checkout root,
default file order,
no pagination,
whole `doc/` and `package/` searched,
so provider end was reached.

- Literal `job object`;
  94 matching lines;
  new candidates:
  none;
  new screening survivors:
  none.
- Literal `JobObject`;
  136 matching lines;
  new candidates:
  none;
  new screening survivors:
  none.
- Literal `kill on job close`;
  1 matching line;
  new candidates:
  none;
  new screening survivors:
  none.
- Literal `AssignProcessToJobObject`;
  22 matching lines;
  new candidates:
  none;
  new screening survivors:
  none.
- Literal `process tree kill windows`;
  1 matching line;
  new candidates:
  none;
  new screening survivors:
  none.
- Literal `process group windows`;
  1 matching line;
  new candidates:
  none;
  new screening survivors:
  none.

#### Expansion crates.io API records

- Literal `CreateJobObject`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  page 1,
  0 items;
  `meta.total` 0;
  new candidates:
  none;
  new screening survivors:
  none;
  stop:
  provider end.
- Literal `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 488;
  new candidates:
  `weavatrix-lsp-client`,
  `calcifer`,
  `proc-stream` no candidate;
  new screening survivors:
  `weavatrix-lsp-client`;
  `calcifer` documents descendant containment but its source has no Windows job-object call and exits on H2;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 and 2,
  100 and 42 items;
  `meta.total` 142;
  new candidates:
  none that makes a job object;
  new screening survivors:
  none;
  stop:
  provider end.
- Literal `STARTUPINFOEX`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  page 1,
  1 item;
  `meta.total` 1;
  new candidates:
  none;
  new screening survivors:
  none;
  stop:
  provider end.
- Literal `kill on close`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 2549;
  new candidates:
  `task-supervisor`,
  `procage`;
  new screening survivors:
  none;
  `task-supervisor` supervises tokio tasks without OS job objects and `procage` supports only macOS and Linux;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `process supervision`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 1395;
  new candidates:
  `fission-command-process`,
  `jig-owned-process`,
  `agent-supervisor`,
  `termtrace-process`,
  `symworx-backend`,
  `matrix-host`,
  `malkuth`,
  `supervisor-rs`,
  `horust`,
  `runmat-process-host`,
  `cuenv-services`,
  `rivium-host`,
  `omnia-sandbox`,
  `lean-rs-worker-parent`,
  `weavatrix-lsp-client`,
  `symworx-backend`;
  new screening survivors:
  `agent-supervisor` (`rooagi-agent-supervisor`),
  `weavatrix-lsp-client`;
  `runmat-process-host` fails H4 on its Business Source License 1.1;
  `cuenv-services` fails H4 on `AGPL-3.0-or-later`;
  `fission-command-process`,
  `jig-owned-process`,
  `termtrace-process`,
  `matrix-host`,
  `malkuth`,
  `supervisor-rs`,
  `horust`,
  `rivium-host`,
  `omnia-sandbox` and `lean-rs-worker-parent` have no Windows job-object creation path and exit on H2;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `process containment`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 21731;
  new candidates:
  `cocoon-sandbox`,
  `running-process`,
  `winpty-rs`,
  `winutil`;
  new screening survivors:
  `cocoon-sandbox`;
  `running-process`,
  `winpty-rs` and `winutil` do not create job objects and exit on H2;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `job object wrapper`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 1091;
  new candidates:
  `testguard`,
  `cli-stream`,
  `pocketstation-webrtc-audio-processing-sys`;
  new screening survivors:
  none;
  `testguard` sandboxes test processes without a Windows job object;
  stop:
  pages 2 and 3 added no new screening survivor.
- Literal `child process guard`;
  provider crates.io API;
  filters none;
  sort `relevance`;
  pages 1 through 3,
  100 items each;
  `meta.total` 1261;
  new candidates:
  `prick-exec`,
  `snp-proc`,
  `rskit-process`,
  `with_drop`,
  `cw-supervise`,
  `sysprims-pty`,
  `heimdall-process-hardening`;
  new screening survivors:
  `prick-exec`;
  `snp-proc` uses a process-wrap job without `KILL_ON_JOB_CLOSE` for its hook jobs and exits on H2;
  `cw-supervise`,
  `rskit-process`,
  `with_drop` and `sysprims-pty` have no own Windows job-object creation path (the last delegates to `sysprims-timeout`);
  `sysprims-timeout` discovered as a dependency is screened separately in the ledger;
  stop:
  pages 2 and 3 added no new screening survivor.

#### Expansion GitHub repository and topic search records

- Repository literal `CreateJobObject`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  page 1,
  1 item;
  `total_count` 1;
  new candidates:
  `pierrecoll/createjobobject`;
  new screening survivors:
  none;
  no licence file or manifest licence,
  so H4 fails;
  stop:
  provider end.
- Repository literal `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  page 1,
  0 items,
  `total_count` 0;
  provider end;
  no candidates.
- Repository literal `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  page 1,
  1 item,
  `total_count` 1;
  new candidate `taspeotis/ProcThreadAttributeJobListDotNet`;
  new screening survivor `job-list-dotnet`;
  provider end.
- Repository literal `STARTUPINFOEX`;
  page 1,
  2 items,
  `total_count` 2;
  new candidates are PPID-spoofing demos,
  exit category mismatch;
  no survivors;
  provider end.
- Repository literal `kill on close`;
  page 1,
  82 items,
  `total_count` 82;
  new candidates `mokusatsu/win_safesubprocess` (already),
  `suimajian/winforms-dpi` article;
  no new survivor;
  provider end.
- Repository literal `process supervision`;
  provider GitHub repository search;
  filters none;
  sort best-match descending;
  pages 1 through 3,
  100 items each;
  `total_count` 2604;
  new candidates:
  `RooAGI/agent-supervisor`,
  `osteele/with-limits`,
  `damianh/LittleForker`,
  `chebum/Supervisor`,
  `Vladimir-Urik/OxMgr`,
  `wushilin/processmaster`,
  `darshanrajagoli/headroom`,
  `Maki-Daisuke/resurrector`,
  `standardbeagle/tman`,
  `jesspig/zeta-process`,
  `mrgnw/kagaya`,
  `stdiobus/stdiobus`;
  new screening survivors:
  `with-limits`;
  `tman` and `headroom` are standalone supervisors/applications and exit on category mismatch;
  `zeta-process`,
  `kagaya`,
  `stdiobus`,
  `LittleForker`,
  `OxMgr`,
  `processmaster`,
  `chebum/Supervisor` have no Windows job-object API and exit on H2;
  stop:
  pages 2 and 3 added no new screening survivor.
- Repository literal `process containment`;
  page 1,
  77 items,
  `total_count` 77;
  new candidates `LoPalma/lp_box.h`,
  `mbgulden/swarmsandbox`,
  `3leaps/sysprims-pty`,
  `osteele/agent-execution`,
  `cadenh-dev/agtop`,
  `voidmar/tcf`,
  `blairducrayoppat/windows-containment-evidence`;
  new screening survivors:
  `lp-box`;
  `swarmsandbox` and `sysprims-pty` exit on H2 for a placeholder or delegated job;
  `agent-execution` and `windows-containment-evidence` are applications/evidence and exit category mismatch;
  `agtop` and `tcf` fail H4 on missing licence;
  provider end.
- Repository literal `job object wrapper`;
  page 1,
  8 items,
  `total_count` 8;
  new candidates `DanielZhao1990/opencode-windows-job-shell`,
  `bukowa/w32die`,
  `ainem-m/TotalSegmentatorWrapperForWin`;
  new screening survivors `opencode-job-shell`;
  `w32die` source unavailable at clone;
  `TotalSegmentatorWrapperForWin` is an application and exits category mismatch;
  provider end.
- Repository literal `child process guard`;
  page 1,
  16 items,
  `total_count` 16;
  new candidates `fplu/proc_guard`,
  `helpfulsoftwarecrew/harper-process-guard`,
  `pie527645-cloud/child-proc-guard`;
  no survivors;
  all lack Windows job objects or are static auditors;
  provider end.
- Topic literals `topic:createjobobject`,
  `topic:job-object-limit-kill-on-job-close`,
  `topic:proc-thread-attribute-job-list`,
  `topic:startupinfoex`,
  `topic:job-object-wrapper`,
  `topic:child-process-guard` each returned 0 items with `total_count` 0;
  provider end;
  no candidates.
- Topic literal `topic:kill-on-close`;
  page 1,
  1 item,
  `total_count` 1;
  new candidate `ron2k1/claude-code-structured-concurrency`;
  a PowerShell skill wrapper for Claude Code,
  not a job-object library,
  exits category mismatch;
  provider end.
- Topic literal `topic:process-containment`;
  page 1,
  2 items,
  `total_count` 2;
  new candidates `AayushhMishraa/rewind` (Linux) and `osteele/agent-execution` (application);
  no survivors;
  provider end.
- Topic literal `topic:process-supervision`;
  page 1,
  75 items,
  `total_count` 75;
  new candidates `RooAGI/agent-supervisor`,
  `damianh/LittleForker`,
  `osteele/with-limits`,
  `darshanrajagoli/headroom`,
  `crowsi-net/crowsi-process-adapter`,
  `SiedahmedM/browserguard`,
  `13upto200/zombie-killer-tray`,
  `13upto200/safe-start-for-codex`;
  new screening survivors `agent-supervisor`,
  `with-limits`;
  `crowsi-process-adapter` delegates to `processkit` and exits as a duplicate consumer;
  `browserguard`,
  `zombie-killer-tray` and `safe-start-for-codex` lack Windows job objects or are applications;
  provider end.

#### Expansion GitHub code search records

- Literal `CreateJobObject`;
  pages 1 through 3,
  100 each,
  `total_count` 95360;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.
- Literal `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  pages 1 through 5,
  100 each,
  `total_count` 61184;
  new candidates `microsoft/hcsshim`,
  `microsoft/mxc`,
  `iokaio/airk`,
  `Devolutions/devolutions-gateway`,
  `Justar96/bake`,
  `yankeeinlondon/rusty-biscuit`,
  `aubepkg/aube`;
  new screening survivors `mxc-sdk`;
  `hcsshim` exits as an unimportable Go internal package,
  and the rest are application-internal components that exit on category mismatch;
  stop:
  pages 4 and 5 added no new screening survivor.
- Literal `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  pages 1 through 5,
  100 each,
  `total_count` 5256;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 4 and 5 no new screening survivor.
- Literal `STARTUPINFOEX`;
  pages 1 through 5,
  100 each,
  `total_count` 34560;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 4 and 5 no new screening survivor.
- Literal `kill on close`;
  pages 1 through 3,
  100 each,
  `total_count` 42205184;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.
- Literal `process supervision`;
  pages 1 through 3,
  100 each,
  `total_count` 1880064;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.
- Literal `process containment`;
  pages 1 through 3,
  100 each,
  `total_count` 2330624;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.
- Literal `job object wrapper`;
  pages 1 through 3,
  100 each,
  `total_count` 5079040;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.
- Literal `child process guard`;
  pages 1 through 3,
  100 each,
  `total_count` 10043392;
  new candidates none beyond the candidate ledger;
  new screening survivors none;
  stop:
  pages 2 and 3 no new screening survivor.

#### Expansion web search records

Each expansion web query used the Pi `web_search` tool,
no include list,
no date filter,
provider default order,
page 1,
and no next cursor was returned,
so provider end was reached.

- Literal `CreateJobObject`;
  result count 50;
  new candidates `atrium`,
  `navigera`,
  `open-edge-platform/geti` (application),
  `hcsshim` (already);
  new screening survivors none.
- Literal `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  result count 50;
  new candidates `tirith-core`,
  `electron-job-addon`,
  `navigera`,
  `hcsshim`;
  new screening survivors none;
  `tirith-core` fails H4 on `AGPL-3.0-only`;
  `electron-job-addon` is a Node addon requiring a Node runtime,
  not a component of the Rust worker or PowerShell hook.
- Literal `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  result count 49;
  new candidates `firehazard`,
  `hcsshim`,
  `google/mozc` pull request;
  new screening survivors `firehazard`;
  `mozc` is an application change.
- Literal `STARTUPINFOEX`;
  result count 50;
  new candidates `microsoft/CsWin32`,
  `ghostty-org/ghostty`,
  `pty4j`;
  new screening survivors none;
  none is a Windows job-object owner.
- Literal `kill on close`;
  result count 46;
  new candidates `hyprwm/Hyprland` Windows dispatcher pull request,
  `receptron/mulmoterminal`;
  new screening survivors none;
  both are application changes.
- Literal `process supervision`;
  result count 49;
  new candidates none that owns a Windows job object;
  new screening survivors none.
- Literal `process containment`;
  result count 42;
  new candidates none that owns a Windows job object;
  new screening survivors none.
- Literal `job object wrapper`;
  result count 47;
  new candidates none that owns a Windows job object;
  new screening survivors none.
- Literal `child process guard`;
  result count 49;
  new candidates `ChildProcessGuard` (already),
  `harper-process-guard` (already),
  `memcordon` (already),
  `exwork`;
  new screening survivors none;
  `exwork` is an execution handoff,
  not a job-object library.

#### Expansion repository records

All used the same `rg -n -i --fixed-strings --glob '!**/node_modules/**' --glob '!**/Cargo.lock'` command,
whole `doc/` and `package/` searched,
no pagination,
provider end.

- Literal `CreateJobObject`;
  22 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  28 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  2 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `STARTUPINFOEX`;
  2 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `kill on close`;
  1 matching line;
  new candidates none;
  new screening survivors none.
- Literal `process supervision`;
  15 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `process containment`;
  2 matching lines;
  new candidates none;
  new screening survivors none.
- Literal `job object wrapper`;
  1 matching line;
  new candidates none;
  new screening survivors none.
- Literal `child process guard`;
  1 matching line;
  new candidates none;
  new screening survivors none.

#### Saturation and terminal discovery result

- crates.io API:
  saturated for every frozen round 1 and expansion query by provider end or two consecutive complete pages with no new screening survivor.
- GitHub repository and topic search:
  saturated for every frozen round 1 and expansion query by provider end or two consecutive complete pages with no new screening survivor.
- GitHub code search:
  saturated for every frozen round 1 and expansion query by two consecutive complete pages with no new screening survivor;
  the provider's huge `total_count` was not exhausted,
  and its legacy result pages overlapped,
  so the class is recorded as saturated by the page rule,
  not by exhaustion.
- Web search:
  saturated for every query by provider end with no next cursor.
- Repository records:
  saturated for every query by whole-repository search.
- Terminal discovery result:
  **saturated,
  with at least two screening survivors**.
  The seven earlier finalists remain,
  and the new serious alternatives in the next section are additional screening survivors.

## Candidate ledger

Each row is a subsection giving candidate,
discovery source,
base category,
overlays and screening result.

### PowerShell hook makes the job object

- Candidate:
  the project's own PowerShell hook creates the job object through `Add-Type`
  C# P/Invoke declarations around `CreateJobObject`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and `CloseHandle`,
  as
  [`repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md)
  did at lines 1471-1564.
  No external upstream repository exists for this candidate.
- Discovery source:
  the brief's named candidate,
  the design's open choice,
  and the prototype record.
- Base category:
  inspectable open-source local technology,
  project-owned hook code rather than a library.
- Overlays:
  high-trust execution in a shell hook;
  native Win32 boundary through P/Invoke;
  multi-platform claim because the hook ships beside Linux hooks.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: the PowerShell hook makes the job object`.
  It is a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### windows-sys

- Candidate:
  `windows-sys` `0.101.0`,
  [crates.io](https://crates.io/crates/windows-sys/0.101.0),
  source repository [`microsoft/windows-rs`](https://github.com/microsoft/windows-rs),
  tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  published 2026-11-30T18:04:42Z.
- Discovery source:
  the brief's named candidate,
  repository precedent in `doc/planning/cli-git-rust-open-decisions.md:717-749`,
  `doc/planning/cli-git-merge-auto-resolution.md:854`,
  and `package/async-prompt/cli/Cargo.lock:376-381`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native and generated-code boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: windows-sys`.
  It is a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### windows

- Candidate:
  `windows` `0.101.0`,
  [crates.io](https://crates.io/crates/windows/0.101.0),
  source repository [`microsoft/windows-rs`](https://github.com/microsoft/windows-rs),
  tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  published 2026-11-30T18:04:55Z.
- Discovery source:
  the brief's named candidate,
  repository precedent in `rust-catalog.toml:159`,
  `doc/planning/cli-git-rust-open-decisions.md:717-749`,
  and manifests that already use `windows`
  (`package/file-manager/app/Cargo.toml:41`,
  `package/music-player/desktop-app/Cargo.toml:222`).
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native and generated-code boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in section `Targeted source evidence: windows`.
  It is a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### win32job

- Candidate:
  `win32job` `2.1.0`,
  [crates.io](https://crates.io/crates/win32job/2.1.0),
  source repository [`ohadravid/win32job-rs`](https://github.com/ohadravid/win32job-rs),
  tag `v2.1.0`,
  commit `9c980106cf7ac69cd471539300c21aca67c2e066`,
  published 2026-11-10T18:37:34Z.
- Discovery source:
  the brief's named candidate and general knowledge of Windows job-object crates.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native boundary through its `windows` dependency;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: win32job`.
  It is a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### process-wrap

- Candidate:
  `process-wrap` `11.1.0`,
  [crates.io](https://crates.io/crates/process-wrap/11.1.0),
  source repository [`watchexec/process-wrap`](https://github.com/watchexec/process-wrap),
  tag `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`,
  published 2026-12-09T05:26:27Z.
- Discovery source:
  the brief's named candidate,
  repository precedent in the watchexec vet,
  and the watchexec consumer source read in this report.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native and generated-code boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: process-wrap`.
  It is a finalist for the later Windows guest validation task,
  with the supervisor-process design change recorded as an open preference.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### command-group

- Candidate:
  `command-group` `5.0.1`,
  [crates.io](https://crates.io/crates/command-group/5.0.1),
  source repository [`watchexec/command-group`](https://github.com/watchexec/command-group),
  tag `v5.0.1`,
  commit `790d818d67ef091166bada894e1694cb543792bb`,
  published 2023-11-18T08:46:38Z.
- Discovery source:
  `process-wrap`'s `README.md:105` and `:137` naming `command-group`,
  and repository research `doc/research/wrapper-git-free-jobs-and-published-crates.md:2307,2388-2391`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native boundary through `winapi`;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: command-group`.
  It is a finalist for the later Windows guest validation task,
  with its succession notice and stale `winapi` dependency recorded as concerns.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### processkit

- Candidate:
  `processkit` `3.3.4`,
  [crates.io](https://crates.io/crates/processkit/3.3.4),
  source repository [`ZelAnton/ProcessKit-rs`](https://github.com/ZelAnton/ProcessKit-rs),
  tag `v3.3.4`,
  commit `ba1a6fe77cedad7e1ceeb9f30b158c94b5dc1bb6`,
  published 2026-08-22T10:52:37Z.
- Discovery source:
  repository research `doc/planning/monorepo-manager-route-research/stack-rust-crates.md:543-570`
  and `:805-825`,
  and the exploratory crates.io query recorded in section `Query schedule and discovery records`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native and generated-code boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence: processkit`.
  It is a finalist for the later Windows guest validation task,
  with its tokio requirement and supervisor-process design change recorded.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### kill_tree

- Candidate:
  `kill_tree` `0.2.4`,
  [crates.io](https://crates.io/crates/kill_tree/0.2.4),
  source repository [`oneofthezombies/kill-tree`](https://github.com/oneofthezombies/kill-tree),
  redirected to `harryplusplus/kill-tree`,
  tag `v0.2.4`,
  commit `f907de42b022700ba5fb311751f6a2ab6320aedc`,
  published 2024-02-12T23:44:58Z.
- Discovery source:
  repository research `doc/research/wrapper-git-free-jobs-and-published-crates.md:248,261,621-623`,
  and `doc/planning/cli-git-source-layout-target-tree.md:2357`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native boundary through `windows` `0.52.0`;
  multi-platform claim.
- Screening result:
  fails hard constraints H1 and H2 at screening and targeted source evidence.
  It does not create or use a Windows job object;
  it walks the process table and calls `TerminateProcess` on chosen processes.
  A caller must invoke it,
  so it cannot end the worker or descendants when the PowerShell host is killed.
  It exits before finalist validation.
  Its evidence is in section `Targeted source evidence: kill_tree`.

### pueue

- Candidate:
  `pueue`,
  a task manager application whose Windows process helper uses `process-wrap`
  (`doc/planning/monorepo-manager-route-research/from-scratch-inputs.md:965-969`),
  also named in `process-wrap` issue 84.
- Discovery source:
  repository research and `process-wrap` issue 84.
- Base category:
  inspectable open-source local technology at application level.
- Overlays:
  not applicable as a candidate component.
- Screening result:
  category mismatch.
  It is a task manager application,
  not a library that makes a job object for `async-prompt`,
  and its Windows helper uses `process-wrap`.
  It exits before targeted source evidence.

### New discovery candidates and screening ledger

Each subsection records a candidate found by the frozen round 1 or expansion queries.
Unless a section says otherwise,
base category is inspectable open-source local technology and overlays are
high-trust execution in a shell hook and prompt worker,
native Win32 boundary,
and multi-platform claim.
Earlier `pass to serious alternative` meant every screening gate was pass or pending targeted evidence,
with no known hard-gate failure;
the 2026-12-20 category screening recorded in each subsection's `- Category screening (2026-12-20)` bullet
screened each candidate for category fit from its own manifest.
Candidates that fit remain serious alternatives under
`Serious alternatives after category screening`;
candidates that failed category fit exit under
`Category mismatches exited after category screening` and supersede the earlier result.
Each remaining serious alternative now has targeted source evidence in the report's targeted-evidence folder,
and the owner's 2026-12-21 worker-self-assignment constraint applied under
`Owner constraint: the worker holds its own job` records which finalists remain
or exit.
No candidate is scored or recommended.
Earlier discovery clones were made under the discovery run scratch folder with
`gh repo clone <owner>/<repo> <scratch>/<name> -- --depth 1`;
the category screening read manifests at the recorded commits through the GitHub contents API
and ran no candidate code.

### win-custody

- Candidate:
  `win-custody` `0.1.7`,
  `115dkk/Win-Custody.rs` at commit `2715156d844f`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `job object`.
- Screening result:
  pass to serious alternative;
  `src/job.rs:15,202` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-5` declares `[package]`,
  `name = "win-custody"`,
  `version = "0.1.7"`,
  `edition = "2021"`,
  `rust-version = "1.77"`;
  library target exists at `src/lib.rs`;
  manifest read at `115dkk/Win-Custody.rs` commit `2715156d844f`;
  accessed 2026-12-20.

### job-limits

- Candidate:
  `job-limits` `0.1.0`,
  `lovelygenerator/job-limits` at commit `6d17b65cd51d`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io queries `job object` and `AssignProcessToJobObject`.
- Screening result:
  pass to serious alternative;
  `src/windows.rs:10` uses `CreateJobObjectW`,
  `AssignProcessToJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-6` declares `[package]`,
  `name = "job-limits"`,
  `version = "0.1.0"`,
  `edition = "2024"`,
  `rust-version = "1.88"`;
  library target exists at `src/lib.rs`;
  manifest read at `lovelygenerator/job-limits` commit `6d17b65cd51d`;
  accessed 2026-12-20.

### shep-tree

- Candidate:
  `shep-tree` `0.25.2`,
  `shep-pm/shep` at commit `f909c16cf806`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io queries `job object`,
  `process group windows` and `job-object` keyword.
- Screening result:
  pass to serious alternative;
  `crates/shep-tree/src/job.rs` owns a Windows job and uses `TerminateJobObject`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/shep-tree/Cargo.toml:1-5` declares `[package]`,
  `name = "shep-tree"`,
  `version.workspace = true`,
  `edition.workspace = true`;
  root `Cargo.toml:19-21` sets `version = "0.25.2"` and `edition = "2024"`;
  library target exists at `crates/shep-tree/src/lib.rs`;
  manifest read at `shep-pm/shep` commit `f909c16cf806`;
  accessed 2026-12-20.

### bonsai-windows-process

- Candidate:
  `bonsai-windows-process` `0.1.12`,
  `symbiogenesis/SnapdragonBonsaiRunner` at commit `61ddeceb97a1`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io query `job object`.
- Screening result:
  pass to serious alternative;
  `src/windows-process/src/native.rs:61,2070` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is an internal crate of a larger application repository.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `src/windows-process/Cargo.toml:1-13` declares `[package]`,
  `name = "bonsai-windows-process"`,
  `version = "0.1.12"`,
  `publish = ["crates-io"]`,
  and `[lib]` at line 13;
  library target exists at `src/windows-process/src/lib.rs`;
  manifest read at `symbiogenesis/SnapdragonBonsaiRunner` commit `61ddeceb97a1`;
  accessed 2026-12-20.

### windows-spawn

- Candidate:
  `windows-spawn` `0.1.0`,
  `P4suta/windows-spawn` at commit `953785ebbfc5`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `job object`.
- Screening result:
  pass to serious alternative;
  `src/sys.rs:34` uses `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `docs/adr/0004-job-attachment.md:7` records its job attachment path;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-6` declares `[package]`,
  `name = "windows-spawn"`,
  `version = "0.1.0"`,
  `edition = "2021"`,
  `rust-version = "1.84"`;
  library target exists at `src/lib.rs`;
  manifest read at `P4suta/windows-spawn` commit `953785ebbfc5`;
  accessed 2026-12-20.

### tokio-process-tools

- Candidate:
  `tokio-process-tools` `0.11.3`,
  `lpotthast/tokio-process-tools` at commit `d5195c768f70`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io queries `JobObject`,
  `process group windows` and `kill on job close`.
- Screening result:
  pass to serious alternative;
  `src/process_handle/group/job_object.rs:9` records the job-object wrapper and `CHANGELOG.md:91-95` records `AssignProcessToJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-5` declares `[package]`,
  `name = "tokio-process-tools"`,
  `version = "0.11.4"`,
  `edition = "2024"`,
  `rust-version = "1.89.0"`;
  the manifest at this commit declares `0.11.4`,
  while the Candidate bullet
  records crates.io `0.11.3`;
  library target exists at `src/lib.rs`;
  manifest read at `lpotthast/tokio-process-tools` commit `d5195c768f70`;
  accessed 2026-12-20.

### cargo-gamma-process

- Candidate:
  `cargo-gamma-process` `0.9.3` with `cargo-gamma-unsafe`,
  `microsoft/ox-tools` at commit `9cbffcfbff9f`,
  licence `MIT`.
- Discovery source:
  crates.io query `process group windows` and GitHub repository search.
- Screening result:
  pass to serious alternative;
  `crates/cargo-gamma-unsafe/src/job.rs:30,606` uses `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is an internal process-tree lifecycle crate of a larger workspace.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crates,
  native;
  manifests `crates/cargo-gamma-process/Cargo.toml:4-13` and
  `crates/cargo-gamma-unsafe/Cargo.toml:4-12` declare `name = "cargo-gamma-process"`
  and `name = "cargo-gamma-unsafe"`,
  both `version = "0.9.3"`;
  library targets exist at `crates/cargo-gamma-process/src/lib.rs` and
  `crates/cargo-gamma-unsafe/src/lib.rs`;
  manifest read at `microsoft/ox-tools` commit `9cbffcfbff9f`;
  accessed 2026-12-20.

### tauri-kit-sidecar

- Candidate:
  `tauri-kit-sidecar` `0.36.1`,
  `iyulab/tauri-kit` at commit `9daf3be7527b`,
  licence `MIT`.
- Discovery source:
  crates.io keyword query `job-object`.
- Screening result:
  pass to serious alternative;
  `crates/sidecar/src/lib.rs:547-574` creates a job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/sidecar/Cargo.toml:1-8` declares `[package]`,
  `name = "tauri-kit-sidecar"`,
  `version.workspace = true`,
  `edition.workspace = true`;
  root `Cargo.toml:5-10` sets `version = "0.36.1"` and `edition = "2021"`;
  library target exists at `crates/sidecar/src/lib.rs`;
  manifest read at `iyulab/tauri-kit` commit `9daf3be7527b`;
  accessed 2026-12-20.

### procstream

- Candidate:
  `procstream` `0.9.0`,
  `mmastrac/crok` at commit `959c675ce3ea`,
  licence `MIT/Apache-2.0`.
- Discovery source:
  crates.io queries `job object` and `process tree kill windows`.
- Screening result:
  pass to serious alternative;
  `crates/procstream/src/job.rs:253,294-295` sets `limit_kill_on_job_close` and calls `TerminateJobObject`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/procstream/Cargo.toml:1-9` declares `[package]`,
  `name = "procstream"`,
  `edition = "2024"`,
  and `[lib]` at lines 25-27;
  library target exists at `crates/procstream/src/lib.rs`;
  manifest read at `mmastrac/crok` commit `959c675ce3ea`;
  accessed 2026-12-20.

### cosca

- Candidate:
  `cosca` `0.11.0`,
  `bindreams/cosca` at commit `2f170588feca`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io queries `job object` and `process group windows`.
- Screening result:
  pass to serious alternative;
  `src/containment/windows.rs:2,1116-1131` creates a `KILL_ON_JOB_CLOSE` job and assigns a process;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-24` declares `[package]`,
  `name = "cosca"`,
  workspace `version = "0.11.0"`,
  `edition = "2021"`;
  `[lib]` at line 206;
  library target exists at `src/lib.rs`;
  manifest read at `bindreams/cosca` commit `2f170588feca`;
  accessed 2026-12-20.

### aster-forge-process

- Candidate:
  `aster_forge_process` `0.1.0-alpha.4`,
  `AsterCommunity/AsterForge` at commit `fc41999abd8f`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `process group windows`.
- Screening result:
  pass to serious alternative;
  `crates/aster_forge_process/src/platform/windows.rs:25,82-98,129` creates the job,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and terminates it;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/aster_forge_process/Cargo.toml:1-13` declares `[package]`,
  `name = "aster_forge_process"`,
  `version = "0.1.0-beta.1"`,
  `publish = true`;
  the manifest at this commit declares `0.1.0-beta.1`,
  while the Candidate bullet
  records `0.1.0-alpha.4`;
  library target exists at `crates/aster_forge_process/src/lib.rs`;
  manifest read at `AsterCommunity/AsterForge` commit `fc41999abd8f`;
  accessed 2026-12-20.

### child-tree

- Candidate:
  `child-tree` `0.2.5` and `child-tree-windows` `0.2.5`,
  `fujimogn/child-tree` at commit `fff5a6a63318`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io queries `kill on job close`,
  `process tree kill windows` and GitHub topic `process-tree`.
- Screening result:
  pass to serious alternative;
  `crates/child-tree-windows/src/lib.rs:3,29,157` creates a `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` job;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crates,
  native;
  manifest `Cargo.toml:1-13` declares `[package]`,
  `name = "child-tree"`,
  `version = "0.2.5"`,
  `edition = "2024"`;
  `crates/child-tree-windows/Cargo.toml:1-11` declares `name = "child-tree-windows"`
  and `version = "0.2.5"`;
  library targets exist at `src/lib.rs` and
  `crates/child-tree-windows/src/lib.rs`;
  manifest read at `fujimogn/child-tree` commit `fff5a6a63318`;
  accessed 2026-12-20.

### ovid-native-process

- Candidate:
  `ovid-native-process` `0.3.0`,
  `EzyGang/ovid-native` at commit `381c85d48a2a`,
  licence `MIT`.
- Discovery source:
  crates.io keyword query `job-object`.
- Screening result:
  pass to serious alternative;
  `crates/ovid-native-process/src/windows.rs:11,121-128` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/ovid-native-process/Cargo.toml:1-5` declares `[package]`,
  `name = "ovid-native-process"`,
  `version.workspace = true`;
  root `Cargo.toml:4-7` sets `version = "0.3.0"` and `edition = "2024"`;
  library target exists at `crates/ovid-native-process/src/lib.rs`;
  the root `ovid-native` package is a cdylib at `Cargo.toml:33-35`,
  but the candidate crate `ovid-native-process` is a separate normal library crate;
  manifest read at `EzyGang/ovid-native` commit `381c85d48a2a`;
  accessed 2026-12-20.

### process-tree-guard

- Candidate:
  `process-tree-guard` repository version `1.0.0` (crates.io `0.5.0`),
  `WikdSolvemProbler/process-tree-guard` at commit `1a22da6927e6`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io query `job object` and GitHub repository search `process tree kill windows`.
- Screening result:
  pass to serious alternative;
  `src/sys/windows.rs:419` defines `KILL_ON_JOB_CLOSE` and the library and binary targets use it;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  its normal use is a command guard binary,
  which adds a process to the design.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:4-9` declares `[package]`,
  `name = "process-tree-guard"`,
  `version = "1.0.0"`,
  `edition = "2021"`,
  `rust-version = "1.88"`;
  `[lib]` at lines 41-43 gives `src/lib.rs`;
  manifest read at `WikdSolvemProbler/process-tree-guard` commit `1a22da6927e6`;
  accessed 2026-12-20.

### verirun-platform

- Candidate:
  `verirun-platform` `0.4.0`,
  `david-engelmann/verirun` at commit `68b015c8d555`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io queries `process tree kill windows` and keyword `job-object`.
- Screening result:
  pass to serious alternative;
  `crates/verirun-platform/src/windows.rs:41,100,149,182` creates the job,
  assigns the child and terminates it;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/verirun-platform/Cargo.toml:1-4` declares `[package]`,
  `name = "verirun-platform"`,
  `version = "0.4.0"`,
  `edition.workspace = true`;
  library target exists at `crates/verirun-platform/src/lib.rs`;
  manifest read at `david-engelmann/verirun` commit `68b015c8d555`;
  accessed 2026-12-20.

### winbelt-core

- Candidate:
  `winbelt` `0.4.0` with `winbelt-core`,
  `LexianLix/WinBelt` at commit `a6d42a71b957`,
  licence `MIT`.
- Discovery source:
  crates.io queries `kill on job close` and `category=os::windows-apis`.
- Screening result:
  pass to serious alternative;
  `crates/winbelt-core/src/job.rs:6-19,42` creates a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/winbelt-core/Cargo.toml:1-4` declares `[package]`,
  `name = "winbelt-core"`,
  `version.workspace = true`;
  root `Cargo.toml:11-13` sets `version = "0.4.0"` and `edition = "2024"`;
  library target exists at `crates/winbelt-core/src/lib.rs`;
  manifest read at `LexianLix/WinBelt` commit `a6d42a71b957`;
  accessed 2026-12-20.

### nanosandbox

- Candidate:
  `nanosandbox` `0.4.0`,
  `Erio-Harrison/nanosandbox` at commit `000b2992efe0`,
  licence `MIT`.
- Discovery source:
  crates.io query `job object` and GitHub topic search.
- Screening result:
  pass to serious alternative;
  `src/platform/windows/job.rs:59` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-4` declares `[package]`,
  `name = "nanosandbox"`,
  `version = "0.4.0"`,
  `edition = "2024"`;
  library target exists at `src/lib.rs`;
  manifest read at `Erio-Harrison/nanosandbox` commit `000b2992efe0`;
  accessed 2026-12-20.

### sandboxrs-windows

- Candidate:
  `sandboxrs-windows` `0.1.1`,
  `TarunKurella/sandboxrs-windows` at commit `81e14e5567fa`,
  licence `MIT`.
- Discovery source:
  crates.io queries `kill on job close`,
  `category=os::windows-apis` and topic `job-object`.
- Screening result:
  pass to serious alternative;
  `src/job.rs:6,25,39` creates the job,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and assigns a process;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-5` declares `[package]`,
  `name = "sandboxrs-windows"`,
  `version = "0.1.1"`,
  `edition = "2021"`,
  `rust-version = "1.90"`;
  `[lib]` at lines 30-32 gives `src/lib.rs`;
  manifest read at `TarunKurella/sandboxrs-windows` commit `81e14e5567fa`;
  accessed 2026-12-20.

### mcp-reaper-core

- Candidate:
  `mcp-reaper-core` `0.2.0`,
  `thanhtrieunguyen/mcp-reaper` at commit `7f4251880b7e`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `AssignProcessToJobObject`.
- Screening result:
  pass to serious alternative;
  `crates/mcp-reaper-core/src/os/windows.rs:2,24,142,184` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  its normal model is an MCP process supervisor.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/mcp-reaper-core/Cargo.toml:1-4` declares `[package]`,
  `name = "mcp-reaper-core"`,
  `version.workspace = true`;
  library target exists at `crates/mcp-reaper-core/src/lib.rs`;
  manifest read at `thanhtrieunguyen/mcp-reaper` commit `7f4251880b7e`;
  accessed 2026-12-20.

### leptoskit_plugin_shell

- Candidate:
  `leptoskit_plugin_shell` `0.5.1`,
  `leptoskit/leptoskit` at commit `5ebda724f6a8`,
  root manifest licence `Unlicense`;
  crate manifest uses the workspace licence.
- Discovery source:
  crates.io query `job object`.
- Screening result:
  pass to serious alternative,
  with the Unlicense checked in the workspace manifest;
  `crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:30-42,73-94` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass pending licence review,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/leptoskit_plugin_shell/Cargo.toml:1-5` declares `[package]`,
  `name = "leptoskit_plugin_shell"`,
  `version = "0.5.1"`,
  `edition.workspace = true`;
  library target exists at `crates/leptoskit_plugin_shell/src/lib.rs`;
  manifest read at `leptoskit/leptoskit` commit `5ebda724f6a8`;
  accessed 2026-12-20.

### confinery-sandbox

- Candidate:
  `confinery-sandbox` `0.1.1`,
  `confinery/confinery` at commit `471910d816ad`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io queries `kill on job close` and `category=os::windows-apis`.
- Screening result:
  pass to serious alternative;
  `crates/confinery-sandbox/src/windows/mod.rs:4,21-25,214-220` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/confinery-sandbox/Cargo.toml:1-4` declares `[package]`,
  `name = "confinery-sandbox"`,
  `version.workspace = true`;
  library target exists at `crates/confinery-sandbox/src/lib.rs`;
  manifest read at `confinery/confinery` commit `471910d816ad`;
  accessed 2026-12-20.

### sunaba

- Candidate:
  `sunaba` `0.1.2`,
  `wusyong/sunaba` at commit `603211cd7176`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `kill on job close`.
- Screening result:
  pass to serious alternative;
  `src/windows.rs:58-59` and its job setup use `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:5-10` declares `[package]`,
  `name = "sunaba"`,
  `version = "0.1.2"`,
  `edition = "2024"`,
  `rust-version = "1.99"`;
  `[lib]` at line 25 gives `src/lib.rs`;
  manifest read at `wusyong/sunaba` commit `603211cd7176`;
  accessed 2026-12-20.

### a3s-sandbox

- Candidate:
  `a3s-sandbox` `0.3.0`,
  `A3S-Lab/Sandbox` at commit `b57773944555`,
  licence `MIT`.
- Discovery source:
  crates.io query `process tree kill windows`.
- Screening result:
  pass to serious alternative;
  `src/platform/windows.rs:31-35,284-290,322` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-14` declares `[package]`,
  `name = "a3s-sandbox"`,
  `version = "0.3.0"`,
  `edition = "2021"`,
  and `[lib]` at lines 12-14;
  library target exists at `src/lib.rs`;
  manifest read at `A3S-Lab/Sandbox` commit `b57773944555`;
  accessed 2026-12-20.

### memcordon-platform

- Candidate:
  `memcordon-platform` and `memcordon-windows-launch-core` `0.5.8-rc.31`,
  `Portfoligno/memcordon` at commit `582e8f35d9a8`,
  licence `MIT`.
- Discovery source:
  crates.io query `job object` and keyword `job-object`.
- Screening result:
  pass to serious alternative;
  `crates/memcordon-windows-launch-core/src/native.rs:25-30,387-433` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  the same file also names breakaway flags,
  which targeted evidence must read against H1;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crates,
  native;
  manifests `crates/memcordon-platform/Cargo.toml:1-12` and
  `crates/memcordon-windows-launch-core/Cargo.toml:1-8` declare `[package]`,
  `name = "memcordon-platform"` and `name = "memcordon-windows-launch-core"`,
  both with `version.workspace = true` and `publish = ["crates-io"]`;
  library targets exist at `crates/memcordon-platform/src/lib.rs` and
  `crates/memcordon-windows-launch-core/src/lib.rs`;
  manifest read at `Portfoligno/memcordon` commit `582e8f35d9a8`;
  accessed 2026-12-20.

### crabpot-windows

- Candidate:
  `crabpot` `0.11.0` with `crabpot-windows`,
  `shep-pm/crabpot` at commit `020c147b798f`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `kill on job close` and `process group windows`.
- Screening result:
  pass to serious alternative;
  `crates/crabpot-windows/srt-win/src/job.rs:4` and its job setup use `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/crabpot-windows/Cargo.toml:1-4` declares `[package]`,
  `name = "crabpot-windows"`,
  `version.workspace = true`;
  library target exists at `crates/crabpot-windows/src/lib.rs`;
  manifest read at `shep-pm/crabpot` commit `020c147b798f`;
  accessed 2026-12-20.

### miniature

- Candidate:
  `winpax/miniature` at commit `5e1d725a4419`,
  licence `Apache-2.0`.
- Discovery source:
  GitHub code search for `JobObject`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `src/job.rs:19-23,87-92` creates the job,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and assigns a child;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Rust,
  native executable package;
  manifest `Cargo.toml:5-8` declares `[package]`,
  `name = "miniature"`,
  `edition = "2024"`,
  with no `[lib]`;
  the repository tree at the commit has
  `src/main.rs` and no `src/lib.rs`;
  a Cargo check of a throwaway dependent printed `ignoring invalid dependency`
  `binpkg` `which is missing a lib target`,
  so the program cannot depend on it;
  manifest read at `winpax/miniature` commit `5e1d725a4419`;
  accessed 2026-12-20.

### with-limits

- Candidate:
  `osteele/with-limits` at commit `376f65dd8bc0`,
  licence `MIT`.
- Discovery source:
  GitHub repository and topic search `process supervision`.
- Screening result:
  pass to serious alternative;
  `src/platform.rs:336-340,377-438` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-5` declares `[package]`,
  `name = "with-limits"`,
  `version = "0.2.0"`,
  `edition = "2021"`,
  `rust-version = "1.85"`;
  `[[bin]]` at lines 15-17 is a binary target,
  and a library target exists at
  `src/lib.rs`;
  manifest read at `osteele/with-limits` commit `376f65dd8bc0`;
  accessed 2026-12-20.

### active-rpc-process-tree

- Candidate:
  `active-rpc-process-tree` `0.1.0`,
  `Active-Official/active-rpc` at commit `b474c74a4a9d`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  crates.io query `process tree kill windows`.
- Screening result:
  pass to serious alternative;
  `process-tree/src/lib.rs:21,194-228` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `process-tree/Cargo.toml:1-15` declares `[package]`,
  `name = "active-rpc-process-tree"`,
  `version = "0.1.0"`,
  `edition = "2021"`,
  `publish = true`,
  and `[lib]` at lines 13-15;
  library target exists at `process-tree/src/lib.rs`;
  manifest read at `Active-Official/active-rpc` commit `b474c74a4a9d`;
  accessed 2026-12-20.

### weavatrix-lsp-client

- Candidate:
  `weavatrix-lsp-client` `0.1.0`,
  `sergii-ziborov/weavatrix-lsp` at commit `d5dc2ad6f000`,
  licence `MIT`.
- Discovery source:
  crates.io query `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
- Screening result:
  pass to serious alternative;
  `crates/weavatrix-lsp-client/src/process/windows.rs:12-60` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/weavatrix-lsp-client/Cargo.toml:1-13` declares `[package]`,
  `name = "weavatrix-lsp-client"`,
  `version = "0.1.0"`,
  `publish = ["crates-io"]`;
  library target exists at `crates/weavatrix-lsp-client/src/lib.rs`;
  manifest read at `sergii-ziborov/weavatrix-lsp` commit `d5dc2ad6f000`;
  accessed 2026-12-20.

### prick-exec

- Candidate:
  `prick-exec` `2026.1213.0`,
  `yashau/prick` at commit `2711e96d1e34`,
  licence `MIT`.
- Discovery source:
  crates.io query `child process guard`.
- Screening result:
  pass to serious alternative;
  `crates/prick-exec/src/winjob.rs:13,37,61-71` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/prick-exec/Cargo.toml:1-5` declares `[package]`,
  `name = "prick-exec"`,
  `version.workspace = true`,
  `edition.workspace = true`;
  library target exists at `crates/prick-exec/src/lib.rs`;
  manifest read at `yashau/prick` commit `2711e96d1e34`;
  accessed 2026-12-20.

### firehazard

- Candidate:
  `firehazard` `0.0.0-2022-09-10`,
  `MaulingMonkey/firehazard` at commit `1b5818d8fa6c`,
  licence `Apache-2.0 OR MIT`.
- Discovery source:
  web search `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
- Screening result:
  pass to serious alternative;
  `src/job/job_funcs.rs` and `src/job/object/limit.rs` expose `CreateJobObjectA/W`,
  `AssignProcessToJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a low-level binding crate with a 2022 prerelease version.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:7-14` declares `[package]`,
  `name = "firehazard"`,
  `version = "0.0.0-2022-09-10"`,
  `edition = "2021"`,
  `rust-version = "1.87.0"`;
  library target exists at `src/lib.rs`;
  manifest read at `MaulingMonkey/firehazard` commit `1b5818d8fa6c`;
  accessed 2026-12-20.

### agent-supervisor

- Candidate:
  `agent-supervisor` `0.3.1`,
  `RooAGI/agent-supervisor` at commit `aa12c0922174`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io query `process supervision` and GitHub topic `process-supervision`.
- Screening result:
  pass to serious alternative;
  `src/process_control.rs:1059-1065` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `Cargo.toml:1-4` declares `[package]`,
  `name = "agent-supervisor"`,
  `version = "0.4.0"`,
  `edition = "2021"`;
  the manifest at this commit declares `0.4.0`,
  while the Candidate bullet
  records `0.3.1`;
  library target exists at `src/lib.rs`;
  manifest read at `RooAGI/agent-supervisor` commit `aa12c0922174`;
  accessed 2026-12-20.

### adk-sandbox

- Candidate:
  `adk-sandbox` `3.0.0`,
  `zavora-ai/adk-rust` at commit `8682dabb43c7`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io query `JobObject`.
- Screening result:
  pass to serious alternative;
  `adk-sandbox/src/process_tree.rs:30,371` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  the crate sits in a large workspace.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `adk-sandbox/Cargo.toml:1-5` declares `[package]`,
  `name = "adk-sandbox"`,
  `version.workspace = true`,
  `edition.workspace = true`;
  library target exists at `adk-sandbox/src/lib.rs`;
  manifest read at `zavora-ai/adk-rust` commit `8682dabb43c7`;
  accessed 2026-12-20.

### mxc-sdk process container

- Candidate:
  `mxc-sdk` process container,
  `microsoft/mxc` at commit `6ed7dd96129b`,
  licence `MIT`.
- Discovery source:
  GitHub code search for `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and web search.
- Screening result:
  pass to serious alternative;
  `src/mxc-sdk/src/backends/process_container/common/job_object.rs:10` and its job setup use `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a component of a larger sandbox SDK.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `src/mxc-sdk/Cargo.toml:1-14` declares `[package]`,
  `name = "mxc-sdk"`,
  `version.workspace = true`,
  `edition.workspace = true`,
  and `[lib]` at lines 12-14;
  library target exists at `src/mxc-sdk/src/lib.rs`;
  manifest read at `microsoft/mxc` commit `6ed7dd96129b`;
  accessed 2026-12-20.

### sysprims-timeout

- Candidate:
  `sysprims-timeout` `0.7.0`,
  `3leaps/sysprims` at commit `d5581e017258`,
  licence `MIT OR Apache-2.0`.
- Discovery source:
  dependency named in `sysprims-pty` source found by crates.io query `child process guard`;
  recorded as a later term without another query round.
- Screening result:
  pass to serious alternative;
  `crates/sysprims-timeout/src/windows.rs` and `docs/design/sysprims-timeout/timeout-compliance.md:49` record `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and prepared job assignment;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/sysprims-timeout/Cargo.toml:1-10` declares `[package]`,
  `name = "sysprims-timeout"`,
  `version.workspace = true`,
  `publish = true`;
  library target exists at `crates/sysprims-timeout/src/lib.rs`;
  manifest read at `3leaps/sysprims` commit `d5581e017258`;
  accessed 2026-12-20.

### warrantor

- Candidate:
  `warrantor-warrant` `1.0.0`,
  `MuVeraAI-Corporation/Warrantor` at commit `6f4138483fa9`,
  licence `Apache-2.0`.
- Discovery source:
  web search `kill on job close`.
- Screening result:
  pass to serious alternative;
  `rust/warrant/src/supervise.rs:308-427` creates the job,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and assigns a process;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  the Python harness in the same repository repeats the lifetime rule.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `rust/warrant/Cargo.toml:1-4` declares `[package]`,
  `name = "warrantor-warrant"`,
  `version.workspace = true`,
  `edition.workspace = true`;
  library target exists at `rust/warrant/src/lib.rs`;
  manifest read at `MuVeraAI-Corporation/Warrantor` commit `6f4138483fa9`;
  accessed 2026-12-20.

### wincage

- Candidate:
  `wincage`,
  `rymorrisj/wincage` at commit `9de0ef2094fe`,
  licence `MIT`.
- Discovery source:
  crates.io query `kill on job close` and GitHub repository search `job object`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `wincage/job.py:16,105-128` and `wincage/src/job.cpp:4,20` set `KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Python library with a compiled native helper,
  so the worker or hook would need an extra runtime or process.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Python package with a C++20 helper executable;
  runtime Python `>=3.10`;
  manifest `pyproject.toml:5-8,12,26-28` declares `wincage` `0.2.0`,
  `requires-python = ">=3.10"` and package data `sandbox_host.exe`;
  `wincage/build.sh:19-32` compiles the C++20 helper with `g++`;
  neither the Python package nor its C++ helper is a Rust crate or .NET assembly;
  manifest read at `rymorrisj/wincage` commit `9de0ef2094fe`;
  accessed 2026-12-20.

### win-safesubprocess

- Candidate:
  `win-safesubprocess`,
  `mokusatsu/win_safesubprocess` at commit `24be26f05f78`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `kill on job close` and `job object wrapper`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `src/win_safesubprocess/_win32.py:20,106-108` declares and uses `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Python wrapper and needs an extra Python process from the Rust worker or PowerShell hook.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Python package;
  runtime Python `>=3.10,<3.15`;
  manifest `pyproject.toml:5-10,19-25` declares `win-safesubprocess` `0.1.0` and
  `requires-python = ">=3.10,<3.15"` and classifies `Programming Language :: Python :: 3`;
  a Python package is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `mokusatsu/win_safesubprocess` commit `24be26f05f78`;
  accessed 2026-12-20.

### processconcierge

- Candidate:
  `processconcierge`,
  `behaviorengineering/processconcierge` at commit `c76e0cfcfa87`,
  licence `MIT`.
- Discovery source:
  GitHub repository searches `process tree kill windows` and `process group windows`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `pkg/proc/unit_windows.go:51` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Go library and would need an extra Go process or binding.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Go module;
  runtime Go 1.27.0;
  manifest `go.mod:1-3` declares module `github.com/behaviorengineering/processconcierge`
  and `go 1.27.0`;
  a Go module is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `behaviorengineering/processconcierge` commit `c76e0cfcfa87`;
  accessed 2026-12-20.

### go-winjob

- Candidate:
  `go-winjob`,
  `kolesnikovae/go-winjob` at commit `049537be0656`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `job object`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `limits.go:41` and `jobapi/jobapi.go` expose `WithKillOnJobClose` and job calls;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Go binding library.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Go module;
  runtime Go 1.14;
  manifest `go.mod:1-3` declares module `github.com/kolesnikovae/go-winjob`
  and `go 1.14`;
  a Go module is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `kolesnikovae/go-winjob` commit `049537be0656`;
  accessed 2026-12-20.

### go-bindings-win32

- Candidate:
  `deploymenttheory/go-bindings-win32` at commit `17803ecbad5d`,
  licence `MIT`.
- Discovery source:
  web search `JobObject`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `bindings/win32/system/jobobjects/jobobjects_enums.go:348` and the generated function bindings expose `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and job calls;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is generated Go Win32 bindings.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Go module;
  runtime Go 1.25.0;
  manifest `go.mod:1-3` declares module `github.com/deploymenttheory/go-bindings-win32`
  and `go 1.25.0`;
  a Go module is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `deploymenttheory/go-bindings-win32` commit `17803ecbad5d`;
  accessed 2026-12-20.

### child-process-guard

- Candidate:
  `ChildProcessGuard`,
  `iyulab/ChildProcessGuard` at commit `b13b5b6c7fab`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `job object` and web search `child process guard`.
- Screening result:
  pass to serious alternative;
  `src/ChildProcessGuard/ProcessGuardian.cs:775` and `NativeMethods.cs:98` set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET library that the PowerShell hook could load but the Rust worker cannot link directly.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `src/ChildProcessGuard/ChildProcessGuard.csproj:1,4` declares
  `Microsoft.NET.Sdk` and `<TargetFrameworks>netstandard2.0;netstandard2.1;net10.0</TargetFrameworks>`;
  the SDK project defaults to a library output;
  manifest read at `iyulab/ChildProcessGuard` commit `b13b5b6c7fab`;
  accessed 2026-12-20.

### windows-job-api

- Candidate:
  `WindowsJobAPI`,
  `HMBSbige/WindowsJobAPI` at commit `54dcc69873b7`,
  licence `MIT`,
  GitHub repository metadata marks it archived.
- Discovery source:
  GitHub repository search `job object`.
- Screening result:
  pass to serious alternative;
  `src/WindowsJobAPI/JobObject.cs:8` sets `JobObjectLimit.KillOnJobClose`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  archived state is a maintenance concern;
  it is a .NET library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `src/WindowsJobAPI/WindowsJobAPI.csproj:1` declares `Microsoft.NET.Sdk`;
  `Directory.Build.props:3` sets `<TargetFramework>net10.0</TargetFramework>`;
  the SDK project defaults to a library output;
  manifest read at `HMBSbige/WindowsJobAPI` commit `54dcc69873b7`;
  accessed 2026-12-20.

### jobobject-net

- Candidate:
  `JobObject.Net`,
  `jmderuty/JobObject.Net` at commit `2463738a0dc1`,
  licence `Apache-2.0`.
- Discovery source:
  GitHub repository search `job object`.
- Screening result:
  pass to serious alternative;
  `JobObject.Net/Job.cs:46,163` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET Framework 4.5 class-library assembly;
  manifest `JobObject.Net/JobObject.Net.csproj:2,8,12` is an old-style project with
  `<OutputType>Library</OutputType>` and `<TargetFrameworkVersion>v4.5</TargetFrameworkVersion>`;
  Microsoft documents .NET Framework compatibility mode for .NET Core projects
  (<https://learn.microsoft.com/en-us/dotnet/core/porting/third-party-deps>),
  so loadability under the PowerShell 7 modern .NET runtime is pending targeted evidence;
  manifest read at `jmderuty/JobObject.Net` commit `2463738a0dc1`;
  accessed 2026-12-20.

### jobobject-sharp

- Candidate:
  `JobObjectSharp`,
  `udaken/JobObjectSharp` at commit `88be2f036c2a`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `JobObject`.
- Screening result:
  pass to serious alternative;
  `JobObjectSharp/JobObject.cs:10,18` creates a kill-on-close job;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `JobObjectSharp/JobObjectSharp.csproj:1,4` declares `Microsoft.NET.Sdk`
  and `<TargetFramework>netstandard2.0</TargetFramework>`;
  the SDK project defaults to a library output;
  manifest read at `udaken/JobObjectSharp` commit `88be2f036c2a`;
  accessed 2026-12-20.

### fs-processes

- Candidate:
  `fs-processes`,
  `williamb1024/fs-processes` at commit `43dbf5fc2cd2`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `job object`.
- Screening result:
  pass to serious alternative;
  `Source/Fs.Processes/JobObjects/JobLimits.cs:129,202` sets `KillOnJobClose`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `Source/Fs.Processes/Fs.Processes.csproj:1,4` declares `Microsoft.NET.Sdk`
  and `<TargetFrameworks>net46;net47;netstandard2.0</TargetFrameworks>`;
  the `netstandard2.0` asset is loadable by modern .NET and the SDK project defaults to a library output;
  manifest read at `williamb1024/fs-processes` commit `43dbf5fc2cd2`;
  accessed 2026-12-20.

### managed-sandbox

- Candidate:
  `ManagedSandbox`,
  `ificator/ManagedSandbox` at commit `7148573d4489`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `JobObject`.
- Screening result:
  pass to serious alternative;
  `src/JobObject/JobObject.cs:106` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET sandbox library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET Framework 4.7.2 class-library assembly;
  manifest `src/ManagedSandbox.csproj:2,8,12` is an old-style project with
  `<OutputType>Library</OutputType>` and `<TargetFrameworkVersion>v4.7.2</TargetFrameworkVersion>`;
  Microsoft documents .NET Framework compatibility mode for .NET Core projects
  (<https://learn.microsoft.com/en-us/dotnet/core/porting/third-party-deps>),
  so loadability under the PowerShell 7 modern .NET runtime is pending targeted evidence;
  manifest read at `ificator/ManagedSandbox` commit `7148573d4489`;
  accessed 2026-12-20.

### restricted-process-net

- Candidate:
  `RestrictedProcess.NET`,
  `NikolayIT/RestrictedProcess.NET` at commit `bc67ea01ff0a`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `JobObject`.
- Screening result:
  pass to serious alternative;
  `src/RestrictedProcess/JobObjects/PrepareJobObject.cs:31` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET sandbox library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `src/RestrictedProcess/RestrictedProcess.csproj:1,4` declares
  `Microsoft.NET.Sdk` and `<TargetFrameworks>net8.0-windows;net10.0-windows</TargetFrameworks>`;
  the SDK project defaults to a library output;
  manifest read at `NikolayIT/RestrictedProcess.NET` commit `bc67ea01ff0a`;
  accessed 2026-12-20.

### job-list-dotnet

- Candidate:
  `ProcThreadAttributeJobListDotNet` `1.0.0`,
  `taspeotis/ProcThreadAttributeJobListDotNet` at commit `92eee1810550`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
- Screening result:
  pass to serious alternative;
  `ProcThreadAttributeJobListDotNet/JobObjectLimit.cs:23` and its job creation helper create a kill-on-close job and use the creation-time job-list attribute;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a .NET library.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  C#,
  .NET class-library assembly;
  manifest `ProcThreadAttributeJobListDotNet/ProcThreadAttributeJobListDotNet.csproj:1,7-8`
  declares `Microsoft.NET.Sdk`,
  `<OutputType>Library</OutputType>` and `<TargetFramework>netstandard2.0</TargetFramework>`;
  manifest read at `taspeotis/ProcThreadAttributeJobListDotNet` commit `92eee1810550`;
  accessed 2026-12-20.

### opencode-job-shell

- Candidate:
  `opencode-windows-job-shell`,
  `DanielZhao1990/opencode-windows-job-shell` at commit `e14dd28e001c`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `job object wrapper`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `src/managed_shell.cs:4,21` creates a job with `KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a wrapper executable and adds a process in front of the worker.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  C#,
  .NET Framework 4.8;
  runtime a standalone `managed_shell.exe` wrapper executable;
  the repository tree at the commit has no project or module manifest;
  `scripts/build.bat:6,8,16` requires .NET Framework 4.8 `csc.exe` and compiles with
  `/target:exe` to `managed_shell.exe`;
  `README.md:1-6,120` describes a SHELL/COMSPEC wrapper executable and requires
  .NET Framework 4.8;
  `src/managed_shell.cs:119,178,203` declares internal types and private `Main`;
  this is neither a Rust crate nor a .NET library assembly or PowerShell module a hook can load;
  repository tree and files read at `DanielZhao1990/opencode-windows-job-shell` commit `e14dd28e001c`;
  accessed 2026-12-20.

### vsoft-process

- Candidate:
  `VSoft.Process`,
  `VSoftTechnologies/VSoft.Process` at commit `c828ad03c71f`,
  licence `Apache-2.0`.
- Discovery source:
  GitHub repository search `process group windows`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `Source/VSoft.Process.Windows.pas:197` and `README.md:476-477` create a kill-on-close job;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Delphi library and would need a helper process or binding.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Delphi (Object Pascal),
  native Win64 package;
  runtime Delphi 13.0 RTL and VCL;
  manifest `Packages/RAD Studio 13.0/VSoft.ProcessR.dproj:4,6,8,15` declares
  `<AppType>Package</AppType>`,
  `<FrameworkType>None</FrameworkType>`,
  `<Platform>Win64</Platform>` and `<DPMCompiler>delphi13.0</DPMCompiler>`;
  `Packages/RAD Studio 13.0/VSoft.ProcessR.dpk:1,33-49` is a Delphi package that
  requires `rtl` and lists `.pas` Pascal units;
  a Delphi native package is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `VSoftTechnologies/VSoft.Process` commit `c828ad03c71f`;
  accessed 2026-12-20.

### lp-box

- Candidate:
  `lp_box.h`,
  `LoPalma/lp_box.h` at commit `35146530081f`,
  licence `GPL-3.0`.
- Discovery source:
  GitHub repository search `process containment`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative with licence review pending;
  repository precedent says LGPL-3.0-or-later code may be combined with GPL-3.0 code;
  `lp_box.h:6021` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pending licence review,
  H5 pending targeted evidence;
  it is a C single-header library.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  C,
  native single-header library;
  runtime native C compiled into a C or C++ consumer;
  the repository tree at the commit contains only `LICENSE`,
  `README.md` and `lp_box.h`,
  with no package manifest;
  `README.md:2,32-35` describes a dependency-free single-header C layer and shows a C
  `#include "lp_box.h"` example;
  `lp_box.h:1-22` is a C header with `stddef.h`,
  `stdint.h`,
  `stdbool.h` and `extern "C"`;
  a C header is neither a Rust crate nor a .NET assembly or PowerShell module;
  repository tree and files read at `LoPalma/lp_box.h` commit `35146530081f`;
  accessed 2026-12-20.

### tg123-jobobject

- Candidate:
  `jobobject`,
  `tg123/jobobject` at commit `4948f3bdbc0b`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `job object`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `jobobject.go:29` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is a Go library.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  Go module;
  runtime Go 1.16;
  manifest `go.mod:1-3` declares module `github.com/tg123/jobobject`
  and `go 1.16`;
  a Go module is neither a Rust crate nor a .NET assembly or PowerShell module;
  manifest read at `tg123/jobobject` commit `4948f3bdbc0b`;
  accessed 2026-12-20.

### jobobject-wrapper

- Candidate:
  `JobObjectWrapper`,
  `alonf/JobObjectWrapper` at commit `cca79acd6dea`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `JobObject`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `JobManagement/JobLimits.cpp:303` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  it is an old C++ library with generated build artifacts in the repository.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  C++/CLI,
  .NET Framework 4.0 mixed-mode library;
  runtime .NET Framework 4.0 CLR plus native C++;
  manifest `JobManagement/JobManagement.vcxproj:28,30,34,37` declares `Keyword`
  `ManagedCProj`,
  `<TargetFrameworkVersion>4.0</TargetFrameworkVersion>`,
  `<ConfigurationType>DynamicLibrary</ConfigurationType>` and `<CLRSupport>true</CLRSupport>`;
  `JobObjectWrapper.nuspec:15-19` lists `net40` framework assemblies;
  Microsoft Learn `How to port a C++/CLI project to .NET`
  (<https://learn.microsoft.com/en-us/dotnet/core/porting/cpp-cli>) requires
  `<CLRSupport>NetCore</CLRSupport>` and a `TargetFramework` such as `net11.0` for .NET,
  so this .NET Framework C++/CLI assembly is not loadable by the PowerShell 7 .NET runtime as-is;
  manifest read at `alonf/JobObjectWrapper` commit `cca79acd6dea`;
  accessed 2026-12-20.

### proc-safe

- Candidate:
  `proc-safe`,
  `openclaw/proc-safe` at commit `c002163eaa8c`,
  licence `MIT`.
- Discovery source:
  GitHub repository search `process containment`.
- Earlier job-object screening result (superseded by category screening):
  pass to serious alternative;
  `native/src/windows_job.rs:488-556` assigns the current process and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence;
  its public package is a Node.js/TypeScript library with a native Rust helper.
- Category screening (2026-12-20):
  exits on category mismatch;
  language and runtime from manifest:
  TypeScript and JavaScript package,
  Rust N-API addon helper;
  runtime Node.js;
  manifest `package.json:2-3,31,128-130` declares `@openclaw/proc-safe` `0.9.0`,
  `"type": "module"` and `"engines": {"node": ">=22"}`;
  `native/Cargo.toml:1-11,17-19` declares `proc-safe-native`,
  `publish = false`,
  `[lib] crate-type = ["cdylib"]` and `napi` dependencies;
  the public package is the Node package and the cdylib-only helper is not a
  Rust crate a Rust dependency can link;
  manifest read at `openclaw/proc-safe` commit `c002163eaa8c`;
  accessed 2026-12-20.

### cocoon-sandbox

- Candidate:
  `cocoon-sandbox`,
  `sunilksundaram/cocoon-sandbox` at commit `0a66ec1266eb`,
  licence `MIT`.
- Discovery source:
  crates.io query `process containment`.
- Screening result:
  pass to serious alternative;
  `crates/cocoon-platform/src/windows.rs:24-31,62-71` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/cocoon-platform/Cargo.toml:1-4` declares `[package]`,
  `name = "cocoon-platform"`,
  `version.workspace = true`;
  root `Cargo.toml:11-13` sets `version = "0.3.0"` and `edition = "2021"`;
  library target exists at `crates/cocoon-platform/src/lib.rs`;
  the ledger heading uses the repository name;
  the crate is `cocoon-platform`;
  manifest read at `sunilksundaram/cocoon-sandbox` commit `0a66ec1266eb`;
  accessed 2026-12-20.

### cageforge

- Candidate:
  `cageforge`,
  `m62624/cageforge` at commit `6428eac514e1`,
  licence `Apache-2.0`.
- Discovery source:
  crates.io query `process tree kill windows`.
- Screening result:
  pass to serious alternative;
  `crates/cageforge-windows/src/runner/parent.rs:17,399-409` creates the job and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  H1/H2 pending targeted evidence,
  H3 pending targeted evidence,
  H4 pass,
  H5 pending targeted evidence.
- Category screening (2026-12-20):
  serious alternative;
  language and runtime from manifest:
  Rust Cargo library crate,
  native;
  manifest `crates/cageforge-windows/Cargo.toml:1-4` declares `[package]`,
  `name = "cageforge-windows"`,
  `version.workspace = true`;
  `[lib]` at lines 24-26 gives `src/lib.rs`;
  manifest read at `m62624/cageforge` commit `6428eac514e1`;
  accessed 2026-12-20.

### Serious alternatives after category screening

These new candidates fit the category for the Rust worker or the PowerShell 7 hook:
each is a Rust crate the program can depend on or a .NET class-library assembly
whose PowerShell 7 loadability is noted in its subsection.
Each has targeted source evidence in the report's targeted-evidence folder,
and the owner's 2026-12-21 worker-self-assignment constraint applied under
`Owner constraint: the worker holds its own job` records whether each remains;
its manifest evidence and recorded outcome are in its subsection under `New discovery candidates and screening ledger`.

- `a3s-sandbox`:
  Rust Cargo library crate (native).
- `active-rpc-process-tree`:
  Rust Cargo library crate (native).
- `adk-sandbox`:
  Rust Cargo library crate (native).
- `agent-supervisor`:
  Rust Cargo library crate (native).
- `aster-forge-process`:
  Rust Cargo library crate (native).
- `bonsai-windows-process`:
  Rust Cargo library crate (native).
- `cageforge`:
  Rust Cargo library crate (native).
- `cargo-gamma-process`:
  Rust Cargo library crates (native).
- `child-process-guard`:
  C# .NET library (`netstandard2.0`,
  `netstandard2.1`,
  `net10.0`).
- `child-tree`:
  Rust Cargo library crates (native).
- `cocoon-sandbox`:
  Rust Cargo library crate (`cocoon-platform`,
  native).
- `confinery-sandbox`:
  Rust Cargo library crate (native).
- `cosca`:
  Rust Cargo library crate (native).
- `crabpot-windows`:
  Rust Cargo library crate (native).
- `firehazard`:
  Rust Cargo library crate (native).
- `fs-processes`:
  C# .NET library (`net46`,
  `net47`,
  `netstandard2.0`).
- `job-limits`:
  Rust Cargo library crate (native).
- `job-list-dotnet`:
  C# .NET library (`netstandard2.0`).
- `jobobject-net`:
  C# .NET Framework 4.5 class library (PowerShell 7 loadability pending).
- `jobobject-sharp`:
  C# .NET library (`netstandard2.0`).
- `leptoskit_plugin_shell`:
  Rust Cargo library crate (native).
- `managed-sandbox`:
  C# .NET Framework 4.7.2 class library (PowerShell 7 loadability pending).
- `mcp-reaper-core`:
  Rust Cargo library crate (native).
- `memcordon-platform`:
  Rust Cargo library crates (native).
- `mxc-sdk process container`:
  Rust Cargo library crate (native).
- `nanosandbox`:
  Rust Cargo library crate (native).
- `ovid-native-process`:
  Rust Cargo library crate (native).
- `prick-exec`:
  Rust Cargo library crate (native).
- `process-tree-guard`:
  Rust Cargo library crate (native).
- `procstream`:
  Rust Cargo library crate (native).
- `restricted-process-net`:
  C# .NET library (`net8.0-windows`,
  `net10.0-windows`).
- `sandboxrs-windows`:
  Rust Cargo library crate (native).
- `shep-tree`:
  Rust Cargo library crate (native).
- `sunaba`:
  Rust Cargo library crate (native).
- `sysprims-timeout`:
  Rust Cargo library crate (native).
- `tauri-kit-sidecar`:
  Rust Cargo library crate (native).
- `tokio-process-tools`:
  Rust Cargo library crate (native).
- `verirun-platform`:
  Rust Cargo library crate (native).
- `warrantor`:
  Rust Cargo library crate (native).
- `weavatrix-lsp-client`:
  Rust Cargo library crate (native).
- `win-custody`:
  Rust Cargo library crate (native).
- `winbelt-core`:
  Rust Cargo library crate (native).
- `windows-job-api`:
  C# .NET library (`net10.0`).
- `windows-spawn`:
  Rust Cargo library crate (native).
- `with-limits`:
  Rust Cargo library crate (native).

### Category mismatches exited after category screening

Each candidate listed here exits on category mismatch at the 2026-12-20 category screening.
Its own manifest shows it is neither a Rust crate the program can depend on
nor a .NET assembly or PowerShell module a PowerShell 7 hook can load.
The manifest evidence is recorded in its subsection under
`New discovery candidates and screening ledger`.

- `go-bindings-win32`:
  Go module.
- `go-winjob`:
  Go module.
- `jobobject-wrapper`:
  C++/CLI .NET Framework 4.0 mixed-mode library.
- `lp-box`:
  C single-header library (no package manifest).
- `miniature`:
  Rust binary-only package (no library target).
- `opencode-job-shell`:
  C# .NET Framework 4.8 wrapper executable.
- `proc-safe`:
  Node.js/TypeScript package with a Rust N-API cdylib helper.
- `processconcierge`:
  Go module.
- `tg123-jobobject`:
  Go module.
- `vsoft-process`:
  Delphi 13 native package.
- `win-safesubprocess`:
  Python package.
- `wincage`:
  Python package with a C++20 helper executable.

### Newly discovered hits screened out

- `clopnaz/jobber`,
  `ForNeVeR/jobo`,
  `shayne/go-winpeg` and `pierrecoll/createjobobject`:
  source exists and calls job APIs,
  but no licence file or manifest licence was found,
  so H4 fails.
- `dsh-win-jobd`,
  `agtop` and `tcf`:
  source is inspectable and calls job APIs,
  but no licence file or manifest licence was found,
  so H4 fails.
- `aretw0/lifecycle`,
  `aretw0/procio`,
  `cuenv-services`,
  `tirith-core` and `wht_corulix_process_win32`:
  licence is `AGPL-3.0` or `AGPL-3.0-only`,
  which fails H4.
- `runmat-process-host`:
  the repository licence is Business Source License 1.1,
  which fails H4.
- `aphrody-proc`,
  `subc-jobobject`,
  `cellos-host-windows` and `bukowa/w32die`:
  required source was unavailable to the clone convention;
  `subc-jobobject` has no repository URL in its crates.io metadata,
  `aphrody-proc` is hosted at source.aphrody.app outside GitHub,
  `0ryant/CellOS` did not resolve at clone time,
  and `bukowa/w32die` did not resolve at clone time,
  so H4 source availability fails.
- `python_memory_limit`:
  licence `CC-BY-SA-4.0` fails H4.
- `swarmsandbox`:
  `swarmsandbox/jail_windows.py:9-18` is a placeholder and creates no job object,
  so H2 fails.
- `win-nice` and `process-governor`:
  they create job objects for resource limits without `KILL_ON_JOB_CLOSE`,
  so H2 and H1 fail.
- `jobexec`,
  `standby`,
  `jobrun`,
  `lipan-pty`,
  `conmux`,
  `simee`,
  `task-supervisor`,
  `confinery-core`,
  `testguard`,
  `cli-stream`,
  `running-process`,
  `winutil`,
  `rightkit` crate family,
  `tman`,
  `oxmgr`,
  `headroom`,
  `jobrun`,
  `goldshtn/jobrun`,
  `petrroll/jobexec`,
  `processmaster` and `runa`:
  they are standalone applications or CLIs,
  and exit on category mismatch;
  `standby`,
  `oxmgr` and `tman` do make job objects for their own app lifetime,
  but are not components for the accepted worker/hook design.
- `navigera`,
  `atrium`,
  `nbspec`,
  `electron-job-addon`,
  `agent-execution`,
  `stdiobus`,
  `claude-code-structured-concurrency`,
  `13upto200/zombie-killer-tray`,
  `13upto200/safe-start-for-codex`,
  `srelens`,
  `fastctx`,
  `hiroute`,
  `iokaio/airk`,
  `Cloudgeni-ai/opengeni`,
  `chicodev11/Monolab`,
  `higress-group/HiRoute`,
  `Devolutions/devolutions-gateway`,
  `Justar96/bake`,
  `aubepkg/aube`,
  `pixelash459/discord-audio-bridge`,
  `ainem-m/TotalSegmentatorWrapperForWin` and `AayushhMishraa/rewind`:
  they are applications,
  editor/agent components or internal platform components,
  and exit on category mismatch.
- `hcsshim` internal `jobobject`:
  a Go internal package that other modules cannot import,
  and not callable from the Rust worker or PowerShell hook without an extra Go process,
  so category fit fails.
- `proclease`,
  `terminator`,
  `process-guard-rs`,
  `windows-kill`,
  `androidforge-process`,
  `crosswin`,
  `rust-subprocess`,
  `libsmol-reaper`,
  `rskit`,
  `matrix-host`,
  `lean-rs-host`,
  `rivium`,
  `calcifer`,
  `winpty-rs`,
  `termtrace`,
  `symworx`,
  `supervisor-rs`,
  `horust`,
  `cw-supervise`,
  `fission-command-process`,
  `jig-owned-process`,
  `agent-run-supervisor`,
  `proc-guard`,
  `harper-process-guard`,
  `browserguard`,
  `with_drop`,
  `heimdall-process-hardening`,
  `LittleForker`,
  `Maki-Daisuke/resurrector`,
  `pie527645-cloud/child-proc-guard`,
  `procage`,
  `runbound`,
  `aetheria`,
  `beejmaxx-agent-supervisor`,
  `processmaster`,
  `win-supervisor`,
  `chebum-supervisor`,
  `Kikobeats/kill-process-group`,
  `KamelotWalker/quiet-kill-tree`,
  `happyx94/reap-tree`,
  `SHOTBOTik/win-proc-guard`,
  `Chokqu/trexec` and `zeta-process`:
  their Windows path has no job object with kill-on-close,
  or only kills by process group,
  PID,
  `TerminateProcess` or `taskkill`,
  so H1 or H2 fails.
- `crumbkit-process`,
  `qubit-command`,
  `tola-subprocess`,
  `offspring`,
  `omnia-sandbox`,
  `snp-proc`,
  `crowsi-process-adapter` and `sysprims-pty`:
  they delegate job ownership to `process-wrap`,
  `processkit` or `sysprims-timeout`;
  their own technology is a wrapper or consumer,
  not a separate job-object provider;
  `snp-proc` also records a job without `KILL_ON_JOB_CLOSE` for its hook children.
- `crabpot` and `adk-rust` are entered as serious alternatives in
  `New discovery candidates and screening ledger`;
  `pueue` and `kill_tree` remain exits from the earlier ledger.

### Registry query hits not entered

`wht_corulix_process_win32` and the unrelated results of the exploratory crates.io query
are not candidates;
`wht_corulix_process_win32` `1.0.0` reports `AGPL-3.0-only`,
which fails H4.
`shep-tree`,
`windows-spawn` and
`bonsai-windows-process`,
formerly listed as registry-only hits,
are entered as new candidates in `New discovery candidates and screening ledger`
after broad discovery.

## Owner constraint: the worker holds its own job

The owner chose on 2026-12-21
([decision record](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md):621-638,
section `The worker holds its own job on Windows`):
"The worker creates the job and assigns itself before starting children;
candidates that can only contain children they start exit."
The session's reading at decision lines 636-638 also rules out the PowerShell hook
making the job and the .NET libraries that route would load.
That choice is applied here as a hard constraint over every earlier finalist and every new finalist.
A finalist stays only when its own evidence shows a Rust program can create a
kill-on-close job and assign its own process to it before starting children.
Citations marked with a `.md:<lines>` name point to files in the
[targeted-evidence folder](tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.targeted-evidence)
for new finalists or the
[finalist-validation folder](tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation)
for earlier finalists;
decision line numbers point to the linked decision record.
No candidate is scored,
ranked or recommended here.

### Earlier finalists

- `PowerShell hook makes the job object`:
  exits under the decision,
  which requires the worker itself to create the job and assign itself and reads
  as ruling out the PowerShell hook making the job (decision lines 627-638).
- `windows-sys` `0.101.0`:
  remains.
  Its validation stand-in creates the job with kill-on-close,
  assigns itself with `GetCurrentProcess` and `AssignProcessToJobObject`,
  and only then starts children
  (`windows-sys.md:316-318,727`).
- `windows` `0.101.0`:
  remains.
  Its validation stand-in creates the job with kill-on-close,
  assigns itself with `GetCurrentProcess` and `AssignProcessToJobObject`,
  and only then starts children
  (`windows.md:356-360,700`).
- `win32job` `2.1.0`:
  remains.
  Its validation stand-in uses `Job::create_with_limit_info` with kill-on-close
  and `job.assign_current_process()` before starting children
  (`win32job.md:192-193,534-536`).
- `process-wrap` `11.1.0`:
  exits.
  It wraps a spawned `Command` and exposes no assign-current-process call;
  the worker must be a child of a supervisor or re-exec launcher
  (section `Screening: process-wrap`,
  lines 4364-4365;
  section `Targeted source evidence: process-wrap`,
  lines 5171-5177;
  `process-wrap.md:262-263` records the supervisor outside the job).
- `command-group` `5.0.1`:
  exits.
  It wraps a spawned `Command` and has no assign-current-process call;
  the validation needed a supervisor outside the job
  (section `Targeted source evidence: command-group`,
  line 5372;
  `command-group.md:876-878`).
- `processkit` `3.3.4`:
  exits.
  `adopt_external` refuses pid 0 and the caller's own pid,
  and its spawn wrapper needs a supervisor outside the job
  (section `Targeted source evidence: processkit`,
  lines 5507-5513;
  `processkit.md:876-880`).

### New finalists assessed

#### New finalists that remain

- `adk-sandbox` `3.0.0`:
  remains.
  `JobObject::new` sets kill-on-close and the public
  `JobObject::assign(&self, process: BorrowedHandle<'_>)` accepts any borrowed process handle;
  a caller can pass its own process handle obtained outside the crate (`adk-sandbox.md:359-365,427-438`).
- `cosca` `0.11.0`:
  remains.
  `Job::assign` takes any borrowed process handle and does not reject the current process;
  self-assignment is undocumented and needs the worker's own Win32 handle (`cosca.md:218-232`).
- `firehazard`:
  remains.
  The crate accepts `assign_process_to_job_object(&job, get_current_process())`
  and its job-object path can set kill-on-close and assign the caller before
  it spawns children (`firehazard.md:303-318,532`).
- `prick-exec` `2026.1213.0`:
  remains.
  The public `winjob::Job::create_kill_on_close` and unsafe public `Job::assign` accept a caller-supplied handle,
  so the worker can pass its own handle from its own Win32 call before starting children
  (`prick-exec.md:388-397,430-434`).
- `shep-tree` `0.25.2`:
  remains.
  The public `Job::create_kill_on_close` and `Job::assign(RawHandle)` accept any live process handle;
  the worker can supply its own handle from outside the
  crate before starting children (`shep-tree.md:447-469,858-864`).
- `winbelt-core` `0.4.0`:
  remains.
  `ProcessJob` sets kill-on-close and public `assign_pid` or `assign_raw_handle`
  can assign `std::process::id()` or the worker's own handle before spawning
  children (`winbelt-core.md:344-353,558-560,593`).
- `win-custody` `0.1.7`:
  remains.
  `JobLimits::kill_on_close(true)` sets kill-on-close and
  `Job::assign_current_process` assigns the caller itself before children start (`win-custody.md:211-252,362-364`).

#### New finalists that exit because they cannot assign their own process

- `a3s-sandbox` `0.3.0`:
  exits;
  it contains only the PowerShell child it starts and cannot contain the caller itself (`a3s-sandbox.md:678-679`).
- `active-rpc-process-tree`:
  exits;
  `Job::assign_and_resume` takes a `&Child`,
  creates a job for that one child,
  and cannot contain the calling worker
  (`active-rpc-process-tree.md:284-295`).
- `agent-supervisor`:
  exits;
  `adopt_process` rejects the current process id and there is no public
  assign-current-process method (`agent-supervisor.md:341-376`).
- `aster-forge-process`:
  exits;
  it can contain only children it starts itself
  (`aster-forge-process.md:403-405`).
- `bonsai-windows-process` `0.1.12`:
  exits;
  it contains only children it starts itself
  (`bonsai-windows-process.md:392-393`).
- `cageforge` `0.15.0`:
  exits;
  it can contain only a command it starts through `WindowsBackend::spawn` (`cageforge.md:448`).
- `cargo-gamma-process` `0.9.3`:
  exits;
  it can contain only children it starts through its own launch path
  and cannot adopt an already-running process
  (`cargo-gamma-process.md:398-401`).
- `child-tree` `0.2.5`:
  exits;
  no public method assigns the current process,
  and `Job::adopt` on the running caller fails its single-suspended-thread and resume contract
  (`child-tree.md:330-338`).
- `cocoon-sandbox`:
  exits;
  its public API spawns one child and never assigns the caller
  (`cocoon-sandbox.md:202-222`).
- `confinery-sandbox` `0.1.1`:
  exits;
  it contains only children it starts through `Command::spawn`
  (`confinery-sandbox.md:425-428`).
- `crabpot-windows` `0.11.0`:
  exits;
  the job module is crate-private,
  there is no public job API,
  and `Job::assign` is called only for children the sandbox starts
  (`crabpot-windows.md:274-275,747-753`).
- `job-limits` `0.1.0`:
  exits;
  it can contain only children it starts,
  never the caller itself
  (`job-limits.md:514-515`).
- `leptoskit_plugin_shell`:
  exits;
  it can contain only children it starts,
  not the caller itself
  (`leptoskit-plugin-shell.md:486-489`).
- `mcp-reaper-core`:
  exits;
  it has no self-assignment path and contains only children it starts
  through `CreateProcessW` (`mcp-reaper-core.md:302-315`).
- `memcordon-platform` `0.5.8-rc.31`:
  exits;
  its private job contains only a child it starts and exposes no
  assign-current-process path (`memcordon-platform.md:526-529`).
- `mxc-sdk` `1.3.0`:
  exits;
  it can contain only children it starts and no public API assigns the current process (`mxc-sdk.md:383-394`).
- `nanosandbox` `0.4.0`:
  exits;
  it can contain only a child it starts and cannot enroll the caller
  (`nanosandbox.md:418-434`).
- `ovid-native-process`:
  exits;
  it contains only children it starts and has no assign-current-process path (`ovid-native-process.md:258-272`).
- `process-tree-guard`:
  exits;
  it contains only children it creates
  (`process-tree-guard.md:324-326`).
- `procstream` `0.9.0`:
  exits;
  it can contain only a child it starts through `CommandJobExt::spawn_job` (`procstream.md:223-232`).
- `sandboxrs-windows` `0.1.1`:
  exits;
  it contains only children it spawns,
  has no assign-current-process call and exposes no public job handle
  (`sandboxrs-windows.md:719-724,790-795`).
- `sunaba` `0.1.2`:
  exits;
  it has no method that assigns the current process and can only
  sandbox children the worker starts (`sunaba.md:436-457`).
- `sysprims-timeout` `0.7.0`:
  exits;
  no public API puts the caller's own process into the job and it contains only children it starts or adopts
  (`sysprims-timeout.md:398-414`).
- `tauri-kit-sidecar`:
  exits;
  no public API accepts the current process and the job contains only a
  child it spawns (`tauri-kit-sidecar.md:274-281`).
- `tokio-process-tools`:
  exits;
  it can contain only children it starts,
  not the caller itself
  (`tokio-process-tools.md:288-315`).
- `verirun-platform` `0.4.0`:
  exits;
  `ProcessGroup::attach` takes a `&Child` and can contain only child processes the caller has already spawned
  (`verirun-platform.md:391-406`).
- `warrantor` `1.0.0`:
  exits;
  there is no public `assign_current_process` or public `assign` API,
  and it cannot put the calling process itself in the job
  (`warrantor.md:455-468`).
- `weavatrix-lsp-client`:
  exits;
  it contains only children it starts and its job is private
  (`weavatrix-lsp-client.md:428-430`).
- `windows-spawn` `0.1.0`:
  exits;
  the published API cannot assign the caller itself,
  has no public constructor for the caller's own process handle,
  and contains only children it starts (`windows-spawn.md:355-360`).
- `with-limits` `0.2.0`:
  exits;
  the job object is not exposed in the library API and the worker itself
  cannot call the crate to put its own process into a job
  (`with-limits.md:383-384,826-828`).

#### New finalists that exit as .NET libraries

The decision reads the worker-self-assignment choice as ruling out the
PowerShell hook making the job and the .NET libraries that route would load
(decision lines 627-638).
Every .NET library finalist exits under that decision.

- `child-process-guard` `1.5.0`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library
  whose public surface can contain only children it starts
  (`child-process-guard.md:399-407`).
- `fs-processes`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library with no current-process helper and no `AssignCurrentProcess` method
  (`fs-processes.md:452-456`).
- `job-list-dotnet`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library
  that can contain only a child process the caller starts
  (`job-list-dotnet.md:318-324`).
- `jobobject-net`:
  exits under decision lines 627-638;
  its evidence records a C# .NET Framework class library (`jobobject-net.md:332-339`).
- `jobobject-sharp` `1.1.0`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library
  (`jobobject-sharp.md:290-304`).
- `managed-sandbox`:
  exits under decision lines 627-638;
  its evidence records a C# .NET Framework class library with no current-process helper and no self-assignment method
  (`managed-sandbox.md:393-398`).
- `restricted-process-net` `2.0.0`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library
  that can contain only children it starts
  (`restricted-process-net.md:359-362`).
- `windows-job-api` `7.1.0`:
  exits under decision lines 627-638;
  its evidence records a C# .NET library
  (`windows-job-api.md:274-291`).

## Finalists that remain

Every finalist in this section finished finalist validation.
Each finalist's validation record is in the
[finalist-validation folder](tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation),
and its outcome against the skill's failing-suite rule is recorded in section `Finalist validation outcomes`.

- `windows-sys` `0.101.0`:
  validated in a Windows guest;
  its stand-in creates the job with kill-on-close,
  assigns itself with `GetCurrentProcess` and `AssignProcessToJobObject`,
  and starts children afterward
  (`windows-sys.md:314-319,715-766,900-916`).
- `windows` `0.101.0`:
  validated in a Windows guest;
  its stand-in creates the job with kill-on-close,
  assigns itself with `GetCurrentProcess` and `AssignProcessToJobObject`,
  and starts children afterward
  (`windows.md:694-708,741-900`).
- `win32job` `2.1.0`:
  validated in a Windows guest;
  its stand-in creates the job with kill-on-close
  and calls `assign_current_process()` before starting children
  (`win32job.md:531-553,582-603,954-959`).
- `adk-sandbox` `3.0.0`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job and assigns its own process through the public `JobObject::assign`
  (`adk-sandbox.md:1023-1049,1081-1216`).
- `cosca` `0.11.0`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job and assigns its own process through `cosca::Job::assign`
  (`cosca.md:576-594,628-785`).
- `firehazard` `0.0.0-2022-09-10`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job and assigns its own process through `firehazard`
  (`firehazard.md:784-817,865-1016`).
- `prick-exec` `2026.1213.0`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job through `winjob::Job` and assigns its own process before children
  (`prick-exec.md:525-554,572-583,928-940`).
- `shep-tree` `0.25.2`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job and assigns its own process through `Job::assign`
  (`shep-tree.md:670-707,709-727,832-842`).
- `winbelt-core` `0.4.0`:
  validated in a Windows guest;
  its stand-in creates a kill-on-close job and assigns its own process with `assign_pid(std::process::id())`
  (`winbelt-core.md:705-730,766-983`).
- `win-custody` `0.1.7`:
  validated in a Windows guest;
  its stand-in calls `Job::create`,
  `JobLimits::kill_on_close(true)`,
  and `Job::assign_current_process` before children
  (`win-custody.md:610-695,724-992`).

## Finalist validation outcomes

Each finalist's validation record was checked against the skill's rule in section `Finalist validation`:
a failing relevant suite rejects a candidate,
unless the failing path is proven outside every claimed and consumed surface.
Every finalist remains validated;
every failure named in this section is diagnosed in the validation record,
as outside the claimed or consumed job-object surface.

- `windows-sys` `0.101.0`:
  validated,
  no rejection.
  Upstream `test_sys`,
  package test,
  checks,
  clippy,
  docs,
  no-default-features,
  MSRV and package-scoped format passed
  (`windows-sys.md:424-489`).
  The whole-workspace format check failed with OS error 206,
  the Windows path-length limit,
  while package-scoped format passed and formatting cannot affect JobObjects behavior
  (`windows-sys.md:490-493,979-988`).
  The consumer boundary had no survivor in any of its twelve runs
  (`windows-sys.md:715-766,768-916`).
- `windows` `0.101.0`:
  validated,
  no rejection.
  The consumed job-object feature build,
  clippy,
  doc,
  no-default-features,
  MSRV and package-scoped format checks passed,
  and the consumer boundary had no survivor
  (`windows.md:609-650,741-900`).
  Five `test_windows` targets failed:
  `arrays`,
  `deprecated`,
  `link`,
  `params` and `win32`,
  each diagnosed by source or import inspection as a guest-environment gap outside `Win32::System::JobObjects`,
  and workspace-wide format failed on the Windows path-length limit while package format passed
  (`windows.md:575-690,954-955`).
- `win32job` `2.1.0`:
  validated,
  no rejection.
  `cargo test` passed on the published crate and tag checkout,
  with eleven unit tests and four doctests passing in each
  (`win32job.md:449-501`).
  The consumer boundary had no process outlive any of nine endings
  (`win32job.md:582-603,954-976`).
  Every recorded failure was in the host or harness,
  not in the candidate or consumer boundary
  (`win32job.md:981-1009`).
- `adk-sandbox` `3.0.0`:
  validated,
  no rejection.
  The `process-tree` build,
  `process_tree_tests`,
  clippy,
  format and the remaining targets passed,
  and the consumer boundary had no survivor in twelve endings
  (`adk-sandbox.md:686-781,1081-1216`).
  The optional restricted-token enforcer failures return at `src/sandbox/windows.rs:1513`
  while building a restricted token because the guest runs as SYSTEM with no logon SID,
  before creating or assigning any job object;
  the direct JobObject suite,
  the `adk-tool` Windows job consumer tests and the consumer boundary passed,
  so that path is outside the consumed surface
  (`adk-sandbox.md:783-800,1266-1273`).
  One library test failed because the guest has no `python3`,
  and the rerun skipped only that test
  (`adk-sandbox.md:732-752,1259-1265`).
- `cosca` `0.11.0`:
  validated,
  no rejection.
  The Windows x64 build,
  default nextest run,
  feature runs,
  doctests,
  docs,
  clippy and format passed after setting the guest's long-path flag,
  running the interactive WM_CLOSE suite in console session 1 and setting the harness error mode
  (`cosca.md:362-480,874-894`).
  The consumer boundary had no survivor in any of twelve runs
  (`cosca.md:576-594,628-785`).
  All failures were host,
  harness or guest setup failures,
  not candidate failures
  (`cosca.md:790-910`).
- `firehazard` `0.0.0-2022-09-10`:
  validated,
  no rejection.
  The library unit tests and no-default-features library checks passed,
  and the consumer boundary had no survivor in twelve endings
  (`firehazard.md:638-646,708-720,865-1016`).
  The ten doc-test failures are desktop and window-station tests under the non-interactive SYSTEM session;
  the no-default-features example failures are examples using std-only functions;
  the `max_sandbox` example panics before calling job creation;
  and the i686 example overflow is outside the required Windows x64 platform
  (`firehazard.md:630-637,645-668,1082-1112`).
  No tracked worker tree survived any ending
  (`firehazard.md:1012-1015,1119-1121`).
- `prick-exec` `2026.1213.0`:
  validated,
  no rejection.
  The workspace nextest run passed 866 tests with one skipped after restoring export-ignored tag paths,
  the ignored system-proxy test passed separately,
  clippy and format passed,
  and the published crate tests passed
  (`prick-exec.md:432-468`).
  The first four `prick-api::contract` failures came from paths omitted by the tag archive's export-ignore,
  and restoring them with no source change made the run pass
  (`prick-exec.md:345-356`).
  The consumer boundary had no survivor in nine matrix runs and an extra close check
  (`prick-exec.md:572-583,928-940`).
- `shep-tree` `0.25.2`:
  validated,
  no rejection.
  Published-crate and tag tests,
  doctests,
  no-default-features,
  nextest on stable and 1.88,
  clippy,
  format and windows-gnu checks passed,
  and the consumer boundary had no survivor in nine runs
  (`shep-tree.md:413-500,709-727,832-842`).
  The upstream default-job test leaves a `ping` grandchild alive and nextest marks it leaky,
  which the harness cleaned up;
  it is not the kill-on-close path
  (`shep-tree.md:491-500`).
  All run failures were harness or host failures
  (`shep-tree.md:862-927`).
- `winbelt-core` `0.4.0`:
  validated,
  no rejection.
  All four default Windows CI commands passed and the consumer boundary had no survivor in any clean ending
  (`winbelt-core.md:562-646,766-983`).
  No failure was observed in candidate checks or clean consumer runs;
  every failure was in the host or harness
  (`winbelt-core.md:989-1046`).
- `win-custody` `0.1.7`:
  validated,
  no rejection.
  All other CI checks passed,
  the job-object and launch tests passed,
  and the consumer boundary had no worker-tree survivor in nine endings
  (`win-custody.md:646-695,724-992`).
  `cargo test --all-targets` failed two tests in `src/security.rs`:
  one about a privilege staying enabled until its guard drops and one about an SDDL ACL round trip.
  Both fail because the guest runs as `nt authority\system`,
  which has a logon SID and privilege state different from an interactive user;
  both are in the security module,
  not in `src/job.rs` or the job-object launch tests,
  and they are outside the consumed job-object surface
  (`win-custody.md:526-549,612-677`).

## Screening gates

Screening facts come from crates.io metadata,
GitHub repository metadata,
repository manifests,
licence files,
and the cited source;
no candidate code was executed.

These screening outcomes predate the owner's 2026-12-21 worker-self-assignment constraint;
any finalist that exits under `Owner constraint: the worker holds its own job` is no longer a finalist
regardless of its screening outcome.

### Screening: PowerShell hook makes the job object

- Category fit:
  pass.
  The candidate is the hook's own Win32 job-object code,
  the approach the design names first.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass at screening on Windows API documented behaviour,
  with the prototype's Enter-handler evidence.
  Pending guest validation of empty Enter,
  Ctrl+C,
  new prompt and host kill.
- H2 one job object ending its processes when closed:
  pass at screening.
  The prototype set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  and closed the handle at complete Enter.
- H3 no process number stored,
  no job-control change,
  no inter-prompt process:
  pass at screening.
  The prototype stored no process number for ending;
  it closed the job handle.
  Its process listing used `Get-CimInstance` only as a test observation.
- H4 license,
  inspectability and provenance:
  pass.
  The code is project-owned,
  the repository is `LGPL-3.0-or-later`,
  and the source is the record in this repository.
- H5 fits the accepted design:
  pending targeted evidence.
  The prototype used one session worker and no pipe;
  the accepted design needs one worker per prompt and a pipe.
  The hook code can be shipped by `async-prompt init powershell`.
- High-trust inspectability:
  pass.
  The C# declarations and PowerShell handler are readable in the prototype record.
- Required platform:
  pass.
  The prototype ran on Windows Server 2025 x64 with `pwsh` 7.7.1.
- Reproducible validation path:
  pass at screening.
  A Windows guest under `mvm` is the validation path already used by the prototype.

### Screening: windows-sys

- Category fit:
  pass.
  `windows-sys` exposes `Win32::System::JobObjects` generated FFI declarations.
- H1 and H2:
  pass at screening on API availability;
  pending targeted evidence in section `Targeted source evidence: windows-sys`.
- H3:
  pass at screening.
  The program can create and assign itself without a stored process number.
- H4:
  pass.
  Manifest licence `MIT OR Apache-2.0`,
  source at tag `101`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
- H5:
  pending targeted evidence.
  The program must create the job,
  assign itself before spawning children,
  and watch the design's pipe.
- High-trust inspectability:
  pass.
  Raw generated declarations are public source and unsafe calls are explicit.
- Required platform:
  pass.
  Windows x86-64 is a supported target and CI runs windows x86-64.
- Reproducible validation path:
  pass at screening.
  The crate builds from source with the repository toolchain;
  no validation ran yet.

### Screening: windows

- Category fit:
  pass.
  `windows` exposes the same `Win32::System::JobObjects` API as typed wrappers.
- H1 to H5:
  pass at screening subject to targeted evidence in section `Targeted source evidence: windows`.
- H4:
  pass.
  Manifest licence `MIT OR Apache-2.0`,
  source at tag `101`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
- High-trust inspectability:
  pass.
  Generated wrappers are public source.
- Required platform:
  pass.
  Windows x86-64 is a supported target and CI runs windows x86-64.
- Reproducible validation path:
  pass at screening.
  The crate builds from source with the repository toolchain;
  no validation ran yet.

### Screening: win32job

- Category fit:
  pass.
  `win32job` is a safe API for Windows job objects.
- H1 and H2:
  pass at screening on API availability;
  pending targeted evidence in section `Targeted source evidence: win32job`.
- H3:
  pass at screening.
  `assign_current_process` avoids a stored process number.
- H4:
  pass.
  Manifest licence `MIT OR Apache-2.0`,
  source at tag `v2.1.0`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
- H5:
  pending targeted evidence.
  The program assigns itself and watches the pipe.
- High-trust inspectability:
  pass.
  The crate source is small and public.
- Required platform:
  pass.
  Its CI runs `cargo test` on `windows-latest`.
- Reproducible validation path:
  pass at screening.
  Source has unit tests and a Windows CI workflow;
  no validation ran yet.

### Screening: process-wrap

- Category fit:
  pass.
  `process-wrap` has a `JobObject` wrapper for `Command`.
- H1 and H2:
  pass at screening on API availability;
  pending targeted evidence in section `Targeted source evidence: process-wrap`.
  `KillOnDrop` must be registered with `JobObject` to set kill-on-close.
- H3:
  pass at screening.
  The wrapped child's handle is held by the wrapper;
  no process number is stored by the shell.
- H4:
  pass.
  Manifest licence `Apache-2.0 OR MIT`,
  source at tag `v11.1.0`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
- H5:
  open preference.
  `JobObject` wraps a spawned `Command` and exposes no assign-current-process call;
  the worker must be a child of a supervisor or re-exec launcher.
- High-trust inspectability:
  pass.
  Source is public and includes explicit Windows job code and tests.
- Required platform:
  pass.
  CI runs Windows with `std` and `tokio1` feature matrices;
  source pins `windows` `0.101`.
- Reproducible validation path:
  pass at screening.
  Source has Windows tests and CI;
  no validation ran yet.

### Screening: command-group

- Category fit:
  pass.
  On Windows `command-group` spawns a command in a job object.
- H1 and H2:
  pass at screening on API availability;
  pending targeted evidence in section `Targeted source evidence: command-group`.
  `kill_on_drop(true)` must be set to enable kill-on-close.
- H3:
  pass at screening,
  subject to the same supervisor-process limitation as `process-wrap`.
- H4:
  pass.
  Manifest licence `Apache-2.0 OR MIT`,
  source at tag `v5.0.1`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
  `COPYRIGHT` says the job methods came from watchexec under Apache-2.0 only.
- H5:
  open preference.
  It wraps a spawned `Command` and has no assign-current-process call.
- High-trust inspectability:
  pass.
  Source is public.
- Required platform:
  pass.
  Windows code exists with Windows tests;
  default branch last pushed 2024-04-21 and CI status is historical.
- Reproducible validation path:
  pass at screening.
  Source has Windows tests;
  no validation ran yet.

### Screening: processkit

- Category fit:
  pass.
  On Windows `processkit` contains its child process in a job object with kill-on-close.
- H1 and H2:
  pass at screening on API availability;
  pending targeted evidence in section `Targeted source evidence: processkit`.
- H3:
  pass at screening,
  subject to the same supervisor-process limitation;
  its `adopt_external` refuses the caller's own process.
- H4:
  pass.
  Manifest licence `MIT`,
  source at tag `v3.3.4`,
  crates.io checksum recorded,
  no prebuilt artifact needed.
- H5:
  open preference.
  It requires a tokio runtime and wraps spawned children;
  it has no way to adopt the current process.
- High-trust inspectability:
  pass.
  Source is public.
- Required platform:
  pass.
  CI tests `windows-latest` and `windows-11-arm` with nextest,
  including ignored real-subprocess tests.
- Reproducible validation path:
  pass at screening.
  Source has Windows tests,
  fuzz targets and mutation workflows;
  no validation ran yet.

### Screening: kill_tree

- Category fit:
  fails.
  The crates.io description and source are about terminating a process tree,
  not owning or creating a Windows job object.
- H1 and H2:
  fail.
  `kill_tree` opens process handles and calls `TerminateProcess`
  on processes found in a `CreateToolhelp32Snapshot` process table,
  and only when a caller runs its kill function.
  It cannot end a tree when the PowerShell host exits or is killed,
  and it does not keep a job object that closes with the host.
- H4:
  pass in isolation.
  Manifest licence `MIT`,
  source at tag `v0.2.4`,
  crates.io checksum recorded.
- Outcome:
  exits before finalist validation on hard constraints H1 and H2.

## Pinned releases and source records

External sources are cited by upstream repository path,
tag and commit.
The clones were made under the run's scratch folder with `gh repo clone ... -- --depth 1`
and expire;
the upstream URL and commit identify every citation.
No scratch path is cited as evidence.

- `windows-rs` at tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  commit date 2026-11-30T12:02:41-06:00.
  `windows-sys` `0.101.0` crates.io checksum `eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c`.
  `windows` `0.101.0` crates.io checksum `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`.
  `crates/libs/sys/Cargo.toml` SHA-256 `af1a83e3416afea07073415873978a017971210fd58fae30efdf926c37399a20`.
  `crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs` SHA-256
  `3452e3582a603ed910b54a0050bb54faa18e5c24f196ed6c9663028c590108cf`.
  `crates/libs/windows/Cargo.toml` SHA-256 `ffc49e22647de4cd097b04de1e0893112e3b9106909f2b850c58594c8806499c`.
  `crates/libs/windows/src/Windows/Win32/System/JobObjects/mod.rs` SHA-256
  `be152200fe6cf61009546c79468731587ddde4169bd003d29ecdeace78cb27f0`.
- `win32job-rs` at tag `v2.1.0`,
  commit `9c980106cf7ac69cd471539300c21aca67c2e066`,
  commit date 2026-11-10T20:34:52+02:00.
  Crates.io checksum `21b25acac91041257d64f5625690b626133e0ca9e4e17814552b5803b1a82f7c`.
  `Cargo.toml` SHA-256 `03f530be6d2e280192d7e01b72f6f3264eba32ca7d8e5d75c39d95bd73201f17`.
  `src/job.rs` SHA-256 `5f4e7119701f33a724d631c7ce9cd68c1713fa3952170ddeed473c643b347e97`.
  `src/limits.rs` SHA-256 `00cfda289437cbccbe6ef26fd5e501bb23aa5f13f96b4c85b694f2a503303ee5`.
- `process-wrap` at tag `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`,
  commit date 2026-12-09T03:31:19Z.
  Crates.io checksum `4a09c5e166b18572c1a5a18ba88b6626bb6c869fb63f1f20da7246b173e9e140`.
  `Cargo.toml` SHA-256 `11420e756876334c722daad386f983c56b304968141d1bf44aa55436dfc8eb6d`.
  `src/windows.rs` SHA-256 `8f62ad836938293b7f707e737750fa914a5587849583d2aaf53e5705df3b8476`.
  `src/std/job_object.rs` SHA-256 `08a295b8e193cf8ab9781c3e876438e1961d590c1ac69495549e97fc2b21d8f9`.
  `src/tokio/job_object.rs` SHA-256 `7b4672ff63b2330982d0f9a4eedf773bf206e575de7ab884849799e8c4bf56d0`.
  `src/windows_resume.rs` SHA-256 `4c7e20d6eba812fb11d0f4597e7281cdde84ca26dc19e85dc664e43e9c5df672`.
- `watchexec` at commit `779c9f694c52ebeb2dd3b491283e5b916ce6a8fe`,
  commit date 2026-12-15T20:03:36+13:00.
- `command-group` at tag `v5.0.1`,
  commit `790d818d67ef091166bada894e1694cb543792bb`,
  commit date 2023-11-18T21:46:34+13:00.
  Crates.io checksum `a68fa787550392a9d58f44c21a3022cfb3ea3e2458b7f85d3b399d0ceeccf409`.
  Default-branch head observed at clone time was commit `bf3f6c94a84f7f5892e640d95339317c9268962d`,
  dated 2024-04-22T11:00:44+12:00.
- `ProcessKit-rs` at tag `v3.3.4`,
  commit `ba1a6fe77cedad7e1ceeb9f30b158c94b5dc1bb6`,
  commit date 2026-08-22T10:52:18Z.
  Crates.io checksum `1549b59abbe4fc78aa39860e36c81da89262c1278679b8f7299ef4ad7668c004`.
- `kill-tree` at tag `v0.2.4`,
  commit `f907de42b022700ba5fb311751f6a2ab6320aedc`,
  commit date 2024-02-13T08:36:52+09:00.
  Crates.io checksum `f3879339076ac4da142cc852d91693462927cbc99773b5ea422e4834e68c4ff2`.

## Targeted source evidence: the PowerShell hook makes the job object

- Candidate and version:
  project-owned PowerShell hook making the Win32 job object through `Add-Type`,
  prototype at repository commit `377ed4087cf25b80e7687f2ce26a4dc34c556891` and earlier prototype record in
  [`repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md).
- Claim and decision relevance:
  the Hook can create,
  configure and close the job itself with no added Rust dependency,
  so the program needs no Windows job code.
  This decides C1 to C6 and hard constraints H1 to H5.
- Primary URL and section:
  the prototype record in this repository,
  sections `Ending the worker tree from the Enter handler`,
  `Prototype code` and `Limits`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```powershell
# doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:1518-1557
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
private static extern IntPtr CreateJobObject(IntPtr lpJobAttributes, string lpName);

[DllImport("kernel32.dll", SetLastError = true)]
private static extern bool SetInformationJobObject(IntPtr hJob, int infoClass,
    ref JOBOBJECT_EXTENDED_LIMIT_INFORMATION lpJobObjectInfo, uint cbJobObjectInfoLength);

[DllImport("kernel32.dll", SetLastError = true)]
private static extern bool AssignProcessToJobObject(IntPtr hJob, IntPtr hProcess);

[DllImport("kernel32.dll", SetLastError = true)]
private static extern bool TerminateJobObject(IntPtr hJob, uint uExitCode);

[DllImport("kernel32.dll", SetLastError = true)]
private static extern bool CloseHandle(IntPtr hObject);

public static IntPtr CreateKillOnClose()
{
    IntPtr job = CreateJobObject(IntPtr.Zero, null);
    if (job == IntPtr.Zero) throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
    var info = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION();
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if (!SetInformationJobObject(job, JobObjectExtendedLimitInformation, ref info,
        (uint)Marshal.SizeOf(typeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION))))
    {
        int err = Marshal.GetLastWin32Error();
        CloseHandle(job);
        throw new System.ComponentModel.Win32Exception(err);
    }
    return job;
}
```

```powershell
# doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:1594-1596
$assigned = [PrototypeJob]::Assign($global:ProtoJob, $global:ProtoWorkerProc.Handle)
Write-PrototypeLog "job-assigned result=$assigned pid=$($global:ProtoWorkerProc.Id)"
```

```powershell
# doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:1688-1692
$term = [PrototypeJob]::Terminate($global:ProtoJob)
$close = [PrototypeJob]::Close($global:ProtoJob)
$global:ProtoJobActive = $false
Write-PrototypeLog "job-terminate result=$term close=$close"
```

- What it needs from the shell hook:
  the hook defines the C# types through `Add-Type` once at profile load,
  creates a job with `CreateJobObject`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject` with `JobObjectExtendedLimitInformation`,
  starts the worker as a .NET `Process`,
  and assigns `$proc.Handle` immediately after `Start`.
  At prompt end it calls `TerminateJobObject` and `CloseHandle`.
  For one worker per prompt it must create a job per prompt and close the old job in every prompt-ending path,
  including an incomplete Enter,
  empty Enter,
  Ctrl+C at the prompt and a new prompt after no command.
  The prototype closed at complete Enter only;
  its Ctrl+C case left the single worker painting the new prompt
  (`...:164-166`).
- What it needs from the program:
  nothing for job mechanics.
  The worker only has to run as a .NET `Process` with its standard output read on Windows,
  and checked at start is unnecessary unless the hook closes the start-to-assignment race.
- How worker and descendants join:
  the worker is assigned to the job after `Start`;
  by documented Windows behaviour,
  any child it creates with `CreateProcess` joins the job unless a breakaway limit is set.
  `git` and its children inherit the job.
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is set with no breakaway flags.
  The prototype's own limits say a child created before the assignment would escape
  (`...:158-161`).
  Closing the start-to-assignment race would need a suspended start through P/Invoke
  or creation-time job enrollment,
  neither of which the prototype used.
- When PowerShell exits or is killed:
  the job handle is held by the PowerShell process and created without inheritance.
  When PowerShell exits or is killed,
  the kernel closes its handle;
  with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set,
  closing the last job object handle terminates all processes in the job and its child jobs
  (Microsoft Learn `Job Objects`,
  `Managing Job Objects`).
  The prototype did not test host exit or host kill;
  this rests on the documented close-last-handle behaviour and is open to guest validation.
  If the host is killed before `AssignProcessToJobObject` completes,
  the worker is outside the job,
  the start-to-assignment race the prototype already records.
- License,
  provenance and maintenance:
  project-owned code under `LGPL-3.0-or-later`.
  Provenance is the prototype record in this repository.
  No upstream dependency or release cadence.
  Maintenance is the project's own.
  The C# declarations duplicate Win32 structure layouts in the PowerShell profile,
  and `Add-Type` recompiles them on profile load;
  startup cost is not measured in this report.
- Source size and dependency shape:
  the prototype's C# job class is lines 1471-1564 of the record,
  and the Enter handler is lines 1663-1710;
  it adds no runtime crate dependency.
  It uses one native API boundary in PowerShell.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the per-prompt job lifecycle,
  the Ctrl+C and new-prompt paths,
  the host kill test and the start-to-assignment race listed as validation items.

## Targeted source evidence: windows-sys

- Candidate and version:
  `windows-sys` `0.101.0` at `windows-rs` tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  crates.io checksum `eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c`.
- Claim and decision relevance:
  the program can create the job,
  set kill-on-close,
  assign itself through `GetCurrentProcess` and `AssignProcessToJobObject`,
  and call `TerminateJobObject` or close the handle,
  with raw Win32 FFI declarations and no PowerShell job code.
  This decides C1 to C6 and H1 to H5.
- Primary URL and section:
  `https://github.com/microsoft/windows-rs/tree/101/crates/libs/sys/src/Windows/Win32/System/JobObjects`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// windows-rs@101:crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:2-11
windows_link::link!("kernel32.dll" "system" fn AssignProcessToJobObject(hjob : super::super::Foundation::HANDLE, hprocess : super::super::Foundation::HANDLE) -> windows_sys::core::BOOL);
windows_link::link!("kernel32.dll" "system" fn CreateJobObjectA(lpjobattributes : *const super::super::Security::SECURITY_ATTRIBUTES, lpname : windows_sys::core::PCSTR) -> super::super::Foundation::HANDLE);
windows_link::link!("kernel32.dll" "system" fn CreateJobObjectW(lpjobattributes : *const super::super::Security::SECURITY_ATTRIBUTES, lpname : windows_sys::core::PCWSTR) -> super::super::Foundation::HANDLE);
windows_link::link!("kernel32.dll" "system" fn SetInformationJobObject(hjob : super::super::Foundation::HANDLE, jobobjectinformationclass : JOBOBJECTINFOCLASS, lpjobobjectinformation : *const core::ffi::c_void, cbjobobjectinformationlength : u32) -> windows_sys::core::BOOL);
windows_link::link!("kernel32.dll" "system" fn TerminateJobObject(hjob : super::super::Foundation::HANDLE, uexitcode : u32) -> windows_sys::core::BOOL);
```

```rust
// windows-rs@101:crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:430-434,496
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: JOB_OBJECT_LIMIT = 8192;
pub const JobObjectExtendedLimitInformation: JOBOBJECTINFOCLASS = 9;
```

```rust
// windows-rs@101:crates/libs/sys/src/Windows/Win32/System/Threading/mod.rs:164
windows_link::link!("kernel32.dll" "system" fn GetCurrentProcess() -> super::super::Foundation::HANDLE);
```

- What it needs from the shell hook:
  the hook starts the worker as a .NET `Process` and reads its standard output,
  as the design says.
  For the design's pipe,
  the hook must create or hold a pipe whose closure the program sees,
  and close it when the prompt ends or the shell exits.
  The prototype's hook used no pipe,
  so this part is new work in the PowerShell hook for every program-made candidate.
- What it needs from the program:
  the program creates the job at worker startup,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` with `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
  calls `AssignProcessToJobObject` with `GetCurrentProcess`
  before starting any child,
  keeps the job handle open,
  and watches the shell pipe.
  On pipe close it either exits,
  letting the last handle close and kill the job,
  or calls `TerminateJobObject` and then exits.
  It must check the `BOOL` returns and call `GetLastError` immediately.
  It needs the `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading` features:
  `CreateJobObjectW` is gated on `Win32_Foundation` and `Win32_Security`
  (`crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:5-6`),
  and `GetCurrentProcess` is in `Win32_System_Threading`
  (`crates/libs/sys/Cargo.toml:82,134,213,247`).
- How worker and descendants join:
  `AssignProcessToJobObject` assigns the running worker through its current-process
  pseudo-handle before children exist;
  children created with `CreateProcess` inherit the job by default.
  If the worker is already in an outer job,
  Windows 8 and later create a nested job when the new job is empty
  (Microsoft Learn `AssignProcessToJobObject`,
  `Remarks`;
  `Nested Jobs`).
  The raw API can set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` by writing the
  `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` layout at `crates/libs/sys/.../JobObjects/mod.rs:63,128`.
  No breakaway flags are set.
- When PowerShell exits or is killed:
  the shell closes its pipe handle when it exits or is killed.
  The worker must see that close.
  If the worker itself is killed abruptly,
  the kernel closes its job handle;
  with kill-on-close set,
  the job ends all remaining processes,
  including `git` and its children.
  The job handle is created with NULL attributes and is not inheritable.
  This rests on documented handle-close and pipe-EOF behaviour;
  no runtime test ran.
- License,
  provenance and maintenance:
  manifest `license = "MIT OR Apache-2.0"`
  (`crates/libs/sys/Cargo.toml:6`);
  `license-mit` and `license-apache-2.0` are in the crate folder.
  Provenance:
  source is generated Win32 declarations in the public repository tag `101`,
  matching crates.io `0.101.0` checksum;
  generation is checked by `.github/workflows/gen.yml`,
  whose `win32` job regenerates from Windows metadata and checks no diff.
  Release `101` was published 2026-11-30 or 2026-11-30T18:12:42Z on GitHub.
  Repository metadata:
  not archived,
  default branch `master`,
  pushed 2026-12-21T00:11:44Z,
  13,085 stars,
  30 open issues.
  GitHub issue and pull-request sample for the last 12 months shows recent pull requests by `kennykerr` merged same day
  (`microsoft/windows-rs` PR 5612 merged 2026-12-15),
  with the most recent open issue 5622 created 2026-12-20;
  Microsoft is the only maintainer organisation in the sample.
- Tests and CI:
  `.github/workflows/test.yml` runs `cargo test --all` on `x86_64-pc-windows-msvc`,
  `i686-pc-windows-msvc` and `aarch64-pc-windows-msvc`.
  The `test_sys` crate has layout,
  union,
  literal and calling-convention tests
  (`crates/tests/libs/sys/tests`).
  A search for `JobObjects` in `crates/tests` found no job-object test;
  the generated declarations have no job-object runtime test in this repository.
  No fuzz or mutation target was found for the job API.
- Source size and dependency shape:
  the whole `windows-sys` source is 249 files and 343,570 lines by `wc -l`;
  the relevant `Win32/System/JobObjects/mod.rs` is 540 lines,
  generated and feature-gated.
  Direct runtime dependency:
  one,
  `windows-link` (`crates/libs/sys/Cargo.toml:13`).
  `windows-sys` `0.101.0` is already in `package/async-prompt/cli/Cargo.lock` at lines 376-381,
  pulled by `anstyle-query` and `anstyle-wincon`,
  so a direct dependency at that locked version adds no new package there.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the program-side job creation,
  self-assignment before child spawn,
  pipe watch and host-kill tests listed as validation items.

## Targeted source evidence: windows

- Candidate and version:
  `windows` `0.101.0` at `windows-rs` tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  crates.io checksum `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`.
- Claim and decision relevance:
  the program can use typed `windows::Win32::System::JobObjects` wrappers
  for the same job creation,
  limit,
  assign,
  query and terminate calls,
  returning `windows_core::Result`.
  This decides C1 to C6 and H1 to H5.
- Primary URL and section:
  `https://github.com/microsoft/windows-rs/tree/101/crates/libs/windows/src/Windows/Win32/System/JobObjects`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// windows-rs@101:crates/libs/windows/src/Windows/Win32/System/JobObjects/mod.rs:3,19,81,93
pub unsafe fn AssignProcessToJobObject(hjob: super::super::Foundation::HANDLE, hprocess: super::super::Foundation::HANDLE) -> windows_core::Result<()> {
pub unsafe fn CreateJobObjectW<P1>(lpjobattributes: Option<*const super::super::Security::SECURITY_ATTRIBUTES>, lpname: P1) -> windows_core::Result<super::super::Foundation::HANDLE>
pub unsafe fn SetInformationJobObject(hjob: super::super::Foundation::HANDLE, jobobjectinformationclass: JOBOBJECTINFOCLASS, lpjobobjectinformation: *const core::ffi::c_void, cbjobobjectinformationlength: u32) -> windows_core::Result<()> {
pub unsafe fn TerminateJobObject(hjob: super::super::Foundation::HANDLE, uexitcode: u32) -> windows_core::Result<()> {
```

```rust
// windows-rs@101:crates/libs/windows/src/Windows/Win32/System/JobObjects/mod.rs:602,765
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: JOB_OBJECT_LIMIT = JOB_OBJECT_LIMIT(8192);
pub const JobObjectExtendedLimitInformation: JOBOBJECTINFOCLASS = JOBOBJECTINFOCLASS(9);
```

- What it needs from the shell hook:
  the same as `windows-sys`:
  start the worker as .NET `Process`,
  read its standard output,
  and hold and close the design's pipe at prompt end and shell exit.
- What it needs from the program:
  the same program-side lifecycle as `windows-sys`,
  using typed wrappers:
  `CreateJobObjectW(None, PCWSTR::null())`,
  `SetInformationJobObject` with `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`
  (`.../JobObjects/mod.rs:205`),
  `AssignProcessToJobObject(job, GetCurrentProcess())`,
  then drop or close the handle on pipe close.
  `CloseHandle` returns `windows_core::Result<()>`
  (`crates/libs/windows/src/Windows/Win32/Foundation/mod.rs:2`);
  `GetCurrentProcess` is at `crates/libs/windows/src/Windows/Win32/System/Threading/mod.rs:710`.
  Required features are the same four:
  `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`
  (`crates/libs/windows/Cargo.toml:416,509,608,650`).
  `windows` also defaults to `std` and `windows-core/proc-macros`
  (`Cargo.toml:36`).
- How worker and descendants join:
  same process-assignment path and default child inheritance as `windows-sys`.
  The typed wrappers use `HANDLE` and `windows_core::Result` and check failures,
  but the Win32 call sequence and job semantics are identical.
- When PowerShell exits or is killed:
  same pipe-close and job-handle-close path as `windows-sys`.
  The worker must watch the pipe;
  if the worker is killed abruptly,
  kill-on-close ends descendants.
  No runtime test ran.
- License,
  provenance and maintenance:
  manifest `license = "MIT OR Apache-2.0"`
  (`crates/libs/windows/Cargo.toml:7`);
  licence files are in the crate folder.
  Provenance is the same repository tag `101` and crates.io checksum;
  the generated wrappers are in the public repository and checked by `.github/workflows/gen.yml`.
  The repository maintenance sample is the same as for `windows-sys`:
  active daily by `kennykerr`,
  release `101` on 2026-11-30,
  recent issue and pull request activity to 2026-12-20.
- Tests and CI:
  `.github/workflows/test.yml` runs `cargo test --all` on Windows x64,
  x86 and arm64.
  No job-object specific consumer test was found in `crates/tests`
  for this module either;
  `crates/libs/windows` has `[lib] test = false`
  (`Cargo.toml:22-24`),
  and the tests are workspace tests.
  No fuzz or mutation target was found for the job API.
- Source size and dependency shape:
  the whole `windows` source is 687 files and 1,875,887 lines by `wc -l`,
  all generated projections;
  the relevant `JobObjects/mod.rs` is 809 lines.
  Direct runtime dependencies:
  `windows-collections`,
  `windows-core`,
  `windows-future`,
  `windows-numerics`,
  `windows-reference` and `windows-time`
  (`crates/libs/windows/Cargo.toml:14-20`),
  plus the default proc-macro feature.
  All are Microsoft same-author packages.
  The repository catalog holds `windows = ">=0.101.0"`
  (`rust-catalog.toml:159`),
  and `package/async-prompt/cli/Cargo.lock` does not yet contain it.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the same validation items as `windows-sys` plus the larger generated
  and dependency surface to weigh after validation.

## Targeted source evidence: win32job

- Candidate and version:
  `win32job` `2.1.0` at tag `v2.1.0`,
  commit `9c980106cf7ac69cd471539300c21aca67c2e066`,
  crates.io checksum `21b25acac91041257d64f5625690b626133e0ca9e4e17814552b5803b1a82f7c`.
- Claim and decision relevance:
  the program can create a job with kill-on-close,
  assign itself with `assign_current_process`,
  and let `Drop` close the handle,
  using a small safe wrapper.
  This decides C1 to C6 and H1 to H5.
- Primary URL and section:
  `https://github.com/ohadravid/win32job-rs/tree/v2.1.0`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// win32job-rs@v2.1.0:src/job.rs:26-40
impl Job {
    /// Create an anonymous job object.
    pub fn create() -> Result<Self, JobError> {
        unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .map_err(|e| JobError::CreateFailed(e.into()))
            .map(|handle| Self { handle })
    }

    /// Create an anonymous job object and sets it's limit according to `info`.
    pub fn create_with_limit_info(info: &ExtendedLimitInfo) -> Result<Self, JobError> {
        let job = Self::create()?;
        job.set_extended_limit_info(info)?;

        Ok(job)
    }
```

```rust
// win32job-rs@v2.1.0:src/job.rs:75-108
    pub fn set_extended_limit_info(&self, info: &ExtendedLimitInfo) -> Result<(), JobError> {
        unsafe {
            SetInformationJobObject(
                self.handle,
                JobObjectExtendedLimitInformation,
                &info.0 as *const _ as *const c_void,
                mem::size_of_val(&info.0) as u32,
            )
            .map_err(|e| JobError::SetInfoFailed(e.into()))
        }
    }

    pub fn assign_process(&self, proc_handle: isize) -> Result<(), JobError> {
        unsafe { AssignProcessToJobObject(self.handle, HANDLE(proc_handle as _)) }
            .map_err(|e| JobError::AssignFailed(e.into()))
    }

    pub fn assign_current_process(&self) -> Result<(), JobError> {
        let current_proc_handle = get_current_process();

        self.assign_process(current_proc_handle)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
```

```rust
// win32job-rs@v2.1.0:src/limits.rs:55-63
    /// Causes all processes associated with the job to terminate
    /// when the last handle to the job is closed.
    /// Note, that that `drop`ing the `Job` struct closes this handle, and if it's the only handle
    /// to the job **the current process will terminate** if it's assign to that job.
    pub fn limit_kill_on_job_close(&mut self) -> &mut Self {
        self.0.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

        self
    }
```

- What it needs from the shell hook:
  the same as `windows-sys`:
  start the worker as .NET `Process`,
  read its standard output,
  hold and close the design's pipe at prompt end and shell exit.
- What it needs from the program:
  construct `ExtendedLimitInfo::new()`,
  call `limit_kill_on_job_close()`,
  call `Job::create_with_limit_info(&info)`,
  then `assign_current_process()` before spawning children,
  keep the `Job` alive,
  and on pipe close drop it or terminate.
  `Job::handle()` returns the raw handle
  (`src/job.rs:44-46`);
  the crate has no `TerminateJobObject` wrapper and no safe terminate method
  (`rg -n 'TerminateJobObject|pub fn terminate' win32job-rs/src` found none).
  With `limit_kill_on_job_close`,
  dropping the last `Job` handle closes it and kills the worker and descendants;
  the caller can drop the `Job` or call raw `TerminateJobObject` through a direct
  `windows` dependency if it wants termination without dropping.
  `get_current_process` returns `GetCurrentProcess`'s pseudo-handle
  (`src/utils.rs:11-15`),
  and `assign_current_process` assigns it.
- How worker and descendants join:
  the worker assigns its own current process to the job,
  so the worker is in the job before any child;
  children join by default.
  Nested job assignment follows the same Windows 8+ rule.
  No breakaway flags are set by `limit_kill_on_job_close`.
- When PowerShell exits or is killed:
  the job handle lives in the worker process.
  When the host exits or is killed,
  the shell pipe closes;
  the worker must see it and drop the `Job` or exit,
  which closes the handle and triggers kill-on-close for all descendants,
  including the worker itself if still assigned.
  If the worker is killed abruptly,
  the kernel closes its job handle and kill-on-close ends descendants.
  No runtime test ran.
- License,
  provenance and maintenance:
  manifest `license = "MIT OR Apache-2.0"`
  (`Cargo.toml:6`);
  `LICENSE-MIT` and `LICENSE-APACHE` are present.
  Provenance:
  public repository tag `v2.1.0` matches crates.io `2.1.0` checksum;
  repository metadata:
  not archived,
  default branch `main`,
  pushed 2026-11-10T18:36:11Z,
  26 stars,
  7 open issues at query time;
  latest GitHub release `v2.1.0` published 2026-11-10T18:36:11Z;
  previous release `v2.0.3` 2025-05-15;
  no release between those dates.
  Issue sample:
  issues 22,
  17,
  16,
  13,
  12 and 6 are open;
  issue 22 (`query_process_id_list` fails with `ERROR_MORE_DATA` once a job holds
  more than 1024 processes) opened 2026-11-25,
  maintainer `ohadravid` commented "Would accept a PR that fixes this one.",
  and PR 23 by `YevheniiKotyrlo` is open for it;
  issue 16 open 2026-11-09 about errors carrying HRESULT instead of Win32 error code;
  PRs 18,
  20 and 21 merged 2026-11-10,
  with PR 18 reviewed and merged by `ohadravid`;
  earlier merged PRs 14,
  11,
  9 and 8 span 2025 and 2024.
  Maintainer concentration:
  releases and merges by `ohadravid`,
  recent work by contributor `YevheniiKotyrlo`.
  Maintenance is light and responsive on the latest release,
  not abandoned.
- Tests and CI:
  unit tests in `src/job.rs`,
  `src/limits.rs`,
  `src/query.rs`;
  `.github/workflows/test.yml` runs `cargo test` on `windows-latest`;
  `.github/workflows/release.yml` runs `cargo publish` after semver check.
  Tests cover create,
  query and limits,
  and `assign_current_process` in tests;
  no test of a worker granting a child and a grandchild under kill-on-close was found in the repository.
  The crate uses `windows` `0.62` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects`,
  `Win32_System_Threading` and `Win32_System_ProcessStatus`,
  and `thiserror = "1.0"`
  (`Cargo.toml:20-31`).
  `windows` `0.62` is older than the repository catalog's `windows` floor `>=0.101.0`;
  depending on `win32job` would pull a second `windows` major into the graph,
  and `thiserror` is not in `rust-catalog.toml`.
- Source size and dependency shape:
  six source files and 779 lines by `wc -l` under `src`;
  runtime dependencies on Windows:
  `thiserror` and `windows` `0.62` (two direct).
  Same-author dependencies:
  none of the direct dependencies is by the candidate author.
  The whole crate is small and readable.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the missing safe terminate method,
  the drop-self behaviour,
  the second `windows` major and the light maintenance sample listed for validation
  and later scoring.

## Targeted source evidence: process-wrap

- Candidate and version:
  `process-wrap` `11.1.0` at tag `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`,
  crates.io checksum `4a09c5e166b18572c1a5a18ba88b6626bb6c869fb63f1f20da7246b173e9e140`.
- Claim and decision relevance:
  `process-wrap` wraps a spawned `Command` in a Windows job object,
  assigns the suspended child,
  resumes it and can terminate or kill-on-drop the job.
  The watchexec consumer shows its intended supervision pattern.
  This decides C1 to C6 and H1 to H5.
- Primary URL and section:
  `https://github.com/watchexec/process-wrap/tree/v11.1.0`,
  `src/windows.rs`,
  `src/std/job_object.rs`,
  `src/tokio/job_object.rs`,
  `src/windows_resume.rs`,
  `tests/std_windows` and `tests/tokio_windows`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// process-wrap@v11.1.0:src/windows.rs:55-59
pub(crate) fn job_creation_flags(user_flags: PROCESS_CREATION_FLAGS) -> JobCreationFlags {
	JobCreationFlags {
		flags: user_flags | CREATE_SUSPENDED,
		resume_after_assignment: !user_flags.contains(CREATE_SUSPENDED),
	}
}
```

```rust
// process-wrap@v11.1.0:src/windows.rs:201-250
pub(crate) fn make_job_object(process_handle: HANDLE, kill_on_drop: bool) -> Result<JobPort> {
	let job = OwnedHandle(unsafe { CreateJobObjectW(None, None) }.map_err(Error::other)?);
	let completion_port =
		OwnedHandle(unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, None, 0, 1) }?);
	// ...
	if kill_on_drop {
		let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
		info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
		unsafe {
			SetInformationJobObject(
				job.0,
				JobObjectExtendedLimitInformation,
				&info as *const _ as _,
				std::mem::size_of_val(&info).try_into().expect("cannot safely cast to DWORD"),
			)
		}?;
	}
	unsafe { AssignProcessToJobObject(job.0, process_handle) }?;
	Ok(JobPort { /* ... */ })
}
```

```rust
// process-wrap@v11.1.0:src/std/job_object.rs:121-138
let job_port = match make_job_object(handle, kill_on_drop) {
	Ok(job_port) => job_port,
	Err(error) => {
		terminate_child(&mut *inner);
		return Err(error);
	}
};

if policy.resume_after_assignment {
	// SAFETY: the handle belongs to `inner`, which is still alive.
	if let Err(error) = resume_process(unsafe { BorrowedHandle::borrow_raw(handle.0) }) {
		let _ = job_port.job.terminate(1);
		terminate_child(&mut *inner);
		return Err(error);
	}
}

Ok(Box::new(JobObjectChild::new(inner, job_port)))
```

- What it needs from the shell hook:
  the hook starts the process that hosts the wrapper,
  and reads that process's standard output.
  Because `process-wrap` only wraps a spawned `Command`,
  the process the hook starts must be a supervisor or re-exec launcher
  that spawns the worker as its child under the job;
  the hook cannot hand the already-running worker to `JobObject`.
  The hook also holds and closes the design's pipe,
  which the supervisor watches.
- What it needs from the program:
  a supervisor or re-exec stage in `async-prompt`:
  wrap the worker `Command` with `JobObject` and `KillOnDrop`,
  spawn the worker child,
  forward or read its standard output for the shell,
  and on pipe close terminate the job or drop the wrapped child,
  then exit.
  `KillOnDrop` must be registered before or with `JobObject`
  because `make_job_object` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` only when `kill_on_drop` is true
  (`src/std/job_object.rs:94-97,121`;
  `src/windows.rs:232-245`).
  `JobObjectChild::job_handle()` gives a cloneable handle that can terminate
  from another thread (`src/std/job_object.rs:160-167`;
  `src/windows.rs:105-108`).
  The wrapper spawns the child with `CREATE_SUSPENDED`,
  then assigns it to the job,
  then resumes it through `NtResumeProcess`
  (`src/windows.rs:55-59`;
  `src/windows_resume.rs:12-35`).
  It waits until every process in the job has exited
  (`src/std/job_object.rs:198-209`;
  `tests/std_windows/job_wait.rs:112-150`).
  Feature set needed:
  `std` or `tokio1` frontend plus default `job-object`,
  `kill-on-drop` and `creation-flags`;
  on Windows the manifest enables `windows` `0.101` with `Win32_Security`,
  `Win32_System_IO`,
  `Win32_System_JobObjects` and `Win32_System_Threading`
  (`Cargo.toml:42-45,62-90`).
  Watchexec calls it exactly as a supervisor:
  its `Command::to_spawnable` wraps `KillOnDrop`,
  then wraps `JobObject` on Windows when grouped or sessioned
  (`watchexec@779c9f6:crates/supervisor/src/command/conversions.rs:51-68`),
  and its CLI says on Windows the command is only finished once every process in the job has exited
  (`watchexec@779c9f6:crates/cli/src/args/command.rs:150-154`).
- How worker and descendants join:
  the supervisor creates the job,
  spawns the worker suspended through `Command` with `CREATE_SUSPENDED`,
  calls `AssignProcessToJobObject` with the child process handle,
  then resumes it with `NtResumeProcess`.
  Descendants join by default;
  no breakaway flags are set.
  This closes the spawn-to-assignment child-spawn race for the worker:
  the worker cannot run before assignment.
  The supervisor itself is outside the job.
- When PowerShell exits or is killed:
  the supervisor is not in the job.
  When the shell exits or is killed,
  its pipe closes;
  the supervisor must notice and terminate or drop the job.
  If the supervisor is killed abruptly,
  its job handle closes;
  with `KillOnDrop` set,
  the job kills the worker and descendants.
  If the supervisor is killed after the worker's `CreateProcess` returns
  but before `AssignProcessToJobObject`,
  the worker is a suspended orphan outside the job;
  `process-wrap` issue 74 records this create-to-assignment crash window
  and asks for a creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` path
  (issue 74,
  opened 2026-11-10,
  closed 2026-11-10;
  `src/windows.rs` `wrap_child` order at lines 121-138).
  The suspended orphan never runs,
  but it is not ended by the job;
  this is a documented edge to weigh under H1.
- License,
  provenance and maintenance:
  manifest `license = "Apache-2.0 OR MIT"`
  (`Cargo.toml:6`);
  `LICENSE-APACHE`,
  `LICENSE-MIT` and `COPYRIGHT` are present.
  Provenance:
  public repository tag `v11.1.0` matches crates.io `11.1.0` checksum;
  latest GitHub release `v11.1.0` published 2026-12-09T05:26:30Z;
  repository metadata:
  not archived,
  default branch `main`,
  pushed 2026-12-15T06:46:15Z,
  55 stars,
  no open issues and one open pull request 75 at query time.
  Issue sample:
  issue 89 (Windows `JobObject` spawn paid a system-wide thread enumeration,
  about 200 to 330 ms against about 16 to 27 ms for a plain spawn) opened 2026-12-05 and closed 2026-12-08;
  PR 91 `perf(job-object): resume the child with NtResumeProcess` merged 2026-12-08;
  changelog `11.1.0` records it.
  Issue 70 (Windows/Tokio `JobObjectChild::wait()` returned while an owned descendant ran)
  opened 2026-11-08 and closed 2026-11-10;
  issue 84 (`wait()` hung after `try_wait()` calls on a finished job) opened 2026-11-21 and closed 2026-11-24;
  changelog `11.0.0` records waiting for every process in the job to exit.
  Recent pull requests are mostly by `passcod`,
  with dependabot and `kennykerr` updating `windows`;
  merges are same day.
  Maintenance is active.
  `COPYRIGHT` and changelog show the crate is the successor to `command-group`.
- Tests and CI:
  `.github/workflows/test.yml` runs `cargo test --locked` for `tokio1` and `std` features on `macos-latest`,
  `ubuntu-latest` and `windows-latest` with stable and Rust `1.88.0`,
  plus a `--no-default-features` check,
  an `--all-features` matrix on the same platforms,
  rustdoc and `cargo-semver-checks`.
  Tests in `tests/std_windows` and `tests/tokio_windows` cover job handle,
  job wait,
  kill on drop,
  creation flags with job object,
  process handle,
  try wait,
  wait after die,
  wait twice and wait with output;
  the tests include descendant processes,
  not only leaves.
  No fuzz or mutation target was found in the repository.
- Source size and dependency shape:
  `process-wrap` `src` has 24 Rust files and 3,946 lines by `wc -l`;
  the Windows job path is in `src/windows.rs` (290 lines),
  `src/std/job_object.rs` (232),
  `src/tokio/job_object.rs` (243),
  `src/windows_resume.rs` (36) and `src/std/kill_on_drop.rs` (75 by `wc -l`).
  On Windows with the `std` frontend and default job features,
  direct runtime dependencies are `windows` `0.101` and `indexmap` (from `std`);
  `tokio1` adds `futures`,
  `tokio` and `indexmap`.
  `nix` is Unix-only optional and absent on Windows.
  `windows` `0.101` matches the repository catalog floor `>=0.101.0`;
  `indexmap`,
  `futures` and `tokio` appear in repository locks,
  while `process-wrap` is not in `rust-catalog.toml`.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the supervisor or re-exec process design change,
  the create-to-assignment suspended-orphan window,
  the need to register `KillOnDrop`,
  the spawn cost behaviour before `11.1.0`,
  and the watchexec supervision precedent listed for validation and later scoring.

## Targeted source evidence: command-group

- Candidate and version:
  `command-group` `5.0.1` at tag `v5.0.1`,
  commit `790d818d67ef091166bada894e1694cb543792bb`,
  crates.io checksum `a68fa787550392a9d58f44c21a3022cfb3ea3e2458b7f85d3b399d0ceeccf409`.
- Claim and decision relevance:
  the successor predecessor library for spawning a `Command` in a process group on Unix
  and a job object on Windows.
  It decides C1 to C6 and H1 to H5 if kept as an alternative.
- Primary URL and section:
  `https://github.com/watchexec/command-group/tree/v5.0.1`,
  `src/stdlib/windows.rs`,
  `src/winres.rs`,
  `src/builder.rs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// command-group@v5.0.1:src/stdlib/windows.rs:29-38
pub fn spawn(&mut self) -> std::io::Result<GroupChild> {
    self.command
        .creation_flags(self.creation_flags | CREATE_SUSPENDED);

    let (job, completion_port) = job_object(self.kill_on_drop)?;
    let child = self.command.spawn()?;
    assign_child(child.as_raw_handle(), job)?;

    Ok(GroupChild::new(child, job, completion_port))
}
```

```rust
// command-group@v5.0.1:src/winres.rs:95-110,145-149
let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();

if kill_on_drop {
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
}

res_bool(unsafe {
    SetInformationJobObject(
        job,
        JobObjectExtendedLimitInformation,
        &mut info as *mut _ as LPVOID,
        mem::size_of_val(&info).try_into().expect("cannot safely cast to DWORD"),
    )
})?;

pub(crate) fn assign_child(handle: RawHandle, job: HANDLE) -> Result<()> {
    let handle = handle as _;
    res_bool(unsafe { AssignProcessToJobObject(job, handle) })?;
    resume_threads(handle)?;
    Ok(())
}
```

- What it needs from the shell hook:
  same as `process-wrap`:
  the hook starts a supervisor or re-exec process and reads its standard output;
  `command-group` wraps a spawned `Command` and has no assign-current-process call.
  The hook holds and closes the design's pipe.
- What it needs from the program:
  the supervisor or re-exec stage,
  using `Command::group()` or the builder,
  calling `kill_on_drop(true)`,
  and spawning the worker child.
  `kill_on_drop` defaults to `false`
  (`src/builder.rs:15-28`).
  On Unix it uses `nix` `0.27.1` and on Windows `winapi` `0.3.9` with `jobapi2`,
  `processthreadsapi` and `tlhelp32` features
  (`Cargo.toml:30-45`).
  `GroupChild` holds the job and completion port
  (`src/winres.rs:26-37`) and `kill` calls `TerminateJobObject`
  (`src/stdlib/child/windows.rs:63`).
  The wrapper resumes the child by `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)`,
  walking every thread on the system and calling `ResumeThread` for the child's threads
  (`src/winres.rs:117-143`).
  That is the system-wide thread enumeration that `process-wrap` issue 89
  describes and `process-wrap` `11.1.0` replaced with `NtResumeProcess`;
  at tag `v5.0.1` it remains.
- How worker and descendants join:
  the supervisor starts the worker suspended,
  assigns it to the job,
  and resumes its threads.
  Children inherit the job.
  No breakaway flags are set.
- When PowerShell exits or is killed:
  the supervisor is outside the job.
  Host exit or kill closes the pipe;
  the supervisor must terminate or drop the job.
  If the supervisor is killed abruptly,
  its job handle closes and kill-on-drop ends the worker tree when `kill_on_drop(true)` was set.
  If the supervisor is killed between `CreateProcess` and `assign_child`,
  the suspended worker is outside the job;
  the crate has no creation-time enrollment path
  (`src/stdlib/windows.rs:29-38`).
- License,
  provenance and maintenance:
  manifest `license = "Apache-2.0 OR MIT"`
  (`Cargo.toml:6`);
  `COPYRIGHT` says dual Apache-2.0 and MIT,
  with `job_object` and `resume_threads` adapted from watchexec under Apache-2.0 only.
  Provenance:
  public repository tag `v5.0.1` matches crates.io checksum;
  repository metadata:
  not archived,
  default branch `main`,
  last pushed 2024-04-21T23:00:44Z,
  43 stars,
  4 open issues;
  no GitHub releases were returned for the repository;
  crates.io latest is `5.0.1` published 2023-11-18.
  The default-branch README at commit `bf3f6c94a84f7f5892e640d95339317c9268962d` line 5 says:
  "***The successor of command-group is [process-wrap](...).
  No further work will be done on command-group.***" The sample of recent issues shows issue 28 open since 2024-07-28
  and issue 29 closed 2024-09-08;
  no issues after 2024.
  This is effectively unmaintained and superseded,
  a maintenance concern not a screening hard-gate failure.
- Tests and CI:
  `tests/stdlib_windows.rs` and `tests/tokio_windows.rs` exist,
  and the README carries a CI badge;
  the crate has Windows job tests in source layout,
  no GitHub release or current CI activity was found.
  No fuzz or mutation target was found.
- Source size and dependency shape:
  `src` has 18 files and 2,191 lines by `wc -l`;
  the Windows job path is `src/winres.rs` (150 lines),
  `src/stdlib/windows.rs` (39) and `src/stdlib/child/windows.rs`.
  On Windows the direct runtime dependency is `winapi` `0.3.9`
  (optional `tokio` and `async-trait` only for the tokio frontend).
  `winapi` `0.3.9` is an older Windows binding crate not in `rust-catalog.toml`,
  and the repository catalog currently holds `windows` `0.101`,
  so keeping it adds a stale dependency family.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task because the skill
  does not make maintenance a screening hard gate,
  with the succession notice,
  the stale `winapi` dependency,
  the system-wide thread resume and the supervisor requirement recorded for validation and later scoring.

## Targeted source evidence: processkit

- Candidate and version:
  `processkit` `3.3.4` at tag `v3.3.4`,
  commit `ba1a6fe77cedad7e1ceeb9f30b158c94b5dc1bb6`,
  crates.io checksum `1549b59abbe4fc78aa39860e36c81da89262c1278679b8f7299ef4ad7668c004`.
- Claim and decision relevance:
  a tokio child-process library whose Windows backend owns a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  spawns children suspended,
  assigns them to the job and resumes them,
  with kill-on-drop and no-orphan aims.
  It decides C1 to C6 and H1 to H5 if kept as an alternative.
- Primary URL and section:
  `https://github.com/ZelAnton/ProcessKit-rs/tree/v3.3.4`,
  `src/sys/windows.rs`,
  `src/group.rs`,
  `src/command.rs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// processkit@v3.3.4:src/sys/windows.rs:486-510
// Kill every process in the job once the last handle closes — i.e. when
// this struct drops or the owning process dies. This is the Windows
// analogue of `cgroup.kill` / `killpg`.
let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
// ...
set_information_job_object(
    job.handle,
    JobObjectExtendedLimitInformation,
    &info,
    EXTENDED_LIMIT_AXIS,
)?;
```

```rust
// processkit@v3.3.4:src/sys/windows.rs:674-696
let mut flags = CREATE_SUSPENDED | opts.creation_flags;
// ...
cmd.as_std_mut().creation_flags(flags);
// ...
let ok = unsafe { AssignProcessToJobObject(self.handle, handle as HANDLE) };
if ok == 0 {
    return Err(io::Error::last_os_error());
}
// ...
resume_process_threads(pid, handle as HANDLE)?;
```

- What it needs from the shell hook:
  same as `process-wrap`:
  the hook starts a supervisor or re-exec process and reads its standard output;
  `processkit` wraps spawned tokio children,
  and `adopt_external` explicitly refuses pid 0 and the caller's own pid
  (`src/group.rs:600-610`).
  The hook holds and closes the design's pipe.
- What it needs from the program:
  the supervisor or re-exec stage,
  a tokio runtime,
  `processkit::Command` or `ProcessGroup` to spawn the worker child,
  and pipe-close handling that drops or terminates the group.
  It requires a tokio runtime and its minimum Rust version is `1.88`
  (`README.md:149`;
  `Cargo.toml:4`).
  It sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` in the job creation path
  (`src/sys/windows.rs:486-510`),
  spawns with `CREATE_SUSPENDED`,
  assigns and resumes through a per-process thread walk
  (`src/sys/windows.rs:674-696`;
  `Cargo.toml:301-311` says the spawn path uses `ntdll!NtGetNextThread` with the system-wide snapshot as fallback).
  Windows features enabled:
  `Win32_Foundation`,
  `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_LibraryLoader`,
  `Win32_System_Console`,
  `Win32_System_IO` and `Win32_UI_WindowsAndMessaging`
  (`Cargo.toml:285-330`).
- How worker and descendants join:
  the supervisor starts the worker suspended under the job's spawn path,
  assigns it to the job,
  and resumes it.
  Descendants join by default and no breakaway flag is set;
  the source comments explicitly warn that if the parent dies in the
  create-to-assign window the child is a suspended orphan outside the job
  (`src/sys/windows.rs:112-118`).
- When PowerShell exits or is killed:
  the supervisor is outside the job.
  Host exit or kill closes the pipe;
  the supervisor must drop or terminate the group.
  If the supervisor is killed abruptly,
  its job handle closes and kill-on-close ends the worker tree.
  The create-to-assign suspended-orphan gap is the same class as `process-wrap` issue 74,
  recorded in the source at `src/sys/windows.rs:112-118`.
- License,
  provenance and maintenance:
  manifest `license = "MIT"`
  (`Cargo.toml:6`);
  `LICENSE` is MIT,
  copyright 2026 Anton Zhelezniakou.
  Provenance:
  public repository tag `v3.3.4` matches crates.io checksum;
  repository metadata:
  not archived,
  default branch `main`,
  pushed 2026-12-08T00:33:27Z,
  43 stars,
  10 open issues at query time.
  Latest GitHub release `v3.3.4` published 2026-08-22T10:52:43Z;
  earlier releases `v3.3.3` 2026-08-14,
  `v3.3.2` 2026-08-14,
  `v3.3.1` 2026-08-08,
  `v3.3.0` 2026-08-07;
  repository research records 52 releases in a year earlier.
  Issue and pull-request sample:
  recent items are mostly dependabot updates;
  PR 52 open (limits fix in a populated non-root cgroup) by a contributor,
  PR 51 open dependabot,
  PR 50 closed dependabot;
  no maintainer review comments in the sampled recent PRs.
  Active,
  frequent releases,
  low external review signal.
- Tests and CI:
  `.github/workflows/ci.yml` runs nextest with all features and ignored tests on `ubuntu-latest`,
  `ubuntu-24.04-arm`,
  `windows-latest`,
  `windows-11-arm` and `macos-latest`,
  with default,
  all and minimal feature configurations and doctests;
  it also checks `--cfg fuzzing`;
  `fuzz/` holds cassette,
  escape and line-decode targets;
  `.github/workflows/mutants.yml` and `mutants-retry.yml` exist.
  Tests in `src/sys/windows.rs` exercise job and handle paths;
  no run was made by this report.
- Source size and dependency shape:
  `src` has 58 files and 86,342 lines by `wc -l`;
  `src/sys/windows.rs` alone is 3,731 lines,
  `src/command.rs` 6,586 and `src/running/mod.rs` 6,403.
  Direct runtime dependencies:
  `tokio` (with process,
  time,
  io-util,
  rt,
  macros,
  sync,
  fs and net features),
  `async-trait`,
  `thiserror` 2,
  `encoding_rs`,
  `tokio-stream`,
  `tokio-util`,
  `mutants`,
  plus `windows-sys` `0.61` on Windows
  (`Cargo.toml:117-192,285-330`).
  Same-author direct dependencies:
  none identified from manifests.
  The repository catalog floor for `tokio` is `>=1.54.2`,
  `thiserror` and `mutants` are not in `rust-catalog.toml`,
  and `processkit` is not in the catalog.
  The source surface is very large against the one job-object responsibility.
- Outcome and reason:
  no screening hard gate failed.
  It is a finalist for the Windows guest validation task,
  with the tokio requirement,
  the supervisor design change,
  the large source and dependency surface,
  the create-to-assign suspended-orphan gap and the light external review sample
  recorded for validation and later scoring.

## Targeted source evidence: kill_tree

- Candidate and version:
  `kill_tree` `0.2.4` at tag `v0.2.4`,
  commit `f907de42b022700ba5fb311751f6a2ab6320aedc`,
  crates.io checksum `f3879339076ac4da142cc852d91693462927cbc99773b5ea422e4834e68c4ff2`.
- Claim and decision relevance:
  whether a process-tree killing library can make or own the Windows job object
  for `async-prompt`.
- Primary URL and section:
  `https://github.com/oneofthezombies/kill-tree` (redirected to `https://github.com/harryplusplus/kill-tree`),
  `crates/libs/kill_tree/src/windows.rs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// kill-tree@v0.2.4:crates/libs/kill_tree/src/windows.rs:7-15
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_NO_MORE_FILES, E_ACCESSDENIED, E_INVALIDARG},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32First, Process32Next, PROCESSENTRY32,
            TH32CS_SNAPPROCESS,
        },
        Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE},
    },
};
```

```rust
// kill-tree@v0.2.4:crates/libs/kill_tree/src/windows.rs:65-73
pub(crate) fn kill(process_id: ProcessId) -> Result<KillOutput> {
    let result: Result<KillOutput>;
    unsafe {
        let open_result = OpenProcess(PROCESS_TERMINATE, false, process_id);
        match open_result {
            Ok(process_handle) => {
                result = TerminateProcess(process_handle, 1)
```

- What it needs from the shell hook:
  a caller to run a kill command while the host is alive.
  It has no background ownership and no job object handle.
- What it needs from the program:
  a program to call `kill_tree` on chosen process ids
  or build a process table from a ToolHelp snapshot.
  It does not keep a job that ends with a process.
- How worker and descendants join:
  they do not join anything.
  The library finds processes by parent process id in a snapshot
  (`get_process_infos` at lines 109-160) and opens and terminates each.
- When PowerShell exits or is killed:
  nothing runs the kill.
  If the PowerShell host exits or is killed,
  the worker and its descendants keep running
  unless some other process invokes `kill_tree`.
  This fails the owner's requirement directly.
- License,
  provenance and maintenance:
  manifest `license = "MIT"` in the workspace manifest;
  `LICENSE` is MIT.
  Provenance:
  public repository tag `v0.2.4` matches crates.io checksum;
  original repository redirects to `harryplusplus/kill-tree`;
  latest release 2024-02-12,
  last default-branch commit 2024-04-08,
  no maintenance sample needed beyond the hard-gate exit.
- Source size and dependency shape:
  the library has 9 source files and 2,195 lines by `wc -l`;
  it uses `windows` `0.52.0` on Windows and `bindgen` on macOS
  (`crates/libs/kill_tree/Cargo.toml:20-31`).
- Outcome and reason:
  fails H1 and H2 at screening and targeted evidence.
  It is not a job object,
  and it cannot end the worker when the PowerShell host exits or is killed.
  It exits before finalist validation.

## External execution gate

The finalist-validation sessions recorded in the report's finalist-validation folder
executed candidate code on Windows x64 under the execution manifests in their own files.
Each validation record lists its candidate and source pin,
exact commands,
guest image,
ceilings,
expected reads,
writes,
subprocesses and network,
and the commands the tree could reach.
This scoring run executed no candidate code:
no build,
test,
binary,
script,
cargo command or Windows guest run of any candidate,
the prototype or watchexec.
It read the validation and targeted-evidence records,
checked each validation outcome against the skill's failing-suite rule,
and performed the score arithmetic and sensitivity calculation locally.
No new execution manifest is needed for that reading and arithmetic.
The earlier note that no candidate code had been executed predated those validation records and is superseded by them.
Adoption still needs a separate action request and its own integration checks.

## Readings checked and disagreements

- Design reading of the Windows job object:
  the design says "a job object that ends its processes when closed on Windows"
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:148-151`).
  Microsoft's `Job Objects` page confirms that closing the last job object handle
  with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set terminates all associated processes
  and child jobs.
  The design's prototype conclusion holds for complete Enter in the prototype;
  host exit and host kill were not run there.
- Prototype job ownership and lifecycle:
  the prototype made one job at profile load and closed it in the Enter handler,
  with one worker for the whole session
  (`.../repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:151-166`).
  The accepted design needs one worker per prompt and ends it at command start
  or new prompt.
  The prototype's Enter handler checks `IncompleteInput` and does not close the job
  at the first Enter of a multiline command;
  it does not handle Ctrl+C at the prompt,
  and its assignment after `Start` leaves a child-spawn escape window
  (`...:158-166,1676-1680`).
  These are prototype gaps,
  not refutations of the job-object approach.
- `process-wrap` job object and kill-on-close:
  `process-wrap`'s `JobObject` wrapper sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` only when `kill_on_drop` is true
  (`process-wrap@v11.1.0:src/std/job_object.rs:94-97`;
  `src/windows.rs:232-245`).
  The watchexec source registers `KillOnDrop` before wrapping `JobObject` on Windows
  (`watchexec@779c9f6:.../conversions.rs:51-68`),
  so the precedent uses both wrappers.
  The brief's phrase "through process-wrap" therefore needs `KillOnDrop` as well;
  `JobObject` alone would close the job handle without the kill-on-close limit
  and would not meet H1 when the supervisor is killed.
- `process-wrap` process topology:
  `process-wrap` wraps a spawned `Command` and has no current-process assignment API.
  Its README and source show a child spawned suspended,
  assigned and resumed.
  It therefore needs a supervisor or re-exec process in `async-prompt`,
  which is a process the accepted design does not have.
  This is recorded as an open preference,
  not treated as a silent fit.
- `process-wrap` Windows spawn cost:
  process-wrap issue 89 measured the old `resume_threads` path at about 200 to 330 ms
  on Windows against about 16 to 27 ms for a plain spawn;
  `11.1.0` replaced it with `NtResumeProcess`,
  whose source is at `src/windows_resume.rs:31-35`.
  `command-group` `5.0.1` still carries the system-wide `CreateToolhelp32Snapshot` loop at `src/winres.rs:117-143`.
  Those timings are from the issue authors,
  not measured here.
- `win32job` terminate API:
  the crate wraps create,
  query,
  limits,
  assign and drop-close,
  but it has no `TerminateJobObject` wrapper.
  `Job::handle()` exposes the raw handle,
  so a caller can call `TerminateJobObject` through a direct `windows` dependency,
  or drop the `Job` and rely on kill-on-close.
  Dropping the job while the worker itself is assigned kills the worker too,
  which matches prompt end but leaves no cleanup after the drop.
- `windows-sys` and `windows` versions:
  `package/async-prompt/cli/Cargo.lock` already holds `windows-sys` `0.101.0`
  and `windows-sys` `0.61.2`,
  but no `windows` `0.101.0`.
  The repository catalog holds `windows = ">=0.101.0"` and no `windows-sys` entry,
  so a later choice of either crate needs a catalog entry and `file-enforcer` sync.
- Watchexec evidence reading:
  the earlier targeted evidence line says watchexec's default wrap mode means a job object on Windows
  (`watchexec.md:701-702`).
  The watchexec source at commit `779c9f694c52ebeb2dd3b491283e5b916ce6a8fe` confirms it wraps `KillOnDrop`,
  then on Windows wraps `JobObject` when `grouped` or `session`
  (`crates/supervisor/src/command/conversions.rs:51-68`),
  and documents that the command is only finished once every process in the job exits
  (`crates/args/command.rs:150-154`).
  This report extends that reading for the job-object question.
- `kill_tree`:
  repository research mentioned it for process-tree killing in a different job.
  Its Windows source confirms it walks the process table and calls `TerminateProcess`;
  it is not a job object and cannot end trees when the host is killed.
  The candidate exits.
- Category fit of the new discovery candidates:
  the earlier discovery screening recorded every new candidate as `pass to serious alternative`
  on Windows job-object behaviour but did not check language and runtime category.
  The 2026-12-20 category screening read each manifest at the recorded commit:
  candidates whose manifest shows a Go module,
  a Python package,
  a Node.js/TypeScript package,
  a C++/CLI .NET Framework assembly,
  a .NET Framework wrapper executable,
  a Delphi package,
  a C single header,
  a binary-only Rust package,
  or a Rust cdylib Node addon exit on category mismatch,
  as listed under `Category mismatches exited after category screening`.
  The remaining candidates are Rust Cargo library crates or .NET class-library assemblies
  and are listed under `Serious alternatives after category screening`.
  No candidate was scored,
  validated,
  or recommended.

## Evidence limits and what was not done

- This scoring run executed no candidate code:
  no build,
  test,
  binary,
  script,
  cargo command or Windows guest run of any candidate,
  the prototype or watchexec.
  The finalist-validation records were written by other sessions;
  this report read them for validation outcomes,
  ratings and evidence,
  and did not replay their guest runs.
- No Windows host or guest was started by this scoring run.
  The prototype and finalist-validation guest results are evidence from other runs;
  this report did not replay them.
- Source citations come from shallow clones of the targeted-evidence and finalist-validation records,
  at their pinned tags and commits.
  The clones expire;
  the upstream repository and commit identify every citation.
- The earlier exploratory crates.io query returned only the first page of 30 results,
  not saturation;
  the owner's 2026-12-21 decision replaced that limit with the frozen broad schedule,
  which saturated every required source class by the skill's page rule.
- The crates.io totals and GitHub `total_count` values are provider values at query time.
  GitHub legacy code search reported huge totals,
  repeated some items across pages,
  and was stopped by the two-consecutive-page rule rather than by exhaustion;
  its result set can hide matches the legacy search engine does not return.
- The repository records search covered the whole `doc/` and `package/` trees at the time of the query,
  including the frozen schedule in this report and concurrent finalist-validation evidence written by another session;
  no new external candidate was named there.
- Every finalist in section `Finalists that remain` has a finalist-validation record.
  This scoring run read the validation outcomes and evidence lines cited in section `Weighted scoring`;
  it did not re-audit every runtime log or maintenance sample.
- The .NET class libraries in the targeted-evidence folder are C# assemblies:
  `jobobject-net` targets .NET Framework 4.5 and `managed-sandbox` targets .NET Framework 4.7.2.
  All of them exit under the owner's decision lines 627-638;
  their targeted evidence records also note PowerShell 7 loadability where examined.
  `opencode-job-shell` and `jobobject-wrapper` exited on category mismatch because they are
  a .NET Framework wrapper executable and a C++/CLI .NET Framework 4.0 mixed-mode library.
  No candidate from Go,
  Python,
  Node.js/TypeScript,
  C,
  C++/CLI,
  Delphi,
  or a non-library Rust package remains a serious alternative.
- Some manifests at the recorded commits declare a newer version than the crates.io version in the candidate bullet:
  `tokio-process-tools` declares `0.11.4` against catalogued `0.11.3`,
  `aster_forge_process` declares `0.1.0-beta.1` against catalogued `0.1.0-alpha.4`,
  and `agent-supervisor` declares `0.4.0` against catalogued `0.3.1`.
  This screening recorded the manifest values and did not resolve those differences.
- Minimal dependency closures were resolved inside several validation records and are cited there.
  A complete transitive license report was not produced for every finalist;
  direct manifests and the lock or tree facts recorded in the evidence files are the basis for C5 and C6.
- Source size figures are `wc -l` counts of source files under the named paths,
  not logical lines or test-excluded code.
  The `windows` and `windows-sys` trees are generated and mostly unrelated to the job-object path;
  relevant module line counts are given beside the tree totals.
- The maintenance audit samples the most recently updated issues and pull requests and a commit sample per candidate,
  not every issue or pull request.
  `command-group` is unmaintained and superseded;
  `win32job` is light;
  `process-wrap`,
  `processkit` and `windows-rs` are active.
- Every finalist validation used one Windows Server 2025 Standard Evaluation x64 image,
  PowerShell 7.7.1 and a validation stand-in rather than the shipped `async-prompt` worker.
  No validation ran a real interactive PSReadLine prompt cycle with Enter,
  multiline input,
  empty Enter or Ctrl+C;
  none exercised a console-control or terminal-close event,
  or nested outer job hosts around the worker.
  The start-to-assignment window and the final PowerShell pipe implementation remain unprobed.
- The recommended candidate's two failing security tests are outside the consumed job-object surface,
  as recorded in section `Finalist validation outcomes`.
  Its dependency is absent from `rust-catalog.toml` and needs a catalog entry and `file-enforcer` sync before adoption.
  Its maintenance history is short:
  the repository was created 2026-10-02 and zero issue tracker activity is low-signal,
  not proof of health.
  Its source tree is 6,300 lines and includes wider custody APIs beyond the job object.
- No second-vendor or second-agent reviewer checked this report.
  The report is unapproved and non-final.

## Weighted scoring

Criteria C1 to C7,
and their weights in section `Frozen criteria and weights`,
were fixed before candidate ratings and did not change.
Hard gates and validation outcomes remain outside arithmetic.
In this section,
`val-name.md:<lines>` means the matching file in [validation folder][];
`ev-name.md:<lines>` means the matching file in [evidence folder][];
and `report:<lines>` means this report.

### Ratings

Every exact rating has high confidence except `winbelt-core` C7,
which is a low-signal range of 1 through 2 with midpoint 1.5 and low confidence.
A high-signal rating uses 4 strong,
3 good,
2 acceptable,
1 weak and 0 serious concern.

#### `win-custody` `0.1.7`

- C1,
  rating 4,
  high confidence:
  the stand-in creates the job with kill-on-close and calls `assign_current_process` before any child;
  every one of nine endings ended the whole worker tree with no survivor
  (`ev-win-custody.md:231-252,272-273,362-364`;
  `val-win-custody.md:724-734,980-989`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal PowerShell exit and outside PowerShell kill each ran three times with no survivor;
  nested outer job hosts and a console close event were not probed,
  so good rather than strong
  (`val-win-custody.md:812-977,988-989,1049-1054`).
- C3,
  rating 4,
  high confidence:
  the crate supplies `Job::create`,
  `JobLimits::kill_on_close(true)` and a safe `Job::assign_current_process`;
  no extra process or external process-handle call is needed,
  and only the common PowerShell pipe watch remains
  (`ev-win-custody.md:211-278,344-377`;
  `val-win-custody.md:66-67,679-693`).
- C4,
  rating 4,
  high confidence:
  the job path is synchronous,
  in-process and adds no supervisor,
  no stored process number and no shell job-control change
  (`ev-win-custody.md:344-377`;
  `val-win-custody.md:724-734`).
- C5,
  rating 3,
  high confidence:
  one direct `windows-sys` dependency matches entries already in the workspace lock,
  with no build script or generated artifact;
  the source is 6,300 lines across fifteen files and includes wider custody APIs beyond the job object
  (`ev-win-custody.md:114-160,389-392`;
  `val-win-custody.md:697-718`).
- C6,
  rating 3,
  high confidence:
  `MIT OR Apache-2.0` is compatible with `LGPL-3.0-or-later`;
  `win-custody` and `windows-sys` need catalog entries,
  while the exact `windows-sys` 0.61.2 and `windows-link` 0.2.1 versions already appear in the lock
  (`ev-win-custody.md:116-146`).
- C7,
  rating 3,
  high confidence:
  job-limit and launch tests pass on Windows x64 including closing the job kills the child and parent kill;
  CI runs Windows 2022 and 2025 plus cross-target clippy and MSRV,
  with active releases and a reviewed external pull request;
  the issue tracker is empty and the two failing security tests are outside the job path
  (`ev-win-custody.md:394-451,452-512`;
  `val-win-custody.md:526-549,610-695`).

#### `windows-sys` `0.101.0`

- C1,
  rating 4,
  high confidence:
  the stand-in creates the job with kill-on-close,
  assigns itself with `GetCurrentProcess` and `AssignProcessToJobObject` before children,
  and no tracked process survived any of twelve endings
  (`val-windows-sys.md:715-766,900-916`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran four times with no survivor;
  nested job hosts and a real prompt cycle were not run
  (`val-windows-sys.md:768-916,1018-1027`).
- C3,
  rating 2,
  high confidence:
  the worker must write raw FFI declarations and the extended-limit structure,
  check `BOOL` returns with `GetLastError` and enable four features;
  the common hook pipe work remains
  (`val-windows-sys.md:717-734`;
  `report:5143-5168`).
- C4,
  rating 4,
  high confidence:
  the raw declarations run in the worker with no supervisor process,
  no stored process number and no shell job-control change
  (`report:5143-5168`;
  `val-windows-sys.md:715-766`).
- C5,
  rating 4,
  high confidence:
  one direct dependency `windows-link` already appears in the lock,
  generated declarations are checked by the generation workflow,
  and the relevant job module is 540 lines;
  the 343,570-line generated tree is feature-gated and was inspected at the job path
  (`report:5223-5232`;
  `val-windows-sys.md:473-478`).
- C6,
  rating 3,
  high confidence:
  `MIT OR Apache-2.0` is compatible,
  `windows-sys` 0.101.0 is already in the lock,
  but no catalog entry exists for the direct dependency
  (`report:5192-5212`;
  `report:6246-6251`).
- C7,
  rating 3,
  high confidence:
  upstream `test_sys`,
  checks,
  clippy,
  docs,
  MSRV and package format passed,
  and the repository has active Windows CI and daily maintenance;
  no upstream job-object test exists,
  so the stand-in is the runtime evidence,
  and the whole-workspace format failure is outside behavior
  (`val-windows-sys.md:418-508,939-988`;
  `report:5192-5212`;
  `report:5213-5222`).

#### `windows` `0.101.0`

- C1,
  rating 4,
  high confidence:
  the stand-in creates the job with kill-on-close,
  assigns itself before children and had no survivor in twelve endings
  (`val-windows.md:694-708,741-900`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran three times with no survivor;
  nested job hosts and real prompt inputs were not tested
  (`val-windows.md:741-900,938-966`).
- C3,
  rating 3,
  high confidence:
  typed `windows_core::Result` wrappers reduce manual error handling,
  but the worker still writes the manual job sequence and four features,
  and the common hook pipe work remains
  (`val-windows.md:694-708`;
  `report:5273-5295`).
- C4,
  rating 4,
  high confidence:
  the typed wrappers run in-process with no supervisor,
  no stored process number and no shell job-control change
  (`report:5273-5295`;
  `val-windows.md:692-741`).
- C5,
  rating 2,
  high confidence:
  the crate has 1,875,887 generated lines,
  six direct dependencies plus the default proc-macro feature,
  and no lock entry;
  provenance is verified and the job module is 809 lines
  (`report:5326-5341`;
  `val-windows.md:562-573`).
- C6,
  rating 4,
  high confidence:
  `MIT OR Apache-2.0` is compatible and the catalog already holds `windows = ">=0.101.0"`,
  which 0.101.0 meets without a version-floor conflict
  (`report:5326-5341`;
  `report:6246-6251`).
- C7,
  rating 3,
  high confidence:
  the same active Microsoft repository and Windows CI as `windows-sys` apply;
  no job-object upstream test exists,
  and five `test_windows` targets failed in the guest for diagnosed environment reasons outside JobObjects
  (`val-windows.md:560-690`;
  `report:5306-5316`;
  `report:5317-5325`).

#### `win32job` `2.1.0`

- C1,
  rating 4,
  high confidence:
  the stand-in calls `limit_kill_on_job_close`,
  `create_with_limit_info` and `assign_current_process` before children,
  and no process outlived any of nine endings
  (`val-win32job.md:531-553,582-603,954-959`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran three times with no survivor;
  nested hosts and the start-to-assignment race were not probed
  (`val-win32job.md:582-603,954-976,1046-1056`).
- C3,
  rating 4,
  high confidence:
  the safe wrapper supplies create-with-limits and `assign_current_process` in a small API;
  the missing `TerminateJobObject` wrapper is covered by dropping the job on pipe close
  (`val-win32job.md:531-545`;
  `report:5432-5454`).
- C4,
  rating 4,
  high confidence:
  the library is in-process and synchronous with no supervisor,
  no stored process number and no shell job-control change
  (`report:5432-5454`;
  `val-win32job.md:531-553`).
- C5,
  rating 3,
  high confidence:
  the crate is six files and 779 lines with two direct dependencies,
  no build script or generated artifact,
  and a verified crate checksum and tag;
  the old `windows` 0.62 dependency is scored under C6
  (`report:5528-5534`;
  `val-win32job.md:503-516`).
- C6,
  rating 1,
  high confidence:
  `MIT OR Apache-2.0` is compatible,
  but its `windows` 0.62 sits below the catalog floor `>=0.101.0`,
  `thiserror` has no catalog entry,
  and adoption would need a catalog floor decision or a second `windows` version
  (`report:5519-5527`).
- C7,
  rating 3,
  high confidence:
  eleven unit tests and four doctests pass on both the published crate and tag checkout,
  Windows CI runs `cargo test`,
  and maintenance is light but responsive;
  no grandchild kill test exists upstream
  (`val-win32job.md:420-501,981-1009`;
  `report:5471-5518`).

#### `shep-tree` `0.25.2`

- C1,
  rating 4,
  high confidence:
  the stand-in calls `Job::create_kill_on_close` and `assign(GetCurrentProcess())` before children,
  and no process outlived any of nine endings
  (`val-shep-tree.md:670-707,709-727,832-842`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran three times with no survivor;
  nested hosts and the interactive prompt cycle were not tested
  (`val-shep-tree.md:709-727,832-842,951-955`).
- C3,
  rating 3,
  high confidence:
  the public `create_kill_on_close` and `assign(RawHandle)` are small and direct,
  but the crate exposes no current-process handle helper,
  so the worker needs `GetCurrentProcess` from a direct Windows binding
  (`val-shep-tree.md:673-685`;
  `ev-shep-tree.md:445-469,471-503`).
- C4,
  rating 4,
  high confidence:
  the `Job` path is in-process with no supervisor,
  no async runtime and no shell job-control change
  (`ev-shep-tree.md:471-503`;
  `val-shep-tree.md:670-685`).
- C5,
  rating 3,
  high confidence:
  eight files and 2,778 lines with no build script or generated artifact,
  clean permissive dependencies and provenance;
  the default `sysinfo` feature brings a heavier Windows family that `--no-default-features` removes
  (`ev-shep-tree.md:102-250,608-628`;
  `val-shep-tree.md:433-438`).
- C6,
  rating 2,
  high confidence:
  `MIT OR Apache-2.0` is compatible,
  but `shep-tree`,
  `windows-sys` and `nix` lack catalog entries,
  and the default `sysinfo` 0.38 floor sits below the catalog floor 0.40.5
  (`ev-shep-tree.md:218-236`).
- C7,
  rating 3,
  high confidence:
  job unit tests including kill-on-close tree termination pass,
  Windows CI covers stable and 1.88,
  and releases and merges are active;
  the leaky upstream test leaves an orphan `ping`,
  self-assignment is untested and maintenance is one maintainer
  (`val-shep-tree.md:413-500,862-927`;
  `ev-shep-tree.md:565-681,683-814`).

#### `winbelt-core` `0.4.0`

- C1,
  rating 4,
  high confidence:
  the stand-in creates a kill-on-close job and calls `assign_pid(std::process::id())` before children;
  no process survived any clean ending
  (`val-winbelt-core.md:705-730,766-983`;
  `ev-winbelt-core.md:336-373`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill runs had no survivor;
  nested hosts,
  other Windows releases and the start-to-assignment window were not probed
  (`val-winbelt-core.md:766-983,1048-1064`).
- C3,
  rating 4,
  high confidence:
  `ProcessJob::new(&JobLimits::default())` and `assign_pid(std::process::id())` need no external handle,
  and explicit `terminate` and `Drop` are available
  (`val-winbelt-core.md:711-715`;
  `ev-winbelt-core.md:336-373,553-597`).
- C4,
  rating 4,
  high confidence:
  the crate is in-process and synchronous,
  adds no supervisor,
  async runtime or sandbox,
  and changes no shell job control
  (`ev-winbelt-core.md:375-426,589-597`;
  `val-winbelt-core.md:705-730`).
- C5,
  rating 2,
  high confidence:
  eight files and 1,349 lines with no build script,
  but five direct dependencies and 39 resolved packages including `serde`,
  `toml`,
  `encoding_rs` and a broad `windows` feature list;
  most of the crate is unrelated to jobs
  (`ev-winbelt-core.md:120-192,399-426`;
  `val-winbelt-core.md:562-595`).
- C6,
  rating 1,
  high confidence:
  `MIT` is compatible,
  but `winbelt-core`,
  `encoding_rs` and `thiserror` lack catalog entries,
  and `windows` 0.61 and `toml` 0.8 sit below catalog floors
  (`ev-winbelt-core.md:180-192,616-620`).
- C7,
  rating 1.5,
  low confidence,
  low-signal range 1 through 2:
  the default Windows CI commands pass,
  but no test asserts job creation,
  assignment,
  kill-on-close or grandchild termination;
  the repository is one day old with empty issue and pull request trackers and one maintainer,
  so zero tracker activity is low-signal;
  rating 1 is the evidence-supported minimum,
  and rating 2 the maximum because passing CI and active releases support the upper bound
  (`val-winbelt-core.md:562-646,989-1046`;
  `ev-winbelt-core.md:438-535`).

#### `prick-exec` `2026.1213.0`

- C1,
  rating 4,
  high confidence:
  the stand-in creates a kill-on-close job and assigns its own process before children;
  no process outlived any of nine matrix endings or the extra close check
  (`val-prick-exec.md:525-554,572-583,928-940`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill runs had no survivor;
  external kill was `TerminateProcess` and nested hosts and the interactive prompt cycle were not probed
  (`val-prick-exec.md:572-583,928-940,988-995`).
- C3,
  rating 3,
  high confidence:
  `Job::create_kill_on_close` is public and small,
  but `Job::assign` is unsafe and needs the worker's own handle plus a direct `windows-sys` dependency;
  the crate's `run` path would add a supervisor and is avoided by the direct `Job` path
  (`val-prick-exec.md:542-550`;
  `ev-prick-exec.md:311-412,429-434`).
- C4,
  rating 4,
  high confidence:
  the direct `Job` path is in-process with no extra process,
  no stored process number and no shell job-control change
  (`ev-prick-exec.md:414-463`;
  `val-prick-exec.md:525-554`).
- C5,
  rating 2,
  high confidence:
  the crate is 2,583 lines in nine files plus the same-author `prick-core` at 5,401 lines,
  with five runtime dependencies including `secrecy`,
  `which` and `thiserror`;
  no build script or generated artifact exists
  (`ev-prick-exec.md:133-238,442-457`;
  `val-prick-exec.md:525-541`).
- C6,
  rating 1,
  high confidence:
  `MIT` is compatible,
  but `prick-exec`,
  `prick-core`,
  `secrecy`,
  `thiserror`,
  `which` and `windows-sys` lack catalog entries
  (`ev-prick-exec.md:220-237`).
- C7,
  rating 2,
  high confidence:
  workspace nextest with 866 passing tests,
  published crate tests and Windows CI pass;
  no upstream test calls `Job::assign`,
  assigns the current process or checks a grandchild under kill-on-close;
  the project is young with a single maintainer and no external human review
  (`val-prick-exec.md:345-356,432-470`;
  `ev-prick-exec.md:465-584`).

#### `cosca` `0.11.0`

- C1,
  rating 4,
  high confidence:
  `Job::assign` creates a kill-on-close job and assigns the caller before children;
  no process survived any of twelve endings
  (`val-cosca.md:576-594,628-785`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran four times with no survivor;
  nested hosts and interactive prompt inputs were not tested
  (`val-cosca.md:628-785,783-785,921-928`).
- C3,
  rating 2,
  high confidence:
  `Job::assign(BorrowedHandle)` works,
  but its documented sequence requires a child created suspended and not yet resumed;
  self-assignment is undocumented,
  against that documented contract and needs an external `GetCurrentProcess` handle,
  inside a large crate
  (`val-cosca.md:576-594`;
  `ev-cosca.md:164-238,206-238`).
- C4,
  rating 4,
  high confidence:
  the public `Job` path is in-process with no supervisor or stored process number;
  optional tokio and stop helpers are not used by the job path
  (`ev-cosca.md:295-344`;
  `val-cosca.md:576-594`).
- C5,
  rating 1,
  high confidence:
  the source is 576 files and 223,146 lines with many cross-platform and console subsystems,
  broad Windows features and multiple dependencies;
  the job implementation itself is small within that tree
  (`ev-cosca.md:295-413`;
  `val-cosca.md:330-353`).
- C6,
  rating 1,
  high confidence:
  `Apache-2.0` is compatible,
  but `cosca`,
  `thiserror`,
  `log`,
  `zeroize`,
  `backon` and `nix` lack catalog entries,
  and its `windows` 0.62 is below the catalog floor
  (`ev-cosca.md:395-412,416-420`).
- C7,
  rating 4,
  high confidence:
  upstream job integration tests cover `kill_tree`,
  `send_kill_tree`,
  `disarm` and drop over a child and grandchild,
  plus suspended,
  breakaway and creation-flag suites;
  Windows amd64 and arm64 CI and the default Windows x64 checks passed after environment fixes;
  maintenance is active with frequent releases,
  one maintainer and many open issues
  (`val-cosca.md:362-480,790-894`;
  `ev-cosca.md:500-554`).

#### `adk-sandbox` `3.0.0`

- C1,
  rating 4,
  high confidence:
  the stand-in creates a kill-on-close `JobObject`,
  assigns its own process through `JobObject::assign` before children,
  and no process survived any of twelve endings
  (`val-adk-sandbox.md:1034-1049,1079-1216`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran four times with no survivor;
  nested hosts and interactive prompt inputs were not tested
  (`val-adk-sandbox.md:1079-1216,1336-1350`).
- C3,
  rating 2,
  high confidence:
  `JobObject::new` and `JobObject::assign` are public,
  but the crate has no current-process handle helper,
  so the worker needs an external `GetCurrentProcess` declaration and a feature opt-in
  (`ev-adk-sandbox.md:417-459`;
  `val-adk-sandbox.md:1034-1042`).
- C4,
  rating 4,
  high confidence:
  `JobObject` is in-process with no supervisor,
  no stored process number and no shell job-control change
  (`ev-adk-sandbox.md:279-291,709-720`;
  `val-adk-sandbox.md:1034-1049`).
- C5,
  rating 1,
  high confidence:
  the crate is 36 files and 21,941 lines with unconditional `tokio`,
  `adk-core`,
  `serde`,
  `tracing` and `tempfile` dependencies;
  the job module is 599 lines and most of the crate is an unrelated sandbox framework
  (`ev-adk-sandbox.md:175-291,524-539`;
  `val-adk-sandbox.md:761-771`).
- C6,
  rating 1,
  high confidence:
  `Apache-2.0` is compatible,
  but `adk-sandbox`,
  `adk-core`,
  `windows-sys`,
  `thiserror` and other direct dependencies lack catalog entries
  (`ev-adk-sandbox.md:265-278,761-773`).
- C7,
  rating 3,
  high confidence:
  `process_tree_tests` passes on Windows including closing the job ends the whole tree and termination,
  Windows CI runs that step and maintenance is daily and recent;
  the restricted-token and Python failures are outside the consumed surface,
  and the maintainer core is highly concentrated
  (`val-adk-sandbox.md:686-800,1259-1273`;
  `ev-adk-sandbox.md:459-542,543-646`).

#### `firehazard` `0.0.0-2022-09-10`

- C1,
  rating 4,
  high confidence:
  the stand-in creates a kill-on-close job and assigns its own process before children;
  no process survived any of twelve endings
  (`val-firehazard.md:784-817,865-1016`).
- C2,
  rating 3,
  high confidence:
  pipe close,
  normal exit and outside kill each ran four times with no survivor;
  nested hosts and interactive prompt inputs were not tested
  (`val-firehazard.md:865-1016,1132-1145`).
- C3,
  rating 2,
  high confidence:
  the crate exposes `get_current_process`,
  assignment and termination wrappers with no supervisor,
  but they are low-level,
  manual limit and handle work remains and no safe self-assignment helper exists
  (`val-firehazard.md:803-817`;
  `ev-firehazard.md:281-345`).
- C4,
  rating 4,
  high confidence:
  the library is in-process,
  adds no supervisor,
  async runtime or sandbox and changes no shell job control
  (`ev-firehazard.md:347-380`;
  `val-firehazard.md:784-817`).
- C5,
  rating 2,
  high confidence:
  the published crate is 142 files and 9,198 lines with a build script,
  four direct dependencies including `winapi` 0.3 and two same-author crates;
  no prebuilt artifact ships and provenance maps the checksum to the tag
  (`ev-firehazard.md:107-196,347-392`;
  `val-firehazard.md:687-705`).
- C6,
  rating 1,
  high confidence:
  `Apache-2.0 OR MIT` is compatible,
  but `firehazard` and all its direct dependencies lack catalog entries,
  including `winapi` 0.3
  (`ev-firehazard.md:109-196`).
- C7,
  rating 1,
  high confidence:
  eleven unit tests and library checks pass,
  but no test creates a child tree under kill-on-close,
  GitHub Actions reports no workflow runs,
  the default branch has been dormant for twelve months,
  and the published version is a 2022 prerelease with no merged pull requests;
  the doc-test and example failures are outside the job path
  (`val-firehazard.md:617-720,645-647,1082-1112`;
  `ev-firehazard.md:394-499`).

### Score arithmetic

Maximum points:
`5 * 4 + 5 * 4 + 4 * 4 + 4 * 4 + 4 * 4 + 3 * 4 + 3 * 4 = 20 + 20 + 16 + 16 + 16 + 12 + 12 = 112`.
Each normalized score is `earned / 112 * 100`,
rounded to one decimal place for display,
and ranking uses the unrounded fraction.

- `win-custody` `0.1.7`:
  `5*4 + 5*3 + 4*4 + 4*4 + 4*3 + 3*3 + 3*3 = 20 + 15 + 16 + 16 + 12 + 9 + 9 = 97`;
  `97 / 112 * 100 = 86.607...`,
  displayed `86.6`.
- `windows-sys` `0.101.0`:
  `5*4 + 5*3 + 4*2 + 4*4 + 4*4 + 3*3 + 3*3 = 20 + 15 + 8 + 16 + 16 + 9 + 9 = 93`;
  `93 / 112 * 100 = 83.035...`,
  displayed `83.0`.
- `windows` `0.101.0`:
  `5*4 + 5*3 + 4*3 + 4*4 + 4*2 + 3*4 + 3*3 = 20 + 15 + 12 + 16 + 8 + 12 + 9 = 92`;
  `92 / 112 * 100 = 82.142...`,
  displayed `82.1`.
- `win32job` `2.1.0`:
  `5*4 + 5*3 + 4*4 + 4*4 + 4*3 + 3*1 + 3*3 = 20 + 15 + 16 + 16 + 12 + 3 + 9 = 91`;
  `91 / 112 * 100 = 81.25`,
  displayed `81.3`.
- `shep-tree` `0.25.2`:
  `5*4 + 5*3 + 4*3 + 4*4 + 4*3 + 3*2 + 3*3 = 20 + 15 + 12 + 16 + 12 + 6 + 9 = 90`;
  `90 / 112 * 100 = 80.357...`,
  displayed `80.4`.
- `winbelt-core` `0.4.0`:
  `5*4 + 5*3 + 4*4 + 4*4 + 4*2 + 3*1 + 3*1.5 = 20 + 15 + 16 + 16 + 8 + 3 + 4.5 = 82.5`;
  `82.5 / 112 * 100 = 73.660...`,
  displayed `73.7`.
  The C7 low-signal range 1 through 2 gives earned 81 to 84 and normalized `72.3` to `75.0`.
- `prick-exec` `2026.1213.0`:
  `5*4 + 5*3 + 4*3 + 4*4 + 4*2 + 3*1 + 3*2 = 20 + 15 + 12 + 16 + 8 + 3 + 6 = 80`;
  `80 / 112 * 100 = 71.428...`,
  displayed `71.4`.
- `cosca` `0.11.0`:
  `5*4 + 5*3 + 4*2 + 4*4 + 4*1 + 3*1 + 3*4 = 20 + 15 + 8 + 16 + 4 + 3 + 12 = 78`;
  `78 / 112 * 100 = 69.642...`,
  displayed `69.6`.
- `adk-sandbox` `3.0.0`:
  `5*4 + 5*3 + 4*2 + 4*4 + 4*1 + 3*1 + 3*3 = 20 + 15 + 8 + 16 + 4 + 3 + 9 = 75`;
  `75 / 112 * 100 = 66.964...`,
  displayed `67.0`.
- `firehazard` `0.0.0-2022-09-10`:
  `5*4 + 5*3 + 4*2 + 4*4 + 4*2 + 3*1 + 3*1 = 20 + 15 + 8 + 16 + 8 + 3 + 3 = 73`;
  `73 / 112 * 100 = 65.178...`,
  displayed `65.2`.

### Sensitivity

The complete one-at-a-time matrix is:

- Weight raises for equal-default weights:
  no criterion carries the equal-default weight 1;
  the frozen weights are explicit preference weights 5,
  5,
  4,
  4,
  4,
  3 and 3,
  so this test has no inputs.
- Medium-confidence and low-confidence exact ratings moved one step down and up within 0 through 4:
  no exact rating has medium or low confidence;
  this test has no inputs.
- Low-signal range endpoints for `winbelt-core` C7:
  at endpoint 1,
  earned is 81 and normalized is `72.3`;
  at endpoint 2,
  earned is 84 and normalized is `75.0`;
  its midpoint 1.5 gives earned 82.5 and normalized `73.7`.
  `winbelt-core` stays in sixth place at both endpoints,
  between `shep-tree` at 90 and `prick-exec` at 80.
- Aggregate range and order:
  the only range is `winbelt-core` C7 from 81 to 84 earned,
  `72.3` to `75.0` normalized;
  the winner and every adjacent order are unchanged in every defined test.
  This stability does not cover simultaneous multi-input changes.

### Pros and cons for every finalist

- `win-custody` `0.1.7`:
  pros:
  explicit safe `assign_current_process` and kill-on-close limit,
  no extra process,
  one direct dependency matching existing lock versions,
  and strong job and launch tests on Windows CI;
  cons:
  the job handle is leaked after self-assignment,
  the source tree carries wider custody APIs,
  the project is young with zero issue tracker activity,
  and two security tests fail out of the consumed surface.
- `windows-sys` `0.101.0`:
  pros:
  smallest dependency surface with one crate already in the lock,
  direct Win32 declarations with no generated logic in the job module,
  active official maintenance and Windows CI;
  cons:
  raw unsafe FFI and manual `BOOL` and structure handling,
  no upstream job-object test,
  and no catalog entry for `windows-sys`.
- `windows` `0.101.0`:
  pros:
  typed `windows_core::Result` wrappers,
  existing catalog entry and floor fit,
  same active official maintenance and Windows CI;
  cons:
  a 1,875,887-line generated tree,
  six direct dependencies plus default proc macros,
  no lock entry,
  and raw Win32 sequence still needed.
- `win32job` `2.1.0`:
  pros:
  tiny readable safe wrapper,
  built-in `assign_current_process`,
  passing published and tag tests,
  and responsive light maintenance;
  cons:
  `windows` 0.62 below the catalog floor,
  `thiserror` missing from the catalog,
  no safe terminate wrapper or grandchild kill test.
- `shep-tree` `0.25.2`:
  pros:
  small hand-written crate with kill-on-close job tests,
  Windows job assignment on any live handle,
  clean disabled-default dependency surface,
  and active releases;
  cons:
  no current-process handle helper,
  catalog entries missing for several dependencies,
  leaky upstream test cleanup,
  and one-maintainer maintenance.
- `winbelt-core` `0.4.0`:
  pros:
  simple safe `assign_pid` API with no external handle,
  explicit terminate and drop close,
  small job module and full default Windows CI pass;
  cons:
  no upstream job-object tests,
  several direct dependencies and broad `windows` features,
  two catalog floor conflicts,
  and a one-day-old project with empty trackers and low-signal maintenance.
- `prick-exec` `2026.1213.0`:
  pros:
  public kill-on-close job module,
  active workspace with 866 passing tests and Windows CI,
  recent releases and same-day maintenance;
  cons:
  unsafe `Job::assign` needs an external handle,
  `run` would add a supervisor,
  same-author `prick-core` and several dependencies lack catalog entries,
  and no direct job kill-on-close tree test exists.
- `cosca` `0.11.0`:
  pros:
  strongest job-object integration test coverage,
  Windows amd64 and arm64 CI with full default checks passing,
  explicit terminate and drop semantics;
  cons:
  223,146 lines of crate source and many dependency entries missing from the catalog,
  self-assignment contradicts its documented suspended-child sequence,
  the crate still needs an external current-process handle,
  and there are many open issues with one maintainer.
- `adk-sandbox` `3.0.0`:
  pros:
  Windows job tree tests and active daily maintenance,
  Apache-2.0 source,
  and in-process `JobObject` with terminate and drop;
  cons:
  a 21,941-line crate with unconditional `tokio` and `adk-core`,
  no current-process handle helper,
  many dependencies absent from the catalog,
  and maintainer concentration with review-depth concerns.
- `firehazard` `0.0.0-2022-09-10`:
  pros:
  low-level wrappers cover create,
  limits,
  assignment,
  termination and close,
  with a small job subset and no supervisor;
  cons:
  dormant for twelve months with no merged pull requests or Actions runs,
  no job tree tests,
  a 2022 prerelease,
  a build script and old `winapi` 0.3,
  and all dependencies absent from the catalog.

### Complete ranking and adjacent reasons

Ranking by unrounded fraction,
in descending order:

`win-custody`,
`windows-sys`,
`windows`,
`win32job`,
`shep-tree`,
`winbelt-core`,
`prick-exec`,
`cosca`,
`adk-sandbox`,
`firehazard`.

- `win-custody` over `windows-sys`:
  both pass every validation and share C1,
  C2 and C4 ratings;
  `win-custody` gains a full two rating steps on C3 because it supplies safe current-process assignment,
  while `windows-sys` gains one on C5 for its already-locked single dependency;
  under weights 4 and 4 that leaves `win-custody` ahead by 97 to 93.
- `windows-sys` over `windows`:
  `windows-sys` gains two rating steps on C5 from its much smaller generated and dependency surface,
  while `windows` gains one on C3 for typed wrappers and one on C6 for its existing catalog entry;
  the weighted trade is `windows-sys` ahead by 93 to 92.
- `windows` over `win32job`:
  `windows` gains two rating steps on C6 from its catalog fit,
  while `win32job` gains one on C3 for its safe helper and `windows` loses one on C5 for its larger tree;
  the weighted total is `windows` ahead by 92 to 91.
- `win32job` over `shep-tree`:
  `win32job` gains one on C3 from its built-in `assign_current_process`,
  while `shep-tree` gains one on C6 from its cleaner catalog position;
  equal C1,
  C2,
  C4,
  C5 and C7 leave `win32job` ahead by 91 to 90.
- `shep-tree` over `winbelt-core`:
  `shep-tree` gains one on C5,
  one on C6 and 1.5 on C7 from its cleaner dependency surface and tested job behavior,
  while `winbelt-core` gains one on C3 from `assign_pid`;
  weighted totals are `shep-tree` ahead by 90 to 82.5.
- `winbelt-core` over `prick-exec`:
  `winbelt-core` gains one on C3 from `assign_pid` avoiding an external handle,
  while `prick-exec` gains 0.5 on C7 from its active tested workspace;
  equal C1,
  C2,
  C4,
  C5 and C6 leave `winbelt-core` ahead by 82.5 to 80.
- `prick-exec` over `cosca`:
  `prick-exec` gains one on C3 and one on C5 from its small job module,
  compared with `cosca`'s undocumented self-assignment and 223,146-line crate,
  while `cosca` gains two on C7 from its stronger job integration tests and Windows CI;
  weighted totals leave `prick-exec` ahead by 80 to 78.
- `cosca` over `adk-sandbox`:
  both carry large unrelated surfaces and missing self-assignment helpers,
  but `cosca` gains one on C7 from its stronger job-object tests and Windows test breadth;
  weighted totals are `cosca` ahead by 78 to 75.
- `adk-sandbox` over `firehazard`:
  `firehazard` gains one on C5 from its smaller source tree,
  while `adk-sandbox` gains two on C7 from current tests,
  Windows CI and active maintenance;
  weighted totals leave `adk-sandbox` ahead by 75 to 73.

### Confidence and evidence limits for scoring

The top four finalists are separated by narrow margins of one or two earned points,
so the C3,
C5 and C6 ratings rest on direct API,
source size,
dependency and catalog evidence cited in section `Ratings`.
The winner's lead over `windows-sys` is four earned points,
from the C3 self-assignment helper versus the C5 dependency-surface difference.
Every exact rating is high confidence;
the only ranged rating is `winbelt-core` C7,
whose low-signal maintenance evidence does not affect the winner or adjacent order at either endpoint.
Material limits remain the lack of a real interactive PSReadLine prompt cycle,
nested outer job host testing,
console close events,
and validation stand-ins in place of the shipped worker,
as recorded in section `Evidence limits and what was not done`.

## Recommendation output

- Recommendation:
  `win-custody` `0.1.7`,
  97/112 = 86.6,
  runner-up `windows-sys` `0.101.0`,
  93/112 = 83.0.
  This is a non-final,
  unapproved recommendation for the owner to accept or reject.
- Ranking:
  `win-custody`,
  `windows-sys`,
  `windows`,
  `win32job`,
  `shep-tree`,
  `winbelt-core`,
  `prick-exec`,
  `cosca`,
  `adk-sandbox`,
  `firehazard`,
  in descending score order.
- Confidence and stability:
  every defined one-at-a-time sensitivity test preserves the winner and the complete adjacent order,
  including both endpoints of the `winbelt-core` C7 low-signal range;
  stability does not cover simultaneous multi-input changes.
- Terminal result:
  a validated and stable recommended candidate exists,
  so no no-recommendation terminal outcome applies.
  Discovery remains saturated with at least two screening survivors,
  and every finalist passed validation with its recorded failures proven outside the claimed or consumed surface.
- Adoption boundary:
  recommendation is not adoption.
  No product code,
  dependency,
  configuration or decision record changed by this report or this scoring run.
  A separate action request is required before writing a decision record or integrating `win-custody`.
- Completion:
  the project declares completion (rule `SGO`);
  this report remains unapproved and non-final until accepted.

[validation folder]: tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation
[evidence folder]: tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.targeted-evidence
[adoption record]: ../../package/async-prompt/cli/doc/the-windows-crate-makes-the-job-object-the-worker-holds.md
