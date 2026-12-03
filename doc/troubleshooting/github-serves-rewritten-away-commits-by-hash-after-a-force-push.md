# GitHub keeps serving commits that a history rewrite and force-push removed, by their hashes, so a private repository made public after such a rewrite still exposes the removed content

## Status

Unapproved and non-final.
Written 2026-12-02T22:27:00-05:00 by the session that cleaned personal details out of two of the owner's personal repositories before making one public,
from what it saw and measured that evening.
The owner has not declared it complete.

## Symptom

A personal repository held personal details in its `README.md` on every branch (22 commits).
The session rewrote every branch with `git filter-branch --tree-filter`,
force-pushed all six branches while the repository was private,
scanned every commit reachable from the new branch tips (no match),
and then made the repository public.

Logged out,
with plain `curl` and no token,
the old branch tips were still served:

```text
<old main tip>   raw=200 commitpage=200
<old part-2 tip> raw=200 commitpage=200
<old slides tip> raw=200 commitpage=200
```

`raw` is `https://raw.githubusercontent.com/<owner>/<repo>/<old sha>/README.md`,
which returned the pre-rewrite file with the personal details,
and `commitpage` is `https://github.com/<owner>/<repo>/commit/<old sha>`.
The repository's public activity endpoint,
`https://api.github.com/repos/<owner>/<repo>/activity`,
listed each force-push with its `before` hash,
so anyone reading it had the old hashes.

## Root cause

This is GitHub's documented behavior,
not a defect.
GitHub's page on removing sensitive data says,
under "If you only rewrite your history and force push it,
the commits with sensitive data may still be accessible elsewhere" ([GitHub Docs, removing sensitive data][gh-cached]):

```text
Directly via their commit hashes in cached views on GitHub
```

Rewriting branch history moves the refs only;
the old commit objects stay in the repository's storage until GitHub collects them,
and GitHub answers requests for them by hash in the meantime.
Making the repository private again stopped the anonymous reads at once
(the repository page and both URLs answered 404 logged out),
but a later switch back to public would have exposed them again.

## Verification

Measured 2026-12-02 between 21:21 and 22:26 -05:00 against github.com,
with `curl --silent --output /dev/null --write-out '%{http_code}'` logged out:

- After the rewrite and force-push,
  public:
  five of the six old branch tips answered 200 on both URLs
  (the sixth answered 000 on the raw URL,
  a transport timeout,
  and 200 on the commit page).
- After switching back to private:
  404 for the repository page;
  the raw URL of an old tip still answered 200 once,
  minutes later 404.
- After deleting the repository with `gh repo delete`,
  recreating it under the same name with `gh repo create`,
  pushing only the clean branches,
  and making it public:
  all six old tips answered 404 on both URLs,
  the authenticated `gh api repos/<owner>/<repo>/commits/<old sha>` answered "No commit found for SHA",
  and the activity endpoint listed only the new pushes (`before` all zeros).
- A second repository,
  20 commits of whose history held a profile link carrying a real name,
  went the same delete-and-recreate route without being made public in between:
  all 20 old hashes answered 404 on both URLs after the recreate.
  GitHub Pages (legacy build from `main`,
  `/docs`) was set again with
  `gh api repos/<owner>/<repo>/pages --method POST --field 'source[branch]=main' --field 'source[path]=/docs'`
  and built within about 40 seconds.

## Verified workarounds

### Delete and recreate the repository before it is public

Rewrite and check the history in a local mirror,
keep a verified bundle (`git bundle create <file> --all` and `git bundle verify`),
delete the repository (`gh repo delete <owner>/<repo> --yes`,
which needs the `delete_repo` token scope:
`gh auth refresh -h github.com -s delete_repo`),
create it again private,
push the clean branches (default branch first),
check the old hashes answer 404,
then make it public.

Tradeoffs:
the delete is irreversible,
and it drops stars,
watchers,
issues,
pull requests,
releases,
wiki,
the activity log,
Pages settings and repository settings,
all of which have to be read beforehand and set again;
forks and other people's clones keep the old history either way.

### Keep the repository private

Nothing old is served anonymously while it stays private.
Tradeoff:
nobody outside can read it,
so a link to it in a public document leads to a 404.

## What does not work

- Rewriting and force-pushing alone:
  the old commits stay reachable by hash (Symptom).
- Checking only what the new branch tips reach:
  that scan was clean while the old commits were being served.
- Making the repository private again as the fix:
  it hides the old commits only until the next switch to public.

## Upstream filing decision

1.  Upstream's fault:
    no;
    GitHub documents the behavior ([GitHub Docs, removing sensitive data][gh-cached]).
2.  Upstream can fix it:
    not assessed;
    it is a stated property of the service.
3.  Supported use case:
    the same page sends users to GitHub Support for removing cached views,
    so the route is supported,
    through Support.
4.  Contribution welcome:
    not applicable;
    github.com is not an open-source tracker.
5.  Likely to fix:
    no;
    the behavior is documented.
6.  Prototype:
    not applicable.

Nothing is drafted,
filed or commented.

[gh-cached]: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository#:~:text=Directly%20via%20their%20commit%20hashes%20in%20cached%20views%20on%20GitHub
