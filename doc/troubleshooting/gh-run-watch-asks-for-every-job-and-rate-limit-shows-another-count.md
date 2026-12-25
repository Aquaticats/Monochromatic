# gh 2.108.0 `gh run watch` spends the hourly REST budget one job annotation at a time, and `gh api rate_limit` reports another count

**Written by Claude** on 2026-12-25,
not approved and not final:
the owner has given no acceptance,
rejection or edits,
and only this agent has run the measurements.
Still open:
nothing is filed upstream,
and the reason `gh api rate_limit` reports a different count is not known.

`gh version 2.108.0 (2026-12-16)`
(tag `v2.108.0`,
commit `2f28d66fec4786d7e0fe6e549407932b73435b81`) polls a run and reads one annotation endpoint per job per refresh.
On a run of 36 jobs that is about 39 REST calls per refresh,
so a single watch at the default interval spends the 5,000-request hourly budget in about 25 minutes at the measured pace.
When the calls begin to be refused,
the `X-Ratelimit-*` headers show 5,000 used and 0 remaining,
while `gh api rate_limit` reports a smaller count in another window,
so that endpoint cannot tell whether the next call will be refused.

## Symptom

On 2026-12-25 (all times UTC) the account of this repository was refused every API call:

- From 09:42 to 09:48:59 every call answered `HTTP 403`,
  `API rate limit exceeded for user ID ...`,
   with `X-Ratelimit-Limit: 5000`,
  `X-Ratelimit-Remaining: 0`,
  `X-Ratelimit-Used: 5000`,
  `X-Ratelimit-Resource: core`
  and `X-Ratelimit-Reset` at 09:48:59.
   Calls worked again at 09:49:48.
- At 09:47:51,
   in the middle of those refusals,
   `gh api rate_limit` reported the same `core` resource as 179 of 5000 used,
   resetting at 10:02:32.
- After recovery,
   three `gh api rate_limit` calls in a row each reported 190 used and a reset at 10:02:32,
   while the headers of a real call (`gh api --include user`) reported 64,
   66 and 70 used with a reset at 10:49:06.

What had spent the 5,000:
one script that fetched about 3,300 job logs,
one call each,
and two `gh run watch` processes on runs of 36 jobs,
about 798 calls over 21 refreshes as their users counted.
A watch whose refresh meets a refused call stops on that error;
that exit path is recorded in
[`gh-run-watch-exit-status-conflates-failures.md`](gh-run-watch-exit-status-conflates-failures.md).

The same disagreement was still there on the morning of that day,
measured in one shell command on 2026-12-25:

- the headers of `gh api --include --silent user` said `X-Ratelimit-Used: 320`,
   `X-Ratelimit-Remaining: 4680`,
   `X-Ratelimit-Reset: 1798195746`
   (`2026-12-25T10:49:06Z`);
- `gh api rate_limit --jq '.resources.core'` said `"used":19`,
   `"remaining":4981`,
   `"reset":1798196596`
   (`2026-12-25T11:03:16Z`).

Other sessions and processes use the same account,
so the exact gap moves from moment to moment,
but the endpoint count sat about 300 below the header count and in a different window.

## Root cause

### One refresh asks for the run, the workflow, the jobs and every job's annotations

All cli/cli citations are against commit `2f28d66fec4786d7e0fe6e549407932b73435b81`,
tag `v2.108.0`,
fresh shallow clone of 2026-12-25.

`watchRun` loops until the run reports `completed`,
calling `renderRun` once per refresh and then sleeping the interval
([`pkg/cmd/run/watch/watch.go:183-208`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L183-L208)):

```go
// pkg/cmd/run/watch/watch.go:183-208
	for run.Status != shared.Completed {
		// Write to a temporary buffer to reduce total number of fetches
		run, err = renderRun(out, *opts, client, repo, run, prNumber, annotationCache)
		...
		time.Sleep(duration)
	}
```

Before the loop,
`watchRun` reads the run once more
([`watch.go:146`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L146)):

```go
// pkg/cmd/run/watch/watch.go:146
		run, err = shared.GetRun(client, repo, runID, 0)
```

`GetRun` is two REST requests,
not one:
the run,
then its workflow by ID
([`pkg/cmd/run/shared/shared.go:559-592`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/shared/shared.go#L559-L592)):

```go
// pkg/cmd/run/shared/shared.go:576,588
	err = client.REST(repo.RepoHost(), "GET", u.String(), nil, &result)
	...
	// Set name to workflow name
	workflow, err := workflowShared.GetWorkflow(client, repo, result.WorkflowID)
```

`GetWorkflow` is itself a REST request for `repos/<owner>/<repo>/actions/workflows/<id>`
([`pkg/cmd/workflow/shared/shared.go:161-171`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/workflow/shared/shared.go#L161-L171)):

```go
// pkg/cmd/workflow/shared/shared.go:168
	if err := client.REST(repo.RepoHost(), "GET", path.String(), nil, &workflow); err != nil {
```

`renderRun` then reads the run again,
then the job list,
then the annotations of every job
([`pkg/cmd/run/watch/watch.go:236-276`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L236-L276)):

```go
// pkg/cmd/run/watch/watch.go:241,246,255-276
	run, err = shared.GetRun(client, repo, fmt.Sprintf("%d", run.ID), 0)
	...
	jobs, err := shared.GetJobs(client, repo, run.ID, safeurl.NewImmutableSafeURL(run.JobsURL), 0)
	...
	for _, job := range jobs {
		if as, ok := annotationCache[job.ID]; ok {
			annotations = as
			continue
		}

		as, err := shared.GetAnnotations(client, repo, job)
		...
		annotations = append(annotations, as...)

		if job.Status != shared.InProgress {
			annotationCache[job.ID] = annotations
		}
	}
```

`GetJobs` requests `per_page=100` and follows `Link: rel="next"`,
so a run of up to 100 jobs costs one request
([`pkg/cmd/run/shared/shared.go:487-520`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/shared/shared.go#L487-L520)):

```go
// pkg/cmd/run/shared/shared.go:502,510-518
		query.Set("per_page", "100")
	...
	for jobsPath.String() != "" {
		var resp JobsPayload
		next, err := client.RESTWithNext(repo.RepoHost(), http.MethodGet, jobsPath.String(), nil, &resp)
		...
		jobsPath = safeurl.NewImmutableSafeURL(next)
	}
```

`GetAnnotations` is one REST request per job,
`GET repos/<owner>/<repo>/check-runs/<job id>/annotations`
([`pkg/cmd/run/shared/shared.go:282-292`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/shared/shared.go#L282-L292)):

```go
// pkg/cmd/run/shared/shared.go:285,290
	path, err := safeurl.JoinPath("repos", repo.RepoOwner(), repo.RepoName(), "check-runs", strconv.FormatInt(job.ID, 10), "annotations")
	...
	err = client.REST(repo.RepoHost(), "GET", path.String(), nil, &result)
```

The cache only stores annotations for a job that has left `in_progress`,
so each refresh still asks once for every job that is still running,
and once for every completed job it has not seen completed yet.
An earlier count read one refresh as "the run,
its jobs and the annotations of every job",
38 calls on a 36-job run and 798 for 21 refreshes;
the source adds the workflow read,
which one `GetRun` does every time,
so a refresh there is 39 calls and 21 refreshes are 819.
Section `Verification` shows that workflow read in the request trace.

### How many calls one refresh makes, and how long the budget lasts

With `J` jobs in the run,
one refresh is `1` run request,
`1` workflow request,
`ceil(J/100)` job-list requests
and one annotation request for each job not yet cached.
For a run of 36 jobs whose jobs are still running that is `2 + 1 + 36 = 39` REST requests per refresh,
plus the `2` requests of the `GetRun` before the loop.

The interval defaults to three seconds
([`pkg/cmd/run/watch/watch.go:23`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L23)):

```go
// pkg/cmd/run/watch/watch.go:23
const defaultInterval int = 3
```

and both flags are plain integer flags with no range check
([`pkg/cmd/run/watch/watch.go:102-103`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L102-L103)):

```go
// pkg/cmd/run/watch/watch.go:102-103
	cmd.Flags().BoolVar(&opts.Compact, "compact", false, "Show only relevant/failed steps")
	cmd.Flags().IntVarP(&opts.Interval, "interval", "i", defaultInterval, "Refresh interval in seconds")
```

The watch sleeps the interval after each refresh's requests finish,
so a refresh takes the interval plus the time its requests take.
Measured in this repository's session on 2026-12-25,
one refresh of a 17-job run took 23 requests averaging 222 ms each,
about 5 s of requests.
At that pace a 36-job run's refresh takes about 8.7 s of requests plus 3 s of sleep,
about 11.7 s,
so one hour holds about 308 refreshes,
about 12,000 calls.
Even ignoring request time,
1,200 refreshes an hour are 46,800 calls.
The 5,000-request budget is gone at refresh 128,
about 25 minutes into the watch at the measured pace (6.4 minutes if request time is ignored).

GraphQL is a separate budget:
`watchRun` calls `shared.PullRequestForRun` once before the loop
([`watch.go:161`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L161)),
which is one `POST /graphql`.
When the run's branch has a matching pull request and `gh` was started by an agent,
`watchRun` also prints an `gh event listen` hint
([`watch.go:166-170`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L166-L170)),
whose capability check is `GET /event-subscriptions?per_page=1`
([`pkg/cmd/event/shared/hint.go:59`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/event/shared/hint.go#L59),
[`internal/featuredetection/feature_detection.go:631-647`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/internal/featuredetection/feature_detection.go#L631-L647)),
one more counted core request per watch start.

### Why `gh api rate_limit` shows another count

GitHub's documentation says the response headers are the authoritative count
and that the endpoint can disagree
([rate limits for the REST API](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api?apiVersion=2026-03-10#:~:text=Because%20GitHub%20processes%20API%20requests%20in%20multiple%20regions)):

> Because GitHub processes API requests in multiple regions,
> rate limit values can vary from one response to the next based on the location handling the request.
> For example,
> `x-ratelimit-remaining` may be higher on a later response than on an earlier one within the same rate limit window.
> The `x-ratelimit-*` headers are the authoritative source for your current rate limit status and may differ from values reported by the `GET /rate_limit` endpoint.
> If the two disagree,
> rely on the response headers.

The endpoint is an overview that does not itself count against the primary limit
([rate limits, checking the status](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api?apiVersion=2026-03-10#:~:text=Calling%20this%20endpoint%20does%20not%20count%20against%20your%20primary%20rate%20limit),
[rate limit endpoints](https://docs.github.com/en/rest/rate-limit/rate-limit?apiVersion=2026-03-10#:~:text=Accessing%20this%20endpoint%20does%20not%20count%20against%20your%20REST%20API%20rate%20limit)):

> Calling this endpoint does not count against your primary rate limit,
> but it can count against your secondary rate limit.

> Accessing this endpoint does not count against your REST API rate limit.

One authenticated user has one budget shared across credentials
([rate limits, authenticated users](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api?apiVersion=2026-03-10#:~:text=All%20of%20these%20requests%20count%20towards%20your%20personal%20rate%20limit)):

> All of these requests count towards your personal rate limit of 5,000 requests per hour.

and requests authenticated as a user share that budget across credentials
([rate limit endpoints](https://docs.github.com/en/rest/rate-limit/rate-limit?apiVersion=2026-03-10#:~:text=Requests%20authenticated%20as%20a%20user%20share%20the%20user%27s%20rate%20limit%20across%20credentials)):

> Requests authenticated as a user share the user's rate limit across credentials.

What is **not** known is why the endpoint reported 19 used and a reset at `2026-12-25T11:03:16Z`
while a call in the same command reported 320 used and a reset at `2026-12-25T10:49:06Z`,
and why during the refusals it reported 179 used and 190 used,
with a reset 14 minutes later than the headers' reset.
The server that computes it is GitHub's own and its source is closed,
so the documentation's multiple-region note is the nearest explanation and not a proof of the mechanism.
The endpoint's count neither matched the headers' count nor moved with the refused calls:
it reported 190 while the headers reported 64 to 70 in the incident,
and 19 while the headers reported 320 here,
so it must not be read as remaining budget.

## Verification

Versions under test:

- `gh version 2.108.0 (2026-12-16)`.
- cli/cli tag `v2.108.0`,
  commit `2f28d66fec4786d7e0fe6e549407932b73435b81`,
  cloned 2026-12-25 with `gh repo clone cli/cli cli-cli -- --depth 1 --branch v2.108.0` into this run's scratch folder.

The harness is the real `gh` binary with `GH_DEBUG=api` writing its request trace to a file,
which is then filtered of every line containing `authorization`,
`token` or `cookie` before being read
(`GH_DEBUG` prints the token header,
so the filtered copy is the only copy read).

### Catalog: `gh run watch` on a run with jobs still in progress

```sh
# shell: one refresh of a 17-job run, then the 600 s sleep is cut by timeout
cd <worktree> && GH_DEBUG=api timeout 25 gh run watch 51766965007 --interval 600 2>trace.log
```

Observed requests,
in order:

- `GET /repos/<owner>/<repo>/actions/runs/51766965007?exclude_pull_requests=true`
- `GET /repos/<owner>/<repo>/actions/workflows/443130787`
- `POST /graphql` (`PullRequestForRun`)
- `GET /repos/<owner>/<repo>/actions/runs/51766965007?exclude_pull_requests=true`
- `GET /repos/<owner>/<repo>/actions/workflows/443130787`
- `GET /repos/<owner>/<repo>/actions/runs/51766965007/jobs?per_page=100`
- `GET /repos/<owner>/<repo>/check-runs/<job id>/annotations` for 17 jobs

That is 22 core requests plus one GraphQL request,
and the first refresh alone made 20 of them (1 run,
1 workflow,
1 jobs,
17 annotations).
The job list answered `"total_count": 17` and 6 jobs were `in_progress` at the time:
the 17 annotation reads happen for every job not yet in `annotationCache`,
not only for the in-progress ones.

### Catalog: `gh run watch` on a run with no jobs yet, and on a completed run

```sh
# shell: pending run with no jobs yet; one refresh, then killed by timeout
cd <worktree> && GH_DEBUG=api timeout 15 gh run watch 51768232572 --interval 600 2>trace.log
```

Requests:
the initial run and workflow,
`POST /graphql`,
`GET /event-subscriptions?per_page=1` (the agent hint's capability check),
then the refresh's run,
workflow and jobs.
No annotation request,
because the job list was empty.
6 core requests plus one GraphQL request.

```sh
# shell: a run that had already completed
cd <worktree> && GH_DEBUG=api gh run watch 51768159901 --interval 600 2>trace.log
```

Requests:
the run and its workflow only,
then the command prints `has already completed with 'cancelled'` and exits.
2 core requests.

### Catalog: `gh run view <id> --json status` in a loop

```sh
# shell: one poll of a run's status
cd <worktree> && GH_DEBUG=api gh run view 51766965007 --json status
# {"status":"in_progress"}
```

Requests:
`GET .../actions/runs/51766965007?exclude_pull_requests=true`,
`GET .../actions/workflows/443130787`,
and (because `gh` was started by an agent and the run was not completed) `POST /graphql` for `PullRequestForRun`.
That is 2 core requests plus one GraphQL request per poll,
because `GetRun` reads the workflow on every call,
while `--json status` does not ask for `jobs`
([`pkg/cmd/run/view/view.go:478-487`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/view/view.go#L478-L487)):

```go
// pkg/cmd/run/view/view.go:478-487
func shouldFetchJobs(opts *ViewOptions) bool {
	if opts.Prompt {
		return true
	}
	if opts.Exporter != nil {
		if slices.Contains(opts.Exporter.Fields(), "jobs") {
			return true
		}
	}
	return false
}
```

### Catalog: a conditional request

Two calls to the same run URL,
the second carrying the `ETag` of the first as `If-None-Match`:

```sh
# shell: the second call carries the ETag read from the first call's response
gh api --include --silent 'repos/{owner}/{repo}/actions/runs/51766965007'
gh api --include --silent --header 'If-None-Match: <the ETag from the first call>' \
  'repos/{owner}/{repo}/actions/runs/51766965007'
```

Observed on 2026-12-25:

```text
== call 1: plain GET
HTTP/2.0 200 OK
Etag: W/"e001015c..."
X-Ratelimit-Remaining: 4624
X-Ratelimit-Used: 376
== call 2: with If-None-Match, same URL, immediately
HTTP/2.0 304 Not Modified
X-Ratelimit-Remaining: 4622
X-Ratelimit-Used: 378
== call 3: plain GET again
HTTP/2.0 200 OK
X-Ratelimit-Remaining: 4621
X-Ratelimit-Used: 379
```

The second call answered `304 Not Modified` while carrying the first call's ETag in `If-None-Match`,
and GitHub's documentation says a correctly authorized conditional request answered 304 does not count.
This trace cannot show the count staying still on its own,
because other processes of the same account spent calls between the two calls:
the count rose by one or two between calls only about a second apart,
while call 3,
a counted 200,
raised it by one exactly.
The claim that the 304 is free rests on the documentation quoted in `Verified workarounds`,
not on these three header lines.

### Catalog: the endpoint against the headers

```sh
# shell: one header read and one endpoint read in the same command
gh api --include --silent user | grep -iE '^(HTTP|x-ratelimit)'
gh api rate_limit --jq '.resources.core'
```

Observed on 2026-12-25:

```text
HTTP/2.0 200 OK
X-Ratelimit-Limit: 5000
X-Ratelimit-Remaining: 4680
X-Ratelimit-Reset: 1798195746
X-Ratelimit-Resource: core
X-Ratelimit-Used: 320
---
{"limit":5000,"remaining":4981,"reset":1798196596,"used":19}
```

## Verified workarounds

Each workaround states what it saves and what it costs.

### `gh run watch <id> --interval <seconds>`

The interval flag sets the pause between refreshes
([`pkg/cmd/run/watch/watch.go:103`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L103)).
Cost per refresh is unchanged:
`2 + ceil(J/100) +` uncached jobs,
so 39 calls for a 36-job run with jobs running.

- `--interval 60` gives 60 refreshes an hour,
   about 2,340 calls an hour for that run,
   just under half the hourly budget.
- `--interval 600` gives 6 refreshes an hour,
   about 234 calls an hour,
   and costs up to ten minutes of delay in noticing a finished run.
- `--interval 0` or a negative value makes `time.Sleep` return at once,
   so the watch asks as fast as the requests return.
   The flag has no lower bound;
   never use a non-positive interval.

Tradeoffs:
you wait longer to see a failure,
and the interval is a fixed pause after each refresh,
so the real period is the interval plus the requests' own time.
Passing a small interval does not reduce the per-refresh calls,
only the frequency.

### `--compact` does not ask for less

The compact flag only chooses the renderer
([`pkg/cmd/run/watch/watch.go:286-287`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L286-L287)):

```go
// pkg/cmd/run/watch/watch.go:286-287
	if opts.Compact {
		fmt.Fprintln(out, shared.RenderJobsCompact(cs, jobs))
```

`renderRun` runs the same requests before it gets to that branch,
so `gh run watch --compact` spends the same calls as without it.

### `gh run view <id> --json status` in a loop, with a long pause

One poll costs 2 core requests (run and workflow)
plus one GraphQL request when `gh` is started by an agent and the run is still going.
At one poll a minute that is 120 core calls an hour;
at one poll every five minutes,
24 calls an hour.

Tradeoffs:
`status` alone is computed from the least advanced job and can regress
([cli/cli#13972](https://github.com/cli/cli/issues/13972),
as recorded in [`gh-run-watch-exit-status-conflates-failures.md`](gh-run-watch-exit-status-conflates-failures.md)).
A completed run needs one more look with `--json=status,conclusion` to learn the verdict.
The workflow read is part of every `GetRun`,
so the two calls are not avoidable through `gh run view`.
Each poll also prints nothing about individual jobs.

### One `gh api` call on the run URL, with `If-None-Match`

Cheaper than `gh run view` because it drops the workflow read:
`gh api repos/{owner}/{repo}/actions/runs/<id> --jq .status` is one request.
Add `If-None-Match` with the `ETag` from the previous answer and the answer becomes
`304 Not Modified` while the run has not changed.
GitHub's documentation says that answer is not counted
([best practices for the REST API](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api?apiVersion=2026-03-10#:~:text=Making%20a%20conditional%20request%20does%20not%20count%20against%20your%20primary%20rate%20limit%20if%20a%20304%20response%20is%20returned)):

> Making a conditional request does not count against your primary rate limit if a `304` response is returned and the request was made while correctly authorized with an `Authorization` header.
> This makes conditional requests especially useful when you poll an endpoint,
> because each `304 Not Modified` response is fast and does not use your rate limit.

and it recommends it for polling
([best practices, avoid polling](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api?apiVersion=2026-03-10#:~:text=Make%20authenticated%20conditional%20requests,%20so%20that%20unchanged%20data%20does%20not%20count%20against%20your%20primary%20rate%20limit)):

> Make authenticated conditional requests,
> so that unchanged data does not count against your primary rate limit.

Tradeoffs:
the caller keeps the ETag and sends it back;
every change to the run (new job,
status move) is a 200 and counts one call;
the request is still sent,
so an unchanged poll costs a round trip but no budget;
and only a correctly authorized request is covered,
so an unauthenticated call does not get the saving.
The endpoint count to consult is the header,
not `gh api rate_limit`.

### `gh event listen` for pull request checks

`gh run watch --help` names this instead of polling
([`pkg/cmd/run/watch/watch.go:66-70`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/run/watch/watch.go#L66-L70)):

```go
// pkg/cmd/run/watch/watch.go:66-70
			This command polls the run. To wait for the workflow runs of a pull request on `github.com` to
			finish without polling, use `gh event listen` with the
			`com.github.pull_request.check_suite.status.changed.v1` event instead. Each check suite, such as a
			workflow run, sends its own event when it completes. Changes made before the listener starts are not
			reported, so read the checks once it is listening.
```

Cost:
a subscription create or reuse and one stream open,
not a poll per interval;
then one `gh pr checks` read after each event.
Tradeoffs:
events exist only for pull requests on `github.com`,
not on GitHub Enterprise Server or GHE.com
([`pkg/cmd/event/listen/listen.go:119`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/event/listen/listen.go#L119));
subscriptions expire after 24 hours and each account has a limited number of them
([`listen.go:113-115`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/event/listen/listen.go#L113-L115));
events are live only and changes made before the stream starts are missed
([`listen.go:117`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/event/listen/listen.go#L117));
and an event can be delivered more than once.

### One program that asks for everybody and writes a file

Instead of one poller per waiter,
run one small program that asks once per interval for all the runs being waited on and writes their state to a file
under this run's scratch folder;
waiters read the file and call no API at all.

Shape:

- one `gh api 'repos/{owner}/{repo}/actions/runs?status=in_progress&per_page=100'` for all watched runs;
- one `.../runs/<id>/jobs?per_page=100` per watched run whose jobs are needed;
- an atomic write (temporary name and then `mv`).

At an interval of 30 s with two watched runs that is 3 calls a poll,
360 calls an hour in place of two watches' 93,600,
or 24 calls an hour at an interval of 300 s.

Tradeoffs:
one more program and a file to keep alive and clean up;
waiters see the state at the poller's interval,
not sooner;
the poller's own `gh api` calls still count one each;
a run's conclusion is not in the list filter,
so a completed run needs one read of its run URL.

## What does not work

- **Trusting `gh api rate_limit` as the budget left.**
   GitHub's documentation names the `X-Ratelimit-*` headers as authoritative
   and says the endpoint may differ from them.
   In the incident the endpoint reported 179 used while every call was refused,
   and here it reported 19 used while the headers reported 320.
- **`gh run watch --compact` to save calls.**
   It changes only the renderer;
   the run,
   workflow,
   jobs and annotations reads happen before it.
- **`gh run watch` at its default interval on a run with jobs running.**
   39 calls per refresh for 36 jobs,
   so the 5,000 budget is gone within the first half hour at the measured pace,
   and much sooner if request time is ignored.
- **`gh run view <id> --json status` at a short interval.**
   It is still 2 core calls per look (run and workflow),
   2,400 calls an hour if looped every three seconds.
- **`gh api --cache <duration>` as a proven saving.**
   Two calls with `gh api --cache 1h` to the same run URL both reached the server
   and both answered `200 OK` (the second took 9.0 ms instead of 829.5 ms),
   so the cache header gh adds did not turn the second into a `304`.
   Whether GitHub counts that cached answer is not established here,
   and the documentation's non-counting promise is written for `304` responses to conditional requests.
- **`--interval 0` or a negative interval.**
   `time.ParseDuration` accepts them and `time.Sleep` returns at once,
   so the watch refreshes as fast as its requests return.
   The flag carries no lower bound.
- **Reading the endpoint's count as evidence that the budget reset.**
   Three endpoint reads in a row reported 190 used with the same reset time,
   while calls were still being counted against the header's window.
   The endpoint showed a reset 14 minutes later than the header's reset.

## Upstream filing decision

Nothing is filed.
The numbered constraints of this section record why,
so a later session can check them again if upstream signal changes.

Duplicate and prior-art search,
run 2026-12-25 with raw `gh api -X GET search/issues -f q='<query>'` requests (not `gh search`,
for the reason in [`gh-search-rate-limit.md`](gh-search-rate-limit.md)):

- `repo:cli/cli "run watch" rate limit` returned `#8637` (`gh auth status` JSON output)
   and PR `#3324` (`gh run watch`);
   neither is this.
- `repo:cli/cli "run watch" annotations` returned 13 results;
   the nearest are `#15186` (open,
   `gh run watch` drops annotations for jobs queued on the first poll),
   PR `#15221` (closed,
   not merged,
   `run watch: cache per-job annotations only after completion`),
   `#8842` (annotations permissions for `gh run watch`),
   and PR `#9113` (annotation errors handled gracefully in watch).
- `repo:cli/cli "gh run watch" "rate limit"` returned only PR `#3324`.
- `repo:cli/cli "run watch" api calls` returned 8 results,
   none about the watch's request count;
   the nearest are `#15113` (agent hint opt-out) and PR `#15223` (show the hint only when subscriptions are enabled).

The per-job annotation cache problem is already tracked in open `#15186`,
which names both the `annotations = as` overwrite and the caching of queued jobs;
its fix in PR `#15221` was closed without merging.
The rate-limit cost of the watch has no issue and no duplicate.

The 6-constraint check:

1. **Is it really upstream's fault?**
   Not for the budget exhaustion as a defect:
   `gh run watch --help` says "This command polls the run" and names `gh event listen` to avoid polling,
   so polling and its cost are deliberate and documented.
   The avoidable part is that `GetRun` reads the workflow on every refresh and
   that annotations for jobs other than completed ones are re-read each refresh (tracked in `#15186`).
   As a defect the rate-limit cost fails this constraint.
2. **Can upstream fix it?**
   Yes.
   Caching annotations per job (the shape of PR `#15221`),
   not re-reading the workflow per refresh (or using a conditional request),
   and a warning or a larger default interval are all ordinary changes in `watch.go` and `shared.go`.
3. **Are they supporting this use case?**
   Polling to wait for a run is supported,
   but the help text directs non-polling waiting to `gh event listen`
   for pull request checks on `github.com`.
   So the use case of waiting is supported and the cost is not a goal by itself.
4. **Would the repo welcome our contribution?**
   Issues are welcome for all contributions;
   external pull requests are accepted only for issues labelled `help wanted` with explicit Acceptance Criteria
   ([`.github/CONTRIBUTING.md:5,15,19-22`](https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/.github/CONTRIBUTING.md#:~:text=We%20accept%20external%20pull%20requests%20only%20for%20issues%20labelled)).
   No ban on AI-assisted filings was found in `.github/CONTRIBUTING.md`,
   `.github/ISSUE_TEMPLATE/` or `.github/PULL_REQUEST_TEMPLATE.md`;
   the pull request template asks an AI agent to answer the "Who wrote this" section honestly.
5. **Will they likely fix it?**
   Not established this session:
   no maintainer statement about the watch's request count was found in this section's searches,
   and `#15186` shows the annotation code has had attention,
   with its fix PR closed unmerged.
6. **Has a minimal fix been prototyped?**
   No.
   The skill's auto-prototype trigger is constraints 1 to 5 all holding or sorta-holding;
   constraint 1 does not hold for the rate-limit cost as a defect,
   and constraint 5 is not established,
   so no prototype was made and no re-evaluation was needed.

Because constraint 1 fails and constraints 5 and 6 are not met,
there is no fileable draft.
The draft that ends this section is the starting point if a later session finds upstream signal that changes constraint 1.

~~~text
do not file as-is

Title: gh run watch spends about 39 REST calls per refresh on a 36-job run

`gh run watch` at its default 3 s interval reads the run, its workflow, its jobs and one
annotations request per job on every refresh. On a run of 36 jobs with jobs still running
that is 39 core REST calls per refresh, about 12,000 calls an hour at the measured pace,
and the 5,000-request hourly budget is spent after refresh 128. The response headers show
the spend while `gh api rate_limit` reports a lower count in another window, so the endpoint
misleads anyone checking their budget.

Reproduction: `gh run watch <run id> --interval 600` under `GH_DEBUG=api` on a run with
several jobs, and count the `GET` lines in one refresh. For a 17-job run one refresh made
20 core requests (1 run, 1 workflow, 1 jobs list, 17 annotations).

Suggested fix: cache annotations per job and stop re-reading the workflow on every refresh
(see the shape of closed PR #15221), and consider a larger default interval or a warning
when the run has many jobs.
~~~

Risk to the poster,
should a later session decide to file:
filing puts a person's GitHub account in front of maintainers we do not know,
some repositories run trust or blocklist systems that can follow an account to unrelated projects,
and an agent-written report judged low-effort is exactly what such systems are for.
Filing is the account owner's decision,
not something this document or an agent settles.

## Where this repository uses `gh run watch`

- [`doc/troubleshooting/gh-run-watch-exit-status-conflates-failures.md`](gh-run-watch-exit-status-conflates-failures.md):
   a waiter reading `--exit-status` as the run's verdict.
- [`doc/troubleshooting/github-cli-run-watch-tls-timeout.md`](github-cli-run-watch-tls-timeout.md):
   watch processes failing with a TLS handshake timeout.
- [`doc/troubleshooting/github-actions-cli-git-performance-trigger-scope.md`](github-actions-cli-git-performance-trigger-scope.md):
   watching a performance run.
- [`doc/planning/one-release-each-batch-2026-11.md`](../planning/one-release-each-batch-2026-11.md):
   `gh run watch <run id> --exit-status` in the release waits.
- [`doc/runbook/release-the-ide.md`](../runbook/release-the-ide.md) and
   [`doc/runbook/release-the-music-player.md`](../runbook/release-the-music-player.md):
   `gh run watch <run id>` after `gh run list`.
- [`doc/runbook/publish-npm-package-first-time.md`](../runbook/publish-npm-package-first-time.md):
   `gh run watch <id> --exit-status`.
- [`doc/handover/slint-ide-0x.md`](../handover/slint-ide-0x.md):
   bounded background `gh run watch`.
- [`doc/audit/tech-depot-complete-ci-trial-vet-2026-10-18.md`](../audit/tech-depot-complete-ci-trial-vet-2026-10-18.md):
   local watch processes meeting a TLS handshake timeout.
- [`package/crate-release/cli/README.md`](../../package/crate-release/cli/README.md):
   the release waiter documents why it reads the run instead of using `gh run watch --exit-status`.
