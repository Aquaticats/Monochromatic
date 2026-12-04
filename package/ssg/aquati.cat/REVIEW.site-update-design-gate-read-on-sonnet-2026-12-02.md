<!-- Kept in the repository on 2026-12-02T22:50:00-05:00 by the session grilling the owner on the site update, because its scratch copy expires a day after its last change. The gate read of the site-update design by a Claude Sonnet subagent, a second pass (same vendor as the session). Unapproved and non-final. -->

# Gate review: aquati.cat site update, decisions file, deploy proposal, defect survey

Status:
**unapproved,
non-final,
and a second pass.**
A Claude Code subagent on Sonnet wrote this,
so it is not an independent review.
Nothing was edited,
committed or built.
No credentialed call was made.

## What I read and ran

- Read whole:
  the decisions file (265 lines),
  the proposal at `e7ba82900d` (1015 lines),
  the survey report (266 lines),
  and the package's `README.md`,
  `Caddyfile`,
  `mise.toml` and `cloudfront/README.md`.
- Read in part:
  `package/config/tofu/hetzner.tf` by `grep` only,
  and `src/` by listing and `grep` only.
- Read-only checks run:
  - `caddy adapt` on the package `Caddyfile`;
  - unauthenticated `curl` of `api.github.com` for the repo;
  - AWS CloudFront docs and the Fastly static publisher README;
  - `git log main..fix/ssg-aquati-cat-ready-bugs`.
- The survey file exists at the cited path even though its own text says it was not written.
- The `dist/` counts below come from a stale 2026-10-20 build and show structure only.
- Basis tags:
  [read] file and line,
  [measured] a command I ran,
  [doc] a page I fetched,
  [guess] my inference,
  to be verified.

## Answer to the question

No. Nobody can build and publish this without guessing.

- The origin route the owner chose (the GitHub release asset) is specified nowhere.
  The only written route is the bucket-pointer one the owner overrode.
- Four things the publish depends on have never been run:
  the Caddy block,
  the CloudFront S3 origin,
  the Fastly service move,
  and the host timer.
- Git-derived dates would show wrong values on nearly every post.

## High

### 1. Git-derived dates are a new visible defect no decision covers

- **Where:**
  - Decisions 242-245 record that git dates cannot date the content,
    but nothing decides what to do about it.
  - Survey 174 and 222-224 give the visitor effect.
  - `README.md:70-78` says legacy frontmatter dates are already compared against git dates and a warning is logged.
- **What fails:**
  - Publishing main replaces live card dates ("May 10,
    2026",
    "Apr 17,
    2026") with the bulk-rename date ("Jul 15,
    2026",
    "Jul 31,
    2026").
  - It adds an "Updated:
    Jul 15,
    2026" line to 35 post pages,
    where live shows no date line.
  - English and Catalan disagree:
    `/en/about` says Apr 16,
    2026 and `/ca/about` says 12 May 2026.
- **Fix:**
  The owner needs to choose one of these:
  skip the rename commit `ece5b7553f` when deriving dates,
  let frontmatter win when it diverges,
  or hide the line.
  Then check that the English and Catalan dates agree.
- **Basis:**
  [measured] by the survey.
- **Severity:**
  High.
  A real run met it,
  it covers nearly every post,
  and it is new on publish.

### 2. The only candidate Caddy block cannot send `no-cache` for clean URLs

- **Where:**
  - `Caddyfile:9-10` has `@html path *.html`.
  - Decisions 168-169 require HTML `no-cache`,
    and decisions 178-180 say the repository will document "the exact block the server must hold".
  - Proposal 745 and 749 assert `no-cache` on `/`,
    `/en` and `/en/about`.
- **What fails:**
  - `caddy adapt` shows the two header routes (hashed,
    then `*.html`) run before the `try_files` rewrite route.
  - The matcher therefore sees `/en/about`,
    not `/en/about.html`.
    If so,
    only literal `.html` requests get the header.
  - Pasting the block as written would fail the mirror check on the origin at the first publish.
  - Adapt shows route order,
    not a response,
    so the request semantics are [guess].
  - I found no document of the production block in the package,
    and the proposal that describes it sits on another branch.
- **Fix:**
  - Write the block as a real document (README or runbook) with the not-found handler and `precompressed`.
  - Prove it with real requests for `/`,
    `/en/about`,
    a fingerprinted asset and a missing path before the owner pastes it.
  - Fix the dev `Caddyfile` the same way,
    so it does not keep the broken promise.
- **Basis:**
  [measured] adapt output,
  [guess] semantics.

### 3. CloudFront on an S3 origin with the live policies is untested

- **Where:**
  - `cloudfront/README.md:7-8, 75-76, 116-119`.
    The live distribution uses the managed cache policy `4cc15a8a-...` (`UseOriginCacheControlHeaders-QueryStrings`),
    which has `Host` in its cache key [doc].
    It also uses the managed origin request policy `216adef6-...` (`AllViewer`),
    which forwards all viewer headers [doc].
    The README records a 502 without the override function.
  - Proposal 413 and 425-426 keep both policies and call the change the "smallest diff".
  - Proposal 421 drops the override function.
  - Proposal 884-889 admits nothing was tested.
- **What fails:**
  - The docs I fetched do not say what an S3 REST origin does with a forwarded viewer `Host`.
  - The helper doc says `hostHeader` is "for non-S3 custom origins" (line 68),
    so the rewrite function cannot set it for S3.
  - The Free plan rejects a custom cache policy (`README.md:8`).
  - If `Host` breaks S3,
    every request gets a 403,
    and the design maps 403 to the not-found page.
    Both AWS names then answer the not-found page at the first publish.
  - The proposal itself names `CachingOptimized` as a fallback and calls it unsuitable for HTML `no-cache` (proposal 386-389).
- **Fix:**
  - Repeat the 2026-09-07 disposable-distribution method (`cloudfront/README.md:75-88`) with an S3 and OAC origin,
    both live policies and the rewrite function.
  - Run the mirror check against it before touching the live distribution,
    and keep the saved config for rollback.
- **Basis:**
  [read] and [doc] for the policies,
  [guess] for the S3 behaviour.
- **Severity:**
  High by consequence.
  The likelihood is unknown.

### 4. The Fastly move of a live name is untested and has no rollback

- **Where:**
  - Decisions 123-124 say the certificate carry-over is "to be checked during the move".
  - Proposal 873-875 admits no move was tried.
  - The rollback list (proposal 832-839) covers content,
    not the service move.
  - Proposal 529-536 cites the pricing page's free allowances,
    not the owner's account plan.
- **What fails:**
  - The first test of TLS carry-over would happen on `fastly.aquati.cat` inside the one publish.
  - Nothing says who attaches the domain,
    who watches TLS,
    or how to go back.
  - Whether the account has Compute and KV Store enabled was not checked.
  - Fastly allowing a domain on only one service at a time is [guess].
    Verify it from Fastly's documentation before writing the runbook.
- **Fix:**
  Order the runbook as follows:
  1. Create the Compute service on its own default domain.
  2. Publish a test collection from the real build.
  3. Run the check against that domain.
  4. Only then move the live name,
     keeping the VCL service version for re-attachment.
  5. Record the account's entitlements first.
- **Basis:**
  [read].

### 5. Three documents disagree and nobody can build from them

The proposal differs from the decisions file in these places,
and the decisions file wins:

- **The pointer route.**
  - Proposal 131-169,
    the ranking at 341-343 and the write order at 730-735 describe the bucket-pointer route.
  - Decisions 116-122 replace it with a release asset the timer pulls.
  - The "pointer written last" commit point and the check's wait on it (751) need redoing for a release.
- **`releases/latest`.**
  Proposal 175 reads `releases/latest/download/...`,
  but decisions 120-122 say "never the latest release".
- **Token permission.**
  Proposal 792 says `GITHUB_TOKEN` with `contents: read`.
  Creating a release needs write.
- **Artifact contents.**
  - Proposal 721 excludes `.zst` files,
    but decisions 202-203 keep them (see finding 8).
  - Proposal 174 says `.tar.zst` and proposal 721 says `.tar.gz`.
- **Open questions.**
  Proposal 915-928 lists five,
  all since answered:
  - Fastly:
    Compute (123).
  - CloudFront:
    Free plan (196-198).
  - Timer interval:
    five minutes (199).
  - Not-found page:
    the build gains one (165-167).
  - `.zst`:
    kept (202).
- **Rationale.**
  The "Where I disagree" section (892-913) argues for the route the owner overrode.
- **Where the files live.**
  The proposal exists only on branch `docs/ssg-aquati.cat-deploy-and-mirror-own-copies-research-2026-12-02`.
  The decisions file on main says "Nothing has been built yet" (line 8).

**Fix:**
One consolidated design document with the release route,
the workflow,
the write order and the check.
The owner then confirms that one document.

## Medium

### 6. The release route is unspecified

- **Missing pieces:**
  - the tag prefix,
    and the rule by which the timer selects a release (list,
    filter by prefix,
    skip drafts and prereleases);
  - the step order:
    the release should be created last,
    after both mirrors are written,
    because the timer can pick it up the moment it exists;
  - the check's deadline:
    at least the five-minute interval plus download and unpack (decisions 199-201).
- **Repo convention.**
  `package/monorepo-task/core-exec/src/repo-tools-setup-archives.ts:220` shows tags are `<name>-v<version>`.
  Choose a prefix that cannot be mistaken for a crate.
- **Rollback.**
  Proposal 834 hand-sets the symlink,
  but a timer that converges on the newest prefixed release moves it forward again within one interval.
  Roll back by publishing the previous commit,
  or pause the timer.
- **Firewall reach.**
  - Decisions 121-122 say to measure reach before relying on the timer.
  - `hetzner.tf:360-367` lists `hooks`,
    `web`,
    `api`,
    `git`,
    `packages`,
    `importer` and `actions`,
    and no release-asset host [read].
  - Fixing a miss needs a firewall apply with a Hetzner credential agents do not hold.
  - If the measurement fails,
    no fallback is recorded.
    The designed one is the proposal's bucket-pointer route.
    The owner has not said it is allowed.

### 7. The host receiver, timer and cutover have no owner or spec

- **Where:**
  Proposal 138 and 162 call it "a small receiver ... written and reviewed by us".
  Decisions 205-209 leave the host steps to the owner "from a runbook".
- **Gaps:**
  - Its language and runtime are unstated.
    The repo forbids bash scripts and requires adversarial tests,
    and whether the host has a suitable runtime is unchecked.
  - Where the code lives is unstated,
    and a new package carries README,
    lint and test requirements.
  - Its update path is unstated:
    every change needs a manual copy to the host.
  - No runbook exists.
- **Cutover order.**
  The live root is `/srv/ssg-test` (decisions 131).
  Pointing Caddy's root at a `current` symlink before the first release is unpacked serves nothing.
  The runbook must seed `current` first,
  convert the directory,
  keep a copy of the old block,
  and only then reload Caddy.
- **Basis:**
  [read].

### 8. Artifact contents contradict the `.zst` decision

- **Where:**
  Proposal 721 says the tarball holds "served files only (`.zst` companions stay on the origin)".
  Decisions 202-203 say the build keeps writing `.zst` because the origin serves them with `precompressed`.
- **What fails:**
  - Nothing on the origin creates companions,
    so excluding them silently loses compression.
  - Including them leaves 187 files with no digest in the 245-file manifest,
    so "verify every file digest" (proposal 816-817) is incomplete for them.
- **Fix:**
  - Ship the full `dist/` in the release.
  - Cover the companions by the archive digest or a decode check.
  - Add an origin check that a `zstd` request decodes to the same digest.
- **Basis:**
  [measured] on the stale `dist/`:
  432 files,
  187 `.zst`,
  245 others.

### 9. Fastly static publisher facts are unchecked for this layout

- **Where:**
  Proposal 553-554,
  559-560,
  571-573 and 749.
- **Gaps:**
  - The proposal sets `staticItems` to "the fingerprinted directories".
    This site has none:
    fingerprinted files sit at the root beside HTML (`apple-touch-icon.dccc391218.png` next to `about.html`) [measured].
  - The publisher README (fetched) describes `staticItems` as directories with "a long TTL" (lines 581-582).
    It says `hiddenItems` use "the same format" including `re:/regex/flags` (line 561),
    so a regex may work [guess].
  - No `immutable` or `no-cache` header strings are documented.
    The check asserts exact `Cache-Control` on all four names,
    so the Fastly check may be unreachable without app code the proposal said it would not write.
  - `notFoundPageFile` is served only to requests that accept HTML (README 575-577).
    A missing image URL therefore answers differently from CloudFront and Caddy.
  - Whether `/en` resolves to `en/index.html` under `autoIndex` is not documented in what I read.
    The CloudFront option adds `en.html` aliases (proposal 405-406) and the Fastly option adds none.
  - Hidden files need app version 8.1 (README 55 and 611).
- **Fix:**
  Test on a throwaway Compute service.
  Define the check as per-target policy classes if the exact strings cannot be set.
  Carry the vetting step (decisions 210) and the Fastly CLI and runtime into the toolchain plan.

### 10. Files with no cache policy

- **Where:**
  `README.md:288-302` and proposal 399-402 define two classes only:
  fingerprinted and HTML.
- **What is left out:**
  `dist/` also holds `pagefind/` (about 50 files,
  including the unhashed `pagefind-entry.json` and `pagefind.js`),
  `robots.txt`,
  `manifest.webmanifest`,
  `en/rss.xml`,
  `ca/rss.xml` and `zh/rss.xml`,
  and the `.mdx` sources [measured].
- **What fails:**
  With no header,
  browsers apply heuristic freshness,
  so a stale search entry file after a publish is possible [guess].
- **Fix:**
  Default every non-fingerprinted file to `no-cache`.
  Put the table in the manifest.
  Have the check assert every file,
  not a sample.

### 11. The survey does not certify the artifact that will ship

- **Where:**
  - It built at worktree HEAD `906984403c` on the owner's machine (survey 21).
  - The publish builds on a GitHub runner (proposal 694-699).
  - Issue 3489 (build output depends on locale) was "not testable on one host" (survey 203).
- **Gaps:**
  - The content rewrite,
    translations,
    fixes,
    the todo removal,
    the not-found page and search changes all follow the survey.
  - Unexamined surfaces (survey 249):
    keyboard and focus,
    widths between 320 and 1280,
    print,
    Firefox and Safari,
    the Catalan quiz page,
    and 42 external links.
  - The contact page's external links matter most for a job-search site.
- **Fix:**
  Re-run the 480-load sweep on the runner-built release asset served by Caddy before the publish.
  Fetch every external link on the refreshed contact page.

### 12. The held branch overlaps the quiz-colour fix

- **Where:**
  `fix/ssg-aquati-cat-ready-bugs` is ahead of main by `7c8530f8b6`,
  `4b56a3a235`,
  `af11e78eb7` and merge `85348f9688` [measured].
  They take the verdict colours from theme tokens.
  `README.md:307-314` records the owner's 2026-11-10 answer that it "lands as it stands".
  Decisions 149-151 plan a separate fix and never mention it.
  The survey measured main without it (survey 99).
- **Fix:**
  Land the branch first,
  re-measure contrast,
  then add only what remains,
  such as the non-colour channel the UI rule asks for.
  I did not read the branch diff.

### 13. The survey evidence expires

- **Where:**
  Decisions 141-142 cite the report "until it expires".
  Survey 11 says `keep/` expires a day after its last change.
  Survey 7 says the coordinator must save it.
- **What fails:**
  The numbers behind the adopted fixes (84px,
  3.76:1,
  4.02:1,
  3.34:1,
  17 plus 1 pages) would vanish.
- **Fix:**
  Copy the report and the key screenshots into repository records now.

### 14. Other uncovered visible defects

- **Root chooser pages.**
  The 18 root-level pages (`/about` and so on) have the raw slug as heading,
  the title "about | Aquaticat" and `lang="ca"` (survey 80).
  Decisions 150-153 fix only the fallback sentence and links,
  and these pages stay reachable.
- **Callout accents.**
  Issue 1540 covers callout accents too,
  and all callouts look alike (survey 179 and 190).
  Decisions 149-151 cover only the quiz part,
  although the owner's rule is to fix issues a visitor can see (139-141).
  Either fix them or record that 1540 stays partly open.
- **Date wrap.**
  At 320px the date breaks inside the date (survey 175).
  Cosmetic,
  and a real run met it.
- **Ticker.**
  Live has an extra ticker line on 113 of 115 pages that main dropped (survey 222).
  Whether that is intended is not recorded,
  and decisions 186-187 translate "the lines" without saying which.

### 15. The line-wrapping tool is unnamed and its ordering is unstated

- **Where:**
  Decisions 155 say "the tool that wrapped the source lines is fixed too" without naming it.
- **Evidence:**
  - Commit `72c435aedf` (2026-11-28T18:15:40-05:00,
    `style(ssg-aquati.cat): break lines at the prose break points the Markdown rule names`) touched `magicbread.mdx` [measured].
  - `magicbread.mdx` lines 68-72 show "MagicBread."
    then "ca as the name" [measured].
  - `README.md:93-95` shows the same split in "github."
    then "com".
- **What fails:**
  The tool must be fixed before the content rewrite,
  or the new about and resume pages get re-wrapped.
  The existing breaks also need repair.
- **Fix:**
  Name the tool,
  fix it,
  add a test that `.ca` and `.cat` survive,
  then rewrite.

## Low

Each is one sentence,
and "met" means whether a real run has met the state.

- Proposal 92 says "245 of them without a `.zst` companion",
  but 245 is the non-`.zst` count and 187 are companions (measured,
  stale `dist/`,
  not met by a run).
- Proposal 174 says `.tar.zst` and proposal 721 says `.tar.gz`;
  the host needs the matching tool (not met).
- The `ln --symbolic --no-dereference --force` rollback at proposal 834 may unlink before it links,
  leaving `current` briefly missing;
  a rename of a temp symlink is atomic (guess,
  not met).
- A `production` environment with required reviewers (proposal 818) is available because the repo is public (measured:
  `private: false`);
  whether the sole owner can approve their own run is unread (not met).
- The AWS trust policy must name `Aquaticats/Monochromatic`;
  the old `Aquaticat` URL answers 301 to it (measured).
- `README.md:127-139` and `cloudfront/README.md` go stale once the origin changes;
  update them in the same change (not met).
- Nothing blocks a publish before the new resume PDF arrives (decisions 108);
  a workflow check that the PDF changed would close it (not met).
- Decisions 252-257 list only the PDF path as open,
  while the items above are undecided (not met).
- No in-repo reader of this repo's `releases/latest` exists (`rg` found only other repos' URLs),
  but an outside reader could see a site release as "latest";
  set the release not to be latest (the exact option name is a guess;
  verify it).
- GitHub's unauthenticated limit of 60 reads an hour is from memory and decisions 201 already say to confirm it;
  other programs on the host's address share it (not met).
- A hand-run workflow must be on the default branch to be listed (guess,
  not met).
- Todo removal:
  - tag `meta` is shared with `design-file.mdx`,
    so only the `todo` tag page goes;
  - `rg` found no `src/*.ts` reference to todo;
  - `/en/todo`,
    `/ca/todo`,
    `/zh/todo` and `/todo` will answer the not-found page (not met).
- A direct request to `/404.html` may return 200 on some targets and 404 on others;
  the check's sample does not include it (not met).

## What I found sound

- **Decisions file:**
  - The rounds,
    timestamps and scope are consistent with each other.
  - The adopted defect list matches the survey's D1 to D9:
    D1 to D6 and D8 by the adopted list,
    D7 by the sixth-round `localStorage` decision,
    and D9 by the todo removal.
- **Survey method:**
  It used positive controls (blocked font,
  injected low-contrast element),
  dropped its false positives,
  and honestly lists what it could not do.
- **Proposal constraints:**
  - No agent credentials;
    AWS by OIDC;
    Fastly has no federation;
    least-privilege ordering.
  - The check compares decoded digests and policy headers,
    never transferred bytes.
  - Fingerprinted assets are written before HTML.
  - One build on a runner beats building twice.
- **Origin pull:**
  It needs no credential,
  and the repo is public (measured),
  so unauthenticated release reads work.
- **Host:**
  Caddy there is self-managed and hand-edited with `systemctl reload caddy` (`doc/runbook/deploy-pnpr-registry.md:161-185`).
  A symlinked root is plausible,
  and the hand-kept block matches that practice.
- **No other workflow wakes on a site release:**
  No workflow in this repo triggers on release or tag events.
  `crate-release.yml:21-23` records that `GITHUB_TOKEN` events do not start other workflows.
- **CloudFront Free-plan facts:**
  The Free plan rejecting a custom cache policy and allowing functions matches `cloudfront/README.md:8, 130-131`.

## Not checked

- No live request to AWS,
  Fastly or the host,
  and no run of Caddy serving requests.
- `doc/troubleshooting/aws-cloudfront-mirror.md` and the Fastly troubleshooting doc.
- The branch diff for `fix/ssg-aquati-cat-ready-bugs`.
- Most of `src/`.
