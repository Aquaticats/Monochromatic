# GitHub refuses the token of a workflow job a new branch at a much older commit with other workflow files

Recorded 2026-12-25 by Claude,
while building releases of a named commit
(`doc/decision/releases-run-in-ci.md`).
Seen on `github.com` with the `GITHUB_TOKEN` of a job that held `contents: write`,
through the REST call that creates a reference.

## Symptom

A job runs

```bash
# a step of a workflow job, with GH_TOKEN set to the job's token
gh api "repos/$GITHUB_REPOSITORY/git/refs" -f ref="refs/heads/<branch>" -f sha="<commit>"
```

and GitHub answers

```text
# answer of POST /repos/{owner}/{repo}/git/refs
gh: Resource not accessible by integration (HTTP 403)
{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/git/refs#create-a-reference","status":"403"}
```

The token holds `contents: write`,
and the same call makes a branch at a recent commit.
The message names no permission and no file.

## Root cause

GitHub guards workflow files separately from other content.
A token that may write contents may not bring a workflow file into a reference unless it also may write workflows,
and the job token cannot be given that:
the [list of permissions a workflow can give its token][permission-list]
(`data/reusables/actions/github-token-available-permissions.md` of `github/docs`,
lines 4 to 23 at commit `4810584`)
has no `workflows` entry.

For releases GitHub [says when the guard applies][changelog]:

> will be required when creating a release that targets a commit SHA (target_commitish) that modifies an Actions
> workflow file and that SHA does not have an existing ref (branch head or tag).

For the creation of a branch no published rule was found,
and the check runs on GitHub's side,
so no source of it can be read.
The observations under "Verification" are all that is known.

One explanation was tried and rejected:
that the call is allowed when some branch already holds the same workflow files.
On 2026-12-25 both commits of the probe had workflow files identical to those of several of the repository's branch heads
(compared with `git ls-tree -r <head> -- .github/workflows` over every head `git ls-remote --heads origin` listed),
and GitHub refused one of them.

## Verification

Measured on 2026-12-25 with a throwaway workflow on a throwaway branch,
run `51727371353`,
whose one job held `contents: write`:

- commit `7cf28109d4d` of `main`,
  made 2026-12-24T23:43:26-05:00,
  behind the head of `main` by one changed workflow file,
  head of no branch or tag:
  the branch was **made**.
- commit `e09da2fa457` of `main`,
  made 2026-12-22T02:59:12-05:00,
  behind the head of `main` by eighteen changed workflow files,
  head of no branch or tag:
  **refused** with the answer under "Symptom".

In run `51726956504` the job token also made a branch at `ef4f7a94048`,
one commit behind the head of a branch other than `main`,
with workflow files that differ from those of `main`.

To measure again,
dispatch a workflow that runs the call under "Symptom" for both kinds of commit,
and delete the branch it makes.

## Verified workaround

Make the branch with a token that may write workflows,
before the workflow runs.
`package/crate-release/cli/bin/dispatch-release.ts` makes `release/<crate>-<version>`
with the token of the person who dispatches,
whose `gh auth status` lists the `workflow` scope,
and the release job creates the branch only when it is not there.

Tradeoffs:

- A release of a much older commit cannot be started from the workflow's page on GitHub,
  because the job would have to make the branch.
  The job says so and names the dispatch command.
- A program that dispatches releases needs a token with the `workflow` scope.
- A later step of the job that would create a tag at a commit that heads no branch can meet the same guard.
  The release creates its tag at the head of the release branch,
  which GitHub's announcement exempts;
  a tag creation has not been run here,
  because a trial may not create one.

## What does not work

- Adding a permission to the job:
  there is no `workflows` permission to add,
  as under "Root cause".
- A personal access token stored as a repository secret for the job:
  not tried,
  because this repository's workflows use `GITHUB_TOKEN` and the existing secrets only
  (`doc/decision/releases-run-in-ci.md`).

## Upstream filing decision

Nothing is filed.
`.out-of-scope/` holds no exemption for GitHub.
`gh search issues` for the message with "create branch workflow files differ" returned nothing on 2026-12-25.

1.  Is it upstream's fault?
    No:
    the guard on workflow files is intended.
    The unspecific message is a wording matter.
2.  Can upstream fix it?
    The message could name the permission.
3.  Is the use case supported?
    Branches made by a job's token are;
    bringing workflow files into them is not.
4.  Would they welcome a report?
    No tracker takes reports about GitHub's service;
    its community discussions take feedback.
5.  Will they fix it?
    Unknown.
6.  Is there a prototype?
    No,
    the check is not open source.

The first and sixth fail,
so there is no draft.

[changelog]: https://github.blog/changelog/2023-11-02-github-actions-enforcing-workflow-scope-when-creating-a-release/#:~:text=will%20be%20required%20when%20creating%20a%20release
[permission-list]: https://github.com/github/docs/blob/4810584fb4e8cbac9a162cda0bdcad0b35de0dea/data/reusables/actions/github-token-available-permissions.md?plain=1#L4-L23
