# GitHub refuses the token of a workflow job a new reference, and a merge, at a much older commit

Recorded 2026-12-25 by Claude,
while building releases of a named commit
(`doc/decision/releases-run-in-ci.md`).
Seen on `github.com` with the `GITHUB_TOKEN` of a job that held `contents: write`,
at commits whose files under `.github/workflows` differ much from those of the default branch.

## Symptom

A step of a job creates a reference,

```bash
# a step of a workflow job, with GH_TOKEN set to the job's token
gh api "repos/$GITHUB_REPOSITORY/git/refs" -f ref="refs/heads/<branch>" -f sha="<commit>"
```

or merges a branch that starts at such a commit,

```bash
# a step of a workflow job, with GH_TOKEN set to the job's token
gh api --method POST "repos/$GITHUB_REPOSITORY/merges" -f base="<branch>" -f head="<other branch>"
```

and GitHub answers

```text
# answer of both calls; the documentation address names the call
gh: Resource not accessible by integration (HTTP 403)
{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/git/refs#create-a-reference","status":"403"}
```

The token holds `contents: write`,
and both calls work at recent commits.
The message names no permission and no file.

## Root cause

GitHub guards workflow files separately from other content,
and the job token cannot be given the right to write them:
the [list of permissions a workflow can give its token][permission-list]
(`data/reusables/actions/github-token-available-permissions.md` of `github/docs`,
lines 4 to 23 at commit `4810584`)
has no `workflows` entry.

For releases GitHub [says when the guard applies][changelog]:

> will be required when creating a release that targets a commit SHA (target_commitish) that modifies an Actions
> workflow file and that SHA does not have an existing ref (branch head or tag).

For the creation of a reference and for the merge call no published rule was found,
and the check runs on GitHub's side,
so no source of it can be read.
The observations under "Verification" are all that is known.

Explanations tried and rejected:

- That the call is allowed when some branch already holds the same workflow files.
  On 2026-12-25 a refused commit had workflow files identical to those of several branch heads
  (compared with `git ls-tree -r <head> -- .github/workflows` over every head `git ls-remote --heads origin` listed).
- That a commit with an existing reference is exempt,
  as the announcement says for releases.
  A new branch at the head of an existing branch was refused.
- That the refused commit adds a workflow file the default branch lacks.
  A new workflow file on top of the default branch's head was accepted,
  and the refused commit stayed refused with its one extra file removed.

## Verification

Measured on 2026-12-24 and 25 with throwaway workflows on throwaway branches,
each job holding `contents: write`.
"Old base" below is commit `e09da2fa457` of `main`,
made 2026-12-22T02:59:12-05:00,
eighteen workflow files away from the head of `main` when measured.

- Run `51727371353`:
  a branch at `7cf28109d4d`,
  one changed workflow file behind `main`,
  was **made**;
  a branch at the old base was **refused**.
- Run `51744410623`:
  `createCommitOnBranch` added a commit to a branch at the old base,
  signed;
  `POST /merges` of that branch into a branch at the head of `main` was **refused**.
- Run `51744566991`:
  `POST /merges` of a branch three changed workflow files behind `main` was **made**,
  verified.
  For the branch at the old base,
  `POST git/trees`,
  `POST git/commits` with both heads as parents and `PATCH git/refs/heads/<branch>` without force
  were **made**,
  and the commit was verified.
- Run `51744710265`:
  a new branch at the head of an existing branch on the old base was **refused**.
- Run `51745025125`:
  new branches at commits on the head of `main` that change,
  add or remove a workflow file were **made**;
  one at the old base without the workflow file `main` no longer has was **refused**.

To measure again,
dispatch a workflow that runs the calls under "Symptom" at commits of both kinds,
and delete what it makes.

## Verified workarounds

- Make the release branch with a token that may write workflows,
  before the workflow runs.
  `package/crate-release/cli/bin/dispatch-release.ts` makes `release/<crate>-<version>`
  with the token of the person who dispatches,
  whose `gh auth status` lists the `workflow` scope.
  Tradeoffs:
  a release of a much older commit cannot be started from the workflow's page on GitHub,
  and a program that dispatches releases needs such a token.
- Merge without the merge call.
  `package/crate-release/cli/src/release-merge-commit.ts` merges in the checkout with `git merge-tree`,
  then makes the tree,
  the commit and the update of the branch through the git data API.
  Tradeoffs:
  the update is refused when the branch moved since it was read,
  so the merge is made again,
  and a bounded number of times.
- Learn before an irreversible step whether a later reference would be refused.
  The release job makes and removes `release/tag-check-<crate>-<version>` at the named commit,
  for a crate whose release creates a tag,
  and refuses the commit when GitHub refuses that branch.
  Tradeoffs:
  a branch stands in for the tag,
  which was not tried because a trial may not make one,
  so a commit may be refused whose tag GitHub would have accepted.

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
    References and merges made by a job's token are;
    bringing other workflow files into them is not.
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
