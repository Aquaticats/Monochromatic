# gh 2.108.0 `issue list` with `--search` or `--label` prints `[]` and exits 0 under a repository's former owner

**Written by Claude** on 2026-12-24,
not approved and not final:
the owner has given no acceptance,
rejection or edits.
No person has re-run the measurements.
Still open:
the upstream comment drafted in "Upstream filing decision" is not posted.

## Symptom

This repository moved from `Aquaticat/Monochromatic` to `Aquaticats/Monochromatic`,
an organization,
on 2026-10-15
(`doc/planning/pi-goal-stop-hook.md:4`).
On 2026-12-24 a search under the former name found nothing and reported success:

```sh
# shell: the same searches under the former and the present name
gh issue list -R Aquaticat/Monochromatic --state all --search compareBy --limit 5 --json number
# []                                             exit 0
gh issue list -R Aquaticats/Monochromatic --state all --search compareBy --limit 5 --json number
# [{"number":671},{"number":665},{"number":659}]  exit 0
gh issue list -R Aquaticat/Monochromatic --state all --label enhancement --limit 3 --json number
# []                                             exit 0
gh pr list -R Aquaticat/Monochromatic --state all --search fix --limit 3 --json number
# []                                             exit 0
```

Without `--json`,
a terminal shows `no issues match your search in Aquaticat/Monochromatic`
and a pipe gets nothing at all.
Both exit 0,
and nothing says that the repository has moved.
Someone who looks for an existing report under the former name finds none,
and files a duplicate.

The former name gets into a command in these ways:

- It is written out,
  in `-R`,
  `--repo` or `GH_REPO`.
  The search is then empty in a terminal and in a pipe.
- It comes from a clone whose remote still holds it,
  with no `-R`.
  The search is then empty in a pipe,
  a script or an agent's shell,
  and finds the issues in a terminal:

```sh
# shell: in a clone whose origin holds the former name
gh issue list --state all --search compareBy --limit 5 --json number | cat
# []
gh issue list --state all --search compareBy --limit 5 --json number
# [{"number":671},{"number":665},{"number":659}]   (standard input and output both a terminal)
```

## Root cause

The source is gh at tag `v2.108.0`.
GitHub's server is closed,
so its half of the cause rests on the answers it gave.

### GitHub follows the move for a repository lookup and not for a search

One request asked both on 2026-12-24:

```sh
# shell: one GraphQL request with a repository lookup and two searches
gh api graphql -f query='query {
  repository(owner: "Aquaticat", name: "Monochromatic") { nameWithOwner }
  former: search(type: ISSUE, query: "repo:Aquaticat/Monochromatic compareBy", first: 1) { issueCount }
  present: search(type: ISSUE, query: "repo:Aquaticats/Monochromatic compareBy", first: 1) { issueCount }
}'
```

```jsonc
// answer of api.github.com, 2026-12-24
{"data":{"repository":{"nameWithOwner":"Aquaticats/Monochromatic"},
  "former":{"issueCount":0},"present":{"issueCount":3}}}
```

GitHub documents that
["All links to the previous repository location are automatically redirected to the new location"][docs-redirect];
that page does not mention search.
REST search for issues,
pull requests and commits refuses the former name instead,
with HTTP 422:

```text
The listed users and repositories cannot be searched either because the resources do not exist or you do not have permission to view them.
```

### gh takes the name as given, unless it can prompt

1.  `-R`,
    `--repo` and `GH_REPO` are parsed as written,
    with no request
    ([`repo_override.go`][override]):

    ```go
    // pkg/cmdutil/repo_override.go:79-82
    if override != "" {
    	return func() (ghrepo.Interface, error) {
    		return ghrepo.FromFullName(override)
    	}
    ```

2.  Without them,
    `issue` and `pr` commands resolve the clone's remotes
    ([`default.go`][smart]).
    A choice recorded by `gh repo set-default` comes first
    ([`context.go`][resolved]),
    though a recorded `base` still reads the remote's name.
    With no choice recorded,
    gh stops at the first remote,
    as written,
    when it cannot prompt
    ([`context.go`][first]):

    ```go
    // context/context.go:83-86
    if !io.CanPrompt() {
    	// we cannot prompt, so just resort to the 1st remote
    	return r.remotes[0], nil
    }
    ```

3.  Prompting needs standard input and standard output to be terminals
    ([`iostreams.go`][can-prompt]),
    and is off under `GH_PROMPT_DISABLED` or the `prompt: disabled` setting
    ([`cmd.go`][prompt-off]):

    ```go
    // pkg/iostreams/iostreams.go:276-282
    func (s *IOStreams) CanPrompt() bool {
    	if s.neverPrompt {
    		return false
    	}

    	return s.IsStdinTTY() && s.IsStdoutTTY()
    }
    ```

4.  When it can prompt,
    gh first asks `repository(owner:, name:)` about the remotes.
    When one repository comes back,
    gh takes the name GitHub answers with,
    which is the present one.
    `GH_DEBUG=api` shows both paths,
    in excerpt:

    ```text
    # piped: no lookup, the search carries the former name
    "query":"( compareBy ) repo:Aquaticat/Monochromatic type:issue"
    # in a terminal: a lookup by the former name, then a search by the present one
    repo_000: repository(owner: "Aquaticat", name: "Monochromatic")
    "query":"( compareBy ) repo:Aquaticats/Monochromatic type:issue"
    ```

gh's own source names the trap
([`default.go`][gh-comment]):

```go
// pkg/cmd/factory/default.go:129-131
// Furthermore, when repositories have been renamed on the server and not on the local git remote, this causes
// even more confusion because the API requests can be different, and FURTHERMORE this can be an issue for
// services that don't handle renames correctly, like the ElasticSearch indexing.
```

### The filter decides whether the name reaches search

`gh issue list` searches when any of these filters is set
([`list.go`][route]):

```go
// pkg/cmd/issue/list/list.go:234
if filters.Search != "" || len(filters.Labels) > 0 || filters.Milestone != "" || filters.IssueType != "" {
```

Otherwise it reads `repository(owner:, name:) { issues(...) }`
([`http.go`][conn]),
which follows the move.
`gh pr list` has its own list
([`http.go`][pr-route]),
and `--app` is turned into an author
([`list.go`][pr-app]):

```go
// pkg/cmd/pr/list/http.go:13-15
func shouldUseSearch(filters prShared.FilterOptions) bool {
	return filters.Draft != nil || filters.Author != "" || filters.Assignee != "" ||
		filters.Search != "" || len(filters.Labels) > 0 // wrapped here
}
```

Both searches then build `repo:` from the chosen name
([issue][issue-repo],
[pull request][pr-repo],
[qualifier][qualifier]):

```go
// pkg/cmd/issue/list/http.go:171, and the same assignment at pkg/cmd/pr/list/http.go:75
filters.Repo = ghrepo.FullName(repo)
// pkg/cmd/pr/shared/params.go:255
Repo:      []string{options.Repo},
```

`gh pr status` writes its two searches itself
([`http.go`][status]):

```go
// pkg/cmd/pr/status/http.go:130-131
viewerQuery := fmt.Sprintf("repo:%s state:open is:pr author:%s", ghrepo.FullName(repo), currentUsername)
reviewerQuery := fmt.Sprintf("repo:%s state:open review-requested:%s", ghrepo.FullName(repo), currentUsername)
```

### Why nothing complains

The issue search asks for `repository { hasIssuesEnabled }` and `search` in one request
([`http.go`][both]).
The lookup follows the move,
so the request succeeds,
and the search matches nothing.
An empty result is a success to gh:
under `--json` it writes `[]`,
and without it the "no match" line is printed only to a terminal
([`cmd.go`][no-results]):

```go
// internal/ghcmd/cmd.go:217-222
} else if noResultsError, ok := errors.AsType[cmdutil.NoResultsError](err); ok {
	if cmdFactory.IOStreams.IsStdoutTTY() {
		fmt.Fprintln(stderr, noResultsError.Error())
	}
	// no results is not a command failure
	return exitOK
```

### The first reading was incomplete

The first reading was:
"`gh issue list` goes through GraphQL search when `--search` or `--label` is given,
and through the repository's own issue list otherwise;
only the second follows a rename."
It holds for those commands under `-R`.
The source and the runs add:

- `--milestone` and `--type` take the search path too.
- `gh pr list` and `gh pr status` search,
  with filters of their own.
- A search does follow the move when gh looked the name up first:
  in a terminal,
  inside a clone.

## Verification

- `gh version 2.108.0 (2026-12-16)`,
  the latest release on 2026-12-24,
  tag `v2.108.0`,
  commit `2f28d66fec4786d7e0fe6e549407932b73435b81`.
- `jq-1.8.2`,
  and `script` from util-linux 2.42.4 for the runs in a terminal.
- `Aquaticats/Monochromatic`,
  and the public `huggingface/transformers`,
  whose former name `huggingface/pytorch-transformers` GitHub still redirects.
- Each source permalink was opened in `agent-browser`,
  where the anchored lines of GitHub's full-file text area held the quoted text,
  and each text-fragment link scrolled to its text.

### Harness

It needs a signed-in gh and no `GH_REPO`,
`GH_PROMPT_DISABLED`,
`GH_FORCE_TTY` or `prompt: disabled`.

```sh
# shell: former and present name of one public repository
gh repo view huggingface/pytorch-transformers --json nameWithOwner --jq .nameWithOwner
# huggingface/transformers
gh issue list -R huggingface/pytorch-transformers --state closed --search 'closed:2024-07-01' --limit 1 --json number
# []
gh issue list -R huggingface/transformers --state closed --search 'closed:2024-07-01' --limit 1 --json number
# [{"number":31726}]
gh pr list -R huggingface/pytorch-transformers --state all --label 'New model' --limit 1 --json number
# []
gh pr list -R huggingface/transformers --state all --label 'New model' --limit 1 --json number
# one pull request; which one changes as new ones are labelled

folder="$(mktemp --directory "${HOME}/temp/agent/former-owner.XXXXXXXX")"
git init --quiet "$folder"
git -C "$folder" remote add origin https://github.com/huggingface/pytorch-transformers.git
cd -- "$folder"
gh issue list --state closed --search 'closed:2024-07-01' --limit 1 --json number | cat
# []
gh issue list --state closed --search 'closed:2024-07-01' --limit 1 --json number
# [{"number":31726}]   (in a terminal; [] when either standard stream is not one)
```

### Commands that find nothing under the former name

Each printed an empty result and exited 0 with the former name written out,
while the present name gave results:

- `gh issue list` with `--search`,
  `--label`,
  or `--milestone` by title or by number.
- `gh pr list` with `--search`,
  `--draft`,
  `--author`,
  `--assignee` or `--app`.
- `gh pr list --label`,
  on the public repository:
  the newest 100 pull requests here carry no label to tell the answers apart.
- `gh pr status`:
  under "Requesting a code review from you" it says `You have no pull requests to review`,
  while the present name lists a waiting one.
- `gh search code --repo`:
  GitHub answered `total_count` 0 with `incomplete_results` true.

### Commands that refuse the former name

Each exited 1 with the HTTP 422 message quoted in "Root cause":

- `gh search issues --repo`,
  `gh search prs --repo` and `gh search commits --repo`.
- `gh api search/issues` with a `repo:` qualifier.

### Commands that answer rightly under the former name

- `gh issue list` with no filter,
  `--author`,
  `--assignee` or `--mention`.
- `gh pr list` with no filter,
  `--base` or `--head`.
- `gh issue view`,
  `gh issue status`,
  `gh repo view` and `gh label list --search`.
- In a clone with the former remote,
  in a terminal:
  `gh issue list --search`,
  `gh pr list --author` and `gh pr status`.

### Read from source or not run

- `gh issue list --type` shares the condition of `--search`;
  `Bug`,
  `Feature` and `Task` matched nothing even under the present name.
- `gh discussion list` builds its own `repo:` qualifier for its search
  ([`client.go`][discussion]).
- `--web` forms and GitHub Enterprise Server were not run.

## Verified workarounds

1.  **Write the present name**,
    or ask gh for it:

    ```sh
    # shell: turn a former name into the present one, then search
    repo="$(gh repo view Aquaticat/Monochromatic --json nameWithOwner --jq .nameWithOwner)"
    gh issue list -R "$repo" --state all --search compareBy --limit 3 --json number
    # [{"number":671},{"number":665},{"number":659}]
    ```

    Tradeoff:
    one more request,
    and a name written into a script goes stale again at the next move.
    A new repository created at the former name ends the redirect
    ([GitHub's warning][docs-end]),
    and the lookup then answers with the newcomer.

2.  **Point the clone at the present name:**

    ```sh
    # shell: in a clone whose origin holds the former name
    git remote set-url origin https://github.com/Aquaticats/Monochromatic.git
    ```

    Tradeoff:
    it changes every tool and worktree that shares the configuration,
    does nothing for a name written in `-R` or `GH_REPO`,
    and each remote that holds a former name needs it.

3.  **Tell gh which repository the clone means**,
    leaving the remote:

    ```sh
    # shell: in a clone whose origin holds the former name
    gh repo set-default Aquaticats/Monochromatic
    ```

    Here it wrote the present name to `remote.origin.gh-resolved`,
    which gh reads before asking whether it can prompt.
    Tradeoff:
    only gh reads it,
    each clone needs it,
    and it goes stale like any written name.

4.  **List without a search and filter on the client:**

    ```sh
    # shell: a label filter that works under the former name
    gh issue list -R Aquaticat/Monochromatic --state all --limit 30 --json number,labels \
      --jq '[.[] | select(any(.labels[]; .name == "enhancement")) | .number]'
    ```

    Tradeoff:
    it sees only the newest `--limit` issues,
    so a complete answer needs a limit greater than the total,
    which is slow here
    ([why a low limit is silent](gh-list-json-stops-at-limit-without-notice.md)).
    It replaces a label filter,
    not a text search.

## What does not work

- `GH_FORCE_TTY=1` in a script.
  A gh member [suggested it][force-tty] to make gh treat its output as a terminal,
  but prompting needs standard input too:
  with `</dev/null` the piped search in a clone stayed empty.
  It found the issues only with a terminal on standard input,
  it colors the JSON with escape codes,
  and it does nothing for a former name written out.
- Adding the present name to the search text:
  `--search 'repo:Aquaticats/Monochromatic compareBy'` with `-R Aquaticat/Monochromatic` printed `[]`,
  because gh's own qualifier stays in the query.
- `gh search issues` instead of `gh issue list`:
  it refuses the former name.
- Waiting for the search index to catch up:
  the move was on 2026-10-15,
  and on 2026-12-24 the former name still found nothing.

## Upstream filing decision

Checked on 2026-12-24 against `cli/cli` release `v2.108.0` and its `trunk` of 2026-12-23.

Decision:
nothing new to file,
since the behavior is reported.
A comment for [cli/cli#12172][i12172] would add something,
and is drafted here.
It is **not recommended for posting yet**,
because no clean CI runner has reproduced it.
Posting is the poster's decision,
and carries a risk:
a comment a maintainer reads as low-effort agent text can be hidden or get the account blocked
as spam,
and that can be hard to undo.

### Duplicate, work in progress and trust searches

- `.out-of-scope/` has no entry for gh.
- Duplicate search with `gh search issues --include-prs --repo cli/cli`,
  each word a separate argument
  (passed as one argument they match as a phrase,
  and found nothing):
  `renamed repository search`,
  `transferred repository search`,
  `renamed repository list empty`,
  `transferred repository label`,
  `repository rename issue list`,
  `repository rename pr list author`,
  `renamed repository pr status`,
  `redirect search repo qualifier`,
  `renamed remote no results`,
  `transferred organization no issues match`,
  and for prior art `nameWithOwner search renamed`,
  `no issues match your search renamed`,
  `repo qualifier search redirect renamed` and `pr status renamed repository review requests`.
- Found,
  and read with their comments:
  - [cli/cli#12172][i12172],
    open,
    `bug`,
    `needs-investigation`,
    `stale`:
    `issue list --search` into a file is empty for a renamed repository.
    A member [traced it to the resolver][resolver] and [has to confirm that a change would not break users][breaking];
    a commenter [reproduced it on a newer release with a public repository][saggl].
  - [cli/cli#11754][i11754],
    open,
    `bug`,
    `priority-3`:
    the same in scripts.
  - [cli/cli#9188][i9188],
    open,
    `bug`,
    `priority-3`:
    the same for `pr list -A`.
    A member [traced the first-remote path][first-remote],
    and a commenter [measured that search does not follow renames][search-index].
  - [cli/cli#345][i345],
    closed:
    an organization rename that made gh fail loudly,
    judged expected.
- Work in progress,
  with `gh pr list --state all --search` for `SmartBaseRepoFunc`,
  `ResolveRemotesToRepos`,
  `renamed repository`,
  `non-interactive remote resolution`,
  `context/context.go CanPrompt`,
  `12172`,
  `11754`
  and `9188`:
  no open pull request for this.
  A commenter's fork holds [one commit][bol-commit] that moves the prompt check after the lookup,
  [offered as a pull request][bol-offer] and not approved.
  Read from its diff and not run:
  it covers a clone whose lookup returns one repository,
  and leaves `-R`,
  `GH_REPO` and a clone whose lookup returns several.
- `trunk` does not differ from `v2.108.0` in `context/context.go`,
  `factory/default.go`,
  `repo_override.go`,
  or the issue and pull request list and status code.
- Trust or blocklist system:
  none found on 2026-12-24 at `v2.108.0`,
  by searching the clone for `vouch` and listing `.github/`.
  Whoever posts checks the live repository again that day.

### The constraints

1.  **Is it upstream's fault?**
    Yes,
    shared.
    GitHub's search does not follow the move,
    and gh sends a former name to it on paths where it does not look the name up.
    The same command answers differently in a pipe and in a terminal.
2.  **Can upstream fix it?**
    Yes,
    see "Prototype".
3.  **Do they support this use case?**
    Yes:
    `-R` and `--search` are flags of the command,
    GitHub redirects a moved repository's links,
    and the open reports are labelled `bug`.
4.  **Would the repository welcome a contribution?**
    A comment,
    yes.
    A pull request,
    no:
    ["We accept external pull requests only for issues labelled `help wanted`"][contributing],
    and these are not.
    Its agent instructions [allow private experiments and forbid publishing automatically][agents].
    No ban on AI-assisted comments was found in `CONTRIBUTING.md`,
    the issue templates or `docs/triage.md`;
    the last says pull requests that are "AI sludge" are closed.
5.  **Will they likely fix it?**
    Not leaning against:
    the reports are kept as bugs,
    with a member's concern that a change could break automation.
6.  **Is a fix prototyped?**
    Yes.

### Prototype

[The patch beside this page][patch],
against `v2.108.0`.
`issue list`,
`pr list` and `pr status` ask `repository { nameWithOwner }` beside the search,
and search again under that name when it differs.
Which repository gh picks does not change,
so the [backwards-compatible first remote][compat] stays.

```sh
# shell: in a clone of cli/cli at v2.108.0, with the patch applied
git apply gh-issue-list-with-search-or-label-is-empty-under-a-renamed-owner.patch
go test ./pkg/cmd/issue/list/ ./pkg/cmd/pr/list/ ./pkg/cmd/pr/status/ -run MovedRepository -count=1 -v
```

Run in a `golang:1.27.5` container with no network and no credentials:

- The new tests fail without the patch's source changes,
  for example `"[]" should have 1 item(s), but has 0`,
  and pass with them.
- `go vet` on the changed packages and `gofmt -l` report nothing.
- `go test ./...` fails the same named tests with and without the patch,
  in `git`,
  `internal/config`,
  `pkg/cmd/codespace` and `pkg/cmd/issue/artifact/download`;
  why they fail in this container was not looked into.
- The built binaries,
  run against a stand-in GraphQL server that behaves as GitHub did here:
  unpatched,
  the former name gave `[]` and no review requests;
  patched,
  it gave the results.
- The queries the patched binary sent,
  replayed against GitHub with the public repository's names,
  were accepted,
  and the lookup answered the present name to the former one.
  The patched binary itself never talked to GitHub.

What it costs:

- One more request when the names differ,
  and none when they agree.
- The `pr list` search now looks the repository up.
  For a repository that does not exist,
  or that the account cannot see,
  gh prints `[]` today,
  and GitHub answers that lookup with `NOT_FOUND`,
  so the patched command should fail instead.
  That is inferred from the answer,
  and not run.
- The patch adds `owner` and `repo` to existing tests that compare the exact search variables.
- `discussion list`,
  `search code`,
  `--web` and the headings that print the repository's name are unchanged.

### Readiness

Each item as of 2026-12-24.

1.  Latest release reproduced:
    `v2.108.0`.
    Older releases and a build of `trunk`:
    not run.
2.  Prior art in the code:
    the comments at [`default.go:129-131`][gh-comment] and [`default.go:112-114`][compat],
    which gives compatibility as the reason for the first remote.
3.  Intake:
    a comment follows no template;
    blank issues are on.
4.  Automation:
    new comments run the no-response job,
    and issues go [stale after 30 days and are not closed by it][stale].
5.  Duplicate,
    work in progress and trust searches:
    run,
    listed in this section.
6.  The draft's reproduction run as written:
    yes,
    in a terminal and in a pipe.
7.  Reproduction by a clean CI runner:
    **not run**.
    It needs a repository and a workflow created on GitHub,
    and this work was to post nothing there.
8.  Verdict:
    the constraints hold,
    and no recommendation to post until item 7 is done.

### Draft comment for cli/cli#12172

Join each paragraph to one line when posting.

~~~md
The same empty answer has causes that the resolver order does not reach. Measured with gh 2.108.0 on 2026-12-24.

**A former name written out is empty in a terminal too.**
`-R` and `GH_REPO` are [parsed as written][override], so no resolver runs:

```sh
gh issue list -R huggingface/pytorch-transformers --state closed --search 'closed:2024-07-01' --limit 1 --json number
# []
gh issue list -R huggingface/transformers --state closed --search 'closed:2024-07-01' --limit 1 --json number
# [{"number":31726}]
```

**Other ways into the non-interactive branch.**
With `origin` on a former name, the result was also `[]` in a terminal under `GH_PROMPT_DISABLED=1`,
and under `GH_FORCE_TTY=1` when stdin was not a terminal,
because [`CanPrompt` needs stdin too][can-prompt].
So forcing a TTY does not help in cron or CI.

**Other commands.**
On a repository transferred to another owner, under the former name,
`pr list --author`, `--assignee`, `--draft` and `--app`, `issue list --milestone`
and the review requests of `pr status` came back empty with exit 0.

**A change that covers these paths.**
`repository(owner, name)` follows the move while `search` does not,
and `searchIssues` [already asks for both in one request][both].
Asking for `nameWithOwner` there, and searching again when it differs,
fixes `issue list` whatever chose the name, with no extra request when the name is current,
and without changing which repository gh picks,
so the [first-remote behaviour kept for compatibility][compat] stays:

```diff
+		if !followedMove {
+			if current, moved := prShared.CurrentRepoName(filters.Repo, resp.Repository.NameWithOwner); moved {
+				followedMove = true
+				filters.Repo = current
+				variables["query"] = prShared.SearchQueryBuild(filters, features.AdvancedIssueSearchAPI)
+				continue
+			}
+		}
```

`CurrentRepoName` returns the reported name when it is not empty and differs other than in letter case.
A local experiment, not a pull request, did the same for `pr list` and `pr status`.
New unit tests fail on v2.108.0 and pass with the change,
and the built binary passed against a fake GraphQL server.
One side effect for `pr list`: the added lookup should turn a nonexistent repository
into an error where it now prints `[]` (inferred, not run).

An AI agent reproduced, traced and prototyped this; no person has re-run it.

[override]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmdutil/repo_override.go?plain=1#L75-L85
[can-prompt]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/iostreams/iostreams.go?plain=1#L276-L282
[both]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/issue/list/http.go?plain=1#L135-L146
[compat]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/factory/default.go?plain=1#L112-L114
~~~

[docs-redirect]: https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository#:~:text=All%20links%20to%20the%20previous%20repository%20location%20are%20automatically%20redirected%20to%20the%20new%20location
[docs-end]: https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository#:~:text=the%20redirects%20to%20the%20transferred%20repository%20will%20be%20permanently%20deleted
[patch]: gh-issue-list-with-search-or-label-is-empty-under-a-renamed-owner.patch
[override]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmdutil/repo_override.go?plain=1#L75-L85
[smart]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/factory/default.go?plain=1#L176-L180
[resolved]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/context/context.go?plain=1#L70-L81
[first]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/context/context.go?plain=1#L83-L86
[can-prompt]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/iostreams/iostreams.go?plain=1#L276-L282
[prompt-off]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/internal/ghcmd/cmd.go?plain=1#L393-L397
[gh-comment]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/factory/default.go?plain=1#L129-L131
[route]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/issue/list/list.go?plain=1#L234-L243
[conn]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/issue/list/http.go?plain=1#L29-L33
[pr-route]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/pr/list/http.go?plain=1#L13-L20
[pr-app]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/pr/list/list.go?plain=1#L104-L106
[issue-repo]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/issue/list/http.go?plain=1#L171
[pr-repo]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/pr/list/http.go?plain=1#L75
[qualifier]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/pr/shared/params.go?plain=1#L255
[status]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/pr/status/http.go?plain=1#L130-L131
[both]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/issue/list/http.go?plain=1#L135-L146
[no-results]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/internal/ghcmd/cmd.go?plain=1#L217-L222
[discussion]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/discussion/client/client.go?plain=1#L305
[force-tty]: https://github.com/cli/cli/issues/12172#issuecomment-3596048990:~:text=which%20is%20to%20force
[i12172]: https://github.com/cli/cli/issues/12172#:~:text=piping%20to%20file%20gives%20empty%20file%20if%20repo%20was%20renamed
[i9188]: https://github.com/cli/cli/issues/9188#:~:text=changes%20its%20output
[saggl]: https://github.com/cli/cli/issues/12172#issuecomment-7479430405:~:text=passing%20%2DR%20with%20the%20current%20name%20also%20works
[resolver]: https://github.com/cli/cli/issues/12172#issuecomment-3583310491:~:text=The%20problem%20lies%20in%20the%20details%20of%20the%20smart%20repo%20resolver
[breaking]: https://github.com/cli/cli/issues/12172#issuecomment-3596026738:~:text=need%20to%20confirm%20this%20is%20not%20going%20to%20be%20a%20breaking%20change
[i11754]: https://github.com/cli/cli/issues/11754#issuecomment-3410658756:~:text=an%20extra%20GraphQL%20API%20call%20takes%20place%20at%20the%20beginning%20returning%20the%20new%20repo%20name
[first-remote]: https://github.com/cli/cli/issues/9188#issuecomment-2186994976:~:text=we%20just%20choose%20the%20first%20remote
[search-index]: https://github.com/cli/cli/issues/9188#issuecomment-6029309050:~:text=The%20search%20index%20does%20not%20follow%20repo%20renames
[i345]: https://github.com/cli/cli/issues/345#issuecomment-584798358:~:text=I%20believe%20the%20results%20are%20expected%20and%20this%20is%20not%20a%20bug
[bol-commit]: https://github.com/bol/gh-cli/commit/d73c44858633f6ef4ba65fe4093f4b8a162dfd64#:~:text=Fix%20remote%20name%20lookup%20when%20not%20outputting%20to%20TTY
[bol-offer]: https://github.com/cli/cli/issues/12172#issuecomment-3595317002:~:text=checks%20for%20non%2Dinteractive%20mode%20too%20early
[contributing]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/.github/CONTRIBUTING.md?plain=1#L5
[agents]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/AGENTS.md?plain=1#L19-L25
[compat]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/pkg/cmd/factory/default.go?plain=1#L112-L114
[stale]: https://github.com/cli/cli/blob/2f28d66fec4786d7e0fe6e549407932b73435b81/.github/workflows/triage-scheduled-tasks.yml?plain=1#L22-L23
