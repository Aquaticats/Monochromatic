<!-- Kept in the repository on 2026-12-02T23:37:00-05:00 by the session grilling the owner on the site update, because its scratch copy expires a day after its last change. The cross-vendor read of the site-update design by a Pi run on DeepSeek, started 2026-12-02T22:34:50-05:00, before the eighth round chose systemd-sysupdate. Its claim under "What I checked and found sound" that every post's oldest author date is 2026-07-15 is wrong: `git log --follow` without `--reverse` follows the history back (see the decisions file's corrected fact). Unapproved and non-final. -->

# Review: the aquati.cat site-update design, before the owner confirms it

Unapproved and non-final.
Written 2026-12-03 by a Pi run on DeepSeek,
in a worktree of `main` at
`/home/user/Monochromatic/.claude/worktrees/ssg-aquati-cat-site-update-design-cross-vendor-review-2026-12-02`.
The owner has declared nothing here complete.
This review edited no tracked file and made no commit,
touched no live resource,
and made no credentialed call.

Read whole before answering:
`package/ssg/aquati.cat/TODO.site-update-decisions-and-open-questions.md`,
the proposal from `git show e7ba82900d:package/ssg/aquati.cat/PROPOSAL.deploy-to-the-origin-and-both-mirrors.md`,
the survey at `~/temp/agent/ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/report.md`,
`package/ssg/aquati.cat/{README.md,Caddyfile,mise.toml}`,
and `package/config/tofu/hetzner.tf`.

Basis marks:
**[R]** a real invocation this run (command output,
probe,
or fetch);
**[S]** the source text I read,
quoted with its path and line;
**[G]** a guess.

## The answer in one paragraph

No,
not as it stands.
The shape is sound and most of the owner's decisions are buildable,
but the owner's fifth-round change of route (a GitHub release asset,
decisions line 116) was never carried into the proposal that the design then relies on,
and three separate dependencies of that route are unbuilt or wrong:
the workflow token cannot create a release (High),
the artifact it would carry drops the `.zst` companions the origin is meant to keep serving (High),
and nothing states how the origin learns of,
verifies and swaps a release (High).
The hand-kept Caddy block is the second weak part,
and not only because the owner must remember it:
the block the repository would document cannot deliver the `no-cache` header the design promises and the
mirror check asserts,
because Caddy matches the request path before `try_files` rewrites it (High,
measured).

## Findings

### H1. The publish workflow's token cannot create the release the origin pulls

What is wrong:
the chosen route needs a GitHub release per publish,
and the proposal grants the workflow's own token read access only.

Where:
proposal line 792,
"GitHub,
the workflow's own token:
`GITHUB_TOKEN` with `contents: read`,
and `id-token: write` for the AWS federation;
no stored secret exists for either."
Against decisions line 116,
"The origin gets each build as a GitHub release asset that a timer on the Hetzner server pulls."

What fails:
the workflow's release step answers 403 and no site release exists.
GitHub's own page for that endpoint states the token "must have at least one of the following permission sets:
'Contents' repository permissions (write)" [S:
`https://docs.github.com/en/rest/releases/releases#create-a-release`].
This repository already sets `contents: write` on the two release jobs that create releases
(`.github/workflows/ide-release.yml`,
`.github/workflows/crate-release.yml`) [S].

Fix:
give the release job `permissions: { contents: write }`,
keep `contents: read` on the build job,
and say in the design which job is the only one that writes to the repository,
as `ide-release.yml` already does.

### H2. The artifact drops the `.zst` companions the decision says the origin keeps serving

What is wrong:
the decision keeps the compressed companions because the origin serves them through `precompressed`,
and the artifact that will feed the origin is defined to exclude them.

Where:
decisions line 202,
"The build keeps writing `.zst` companions,
since the origin serves them with `precompressed`;
the mirrors compress on their own."
Proposal lines 720 and 721,
"`site-<build-id>.tar.gz`,
where the build id is a second-precise UTC timestamp plus the commit's first twelve characters,
holding the served files only
(`.zst` companions stay on the origin)."
The proposal's own measurement makes the size of the loss plain:
432 files,
245 of them served,
so 187 companions are what the tarball leaves out [S,
proposal line 2].

What fails:
the origin unpacks a release with no `.zst` file,
`precompressed` finds nothing to serve,
and `aquati.cat` transfers whole files while the decision states it transfers compressed ones.
No assertion in the mirror check can see it:
the check compares decoded bodies,
and a decoded body is identical either way [S,
proposal line 756].

Fix:
either include the companions in the artifact (the receiver then gains nothing and the tarball is bigger),
or have the receiver generate them after unpacking with a recorded `zstd` on the host,
and add one assertion to the check:
fetch one HTML path with `Accept-Encoding: zstd` and require a `zstd` response on the origin only,
with a positive control that proves the probe can tell the two apart.

### H3. The origin's side of the deploy has no contract: commit point, download, verify, swap, readiness

What is wrong:
the proposal's ordering and its single commit point were written for the route the owner rejected.
Nothing replaces them for the route the owner chose.

Where:
proposal lines 728 to 734,
"1.
fingerprinted assets,
because new HTML may name them and the names are new; 2.
`site-build.json` ...;
3.
the pointer for the origin's timer,
`builds/current.json`,
on the S3 copy last of all,
because that write is what starts the origin's swap; 4.
stale keys are pruned after the pointer is live ...
That order makes the pointer the single commit point for the origin,
and the manifest the single commit point for the check."
The S3 bucket is now only CloudFront's origin (decisions line 196),
so nothing writes a pointer that starts the origin's swap.

What fails:
whoever builds this must invent,
without a decision:
which write makes a release visible to the timer at all (the release is created whole or not at all,
so the asset and the release are one event,
but no one says whether the release is created before,
with,
or after the mirror uploads);
what the timer does when a tag says `site-` and its asset is missing or short;
how long the workflow's verify job waits;
and what makes the origin ready,
since the pack's own readiness is a symlink rename no other party sees.
The first publish is also the first exercise of that contract (decisions second round),
so an invented contract fails where it is most expensive.

Fix:
one paragraph in the design,
replacing proposal lines 728 to 734:
the release,
created with every asset at once,
is the origin's commit point;
the mirrors' writes come after the origin answers `/site-build.json` with the new build id;
the verify job polls that one path with a stated deadline and a stated interval;
the previous release's tag is recorded as the rollback pointer.

### H4. The reference Caddy block never sends `no-cache` on a clean URL, so the check would fail on the origin

What is wrong:
the decision promises the origin sends the cache headers the README promises,
the mirror check asserts `Cache-Control: no-cache` on HTML at all four names,
and the block the repository would document sets that header only on a request whose path already ends in `.html`.

Where:
`package/ssg/aquati.cat/Caddyfile` lines 9 and 10,
"`@html path *.html`" then `header @html Cache-Control "no-cache"`.
`package/ssg/aquati.cat/README.md` lines 297 to 302,
the cache-header contract.
Decisions,
the adopted fix list,
"The origin sends the cache headers `package/ssg/aquati.cat/README.md` promises".
`caddy adapt` on that file puts the two `header` routes before the `try_files` rewrite route [R,
`keep/caddy-directive-order.txt`],
so the matcher sees the request path,
not the rewritten one.

Measured,
with caddy v2.11.9 on loopback and that Caddyfile [R,
`keep/caddy-headers-and-404-probe.txt` and `keep/caddy-header-probe-clean-urls-second-pass.txt`]:

- `GET /en/about` 200,
  no `Cache-Control`;
- `GET /` 200,
  no `Cache-Control`;
- `GET /en` 200,
  no `Cache-Control`;
- `GET /ca` 200,
  no `Cache-Control`;
- `GET /en/tag/interactive` 200,
  no `Cache-Control`;
- `GET /en/about.html` 200 with `Cache-Control: no-cache`;
- `GET /index.html` 200 with `Cache-Control: no-cache`;
- `GET /styles.ff45fb5dc8.css` 200 with `Cache-Control: public, max-age=31536000, immutable`.

Every internal link on the site is a clean URL,
so the header reaches a visitor only when they type `.html` by hand.

What fails:
the origin keeps answering without `no-cache` on `/`,
`/en`,
`/ca` and every post,
exactly as the live site does today,
and the verify job's assertion on those same five paths fails on every publish.
The hand-kept block also makes it invisible until then.

Fix:
state the header rule as one that survives the rewrite.
Two shapes work and are cheap to test:
match on a path matcher for the rewritten name (`@html path *.html` moved after `try_files` inside a `route`,
or `header` inside the `file_server` route),
or send `Cache-Control: no-cache` for everything
and override it for the fingerprinted paths with a `header` that comes later.
Then add a repository test that runs `caddy adapt` and asserts the header on a clean URL,
so the documented block cannot regress to this shape again.

### M1. "A tag prefix of its own that the timer selects" names no mechanism, and the obvious one breaks within days

What is wrong:
the decision says which releases are site builds and never says how the timer finds the newest one.
The proposal's `releases/latest` URL is rejected by the decision,
and no replacement is described.

Where:
decisions lines 120 to 122,
"So the site's releases carry a tag prefix of their own that the timer selects,
never 'the latest release'";
proposal line 174 and 175 still offer `releases/latest/download/site.tar.zst`.

Measured this run [R]:
`gh release list --limit 1000` reports 318 releases,
and the newest 100 span 2026-11-15 to 2026-12-03,
with 17,
18,
21 and 10 releases created on four consecutive days.
GitHub's release listing is paginated,
30 per page by default,
and the documentation of the release object says `created_at` "is the date of the commit used for the release,
and not the date when the release was drafted or published" [S,
same page as H1].

What fails:
at that cadence the default page holds about two days of releases,
so a scan that reads page one and
filters for the `site-` prefix stops finding the newest site release within days and the origin silently
stops updating;
and because the sort key is the tagged commit's date,
a site publish of an older commit sorts below newer package releases at once.

Fix:
name the mechanism in the design:
either an explicit `--tag site-<build-id>` written into the timer's configuration by the publish (no discovery at all),
or paginated listing with a stated page cap and the rule for what happens when no site tag is found in it.
Whichever it is,
the verify job's deadline must be longer than worst case timer plus swap.

### M2. The host-reach check has no owner and no fallback, though the ranges already answer most of it

What is wrong:
the decision requires a measurement from the host before the timer is relied on,
and no step,
owner or runbook entry performs it.
It also names no fallback if it fails,
and the fallback the proposal ranked first (the mirror bucket pointer) is excluded by the owner's choice.

Where:
decisions line 122,
"the firewall reach is measured before the timer is relied on";
decisions lines 205 to 209 list the owner's one-time steps and do not include any measurement;
proposal line 870,
"That the host can resolve and fetch `release-assets.githubusercontent.com` ... needs
one `curl` from the host before that route is picked."

What fails:
the first publish,
which is also the only publish,
either skips the measurement (and the route is unverified) or fails at the step nobody owns.
The risk behind it is smaller than the proposal feared:
`release-assets.githubusercontent.com` resolved to 185.199.108.133 through 185.199.111.133,
and `185.199.108.0/22` is in the `hooks`,
`web`,
`api` and `git` lists that `hetzner.tf` fetches into
`local.cdn_ips` (`package/config/tofu/hetzner.tf` lines 360 and following) [R and S].
Those entries are also widened rather than narrowed:
`cdn_ips_v4_greedy` turns each into a `/12`
(`hetzner.tf` line 588),
so the applied rule for `185.199.108.0/22` is `185.192.0.0/12` [S].

Fix:
one numbered line in the owner's runbook,
before the timer is enabled:
run `curl --location --max-time 20 --output /dev/null --write-out '%{http_code}\n' <the asset URL of the
first site release>` on the host and require a 200,
plus one sentence saying what the owner does if it is not.
That sentence turns the missing fallback into a named exit.

### M3. Three credentialed owner steps are missing from the list of owner steps

What is wrong:
the design's list of what only the owner can do omits three edits that need credentials the decisions
say agents do not hold,
and one of them touches a live distribution.

Where:
decisions lines 205 to 209,
"The one-time setup steps (the AWS role and bucket,
the Fastly Compute service and token,
the server's timer and Caddy block) are the owner's to run from a runbook,
since no host,
AWS,
Fastly or DNS credential is shared with agents."

Missing from that list:

- the CloudFront distribution edit itself:
  the origin swapped to the bucket,
  the origin-override function detached,
  the rewrite function attached,
  `403` and `404` mapped to `/404.html`,
  compression on (proposal,
  "The design end to end",
  item 2).
  This is the largest change to a live resource in the whole design,
  and both mirror names live on it;
- the DNS change for `fastly.aquati.cat` when it moves to the Compute service,
  and the certificate or
  TLS subscription check that goes with it (decisions line 123 says the certificate "is to be checked
  during the move" and names nobody);
- creating the repository secret that holds the Fastly token (decisions line 127 says "a Fastly token
  in the repository's secrets";
  only the owner holds its value).

What fails:
the first publish waits on steps nobody listed,
and a mistake in the CloudFront edit takes down both
`amazon.aquati.cat` and `mirror.amazon.aquati.cat` with no rollback recorded.

Fix:
add each to the owner's runbook with its check,
and add one line to the design saying that the mirror
names answer from the old origin until the CloudFront origin swap is verified,
so the two names' blast radius is stated rather than assumed.

### M4. Nobody owns writing, delivering and updating the receiver on the host

What is wrong:
the route needs a new program on the host,
and the design gives it no home,
no language,
no delivery path and no update rule,
on a machine no agent may reach.

Where:
proposal,
"Option 1" cons,
"one new program and one unit on the host,
written and reviewed by us";
the same section's "Set up by:
the owner,
once,
over SSH,
which is the one place the owner's own access is used" covers the install,
not the code.

What fails:
either the owner hand-writes a verifying receiver,
or the program lives outside the repository and drifts from the manifest format the publish and the mirrors share,
which is the exact failure the design exists to remove.
The proposal's own requirement is strict ("refuses any path that escapes the release directory,
and writes nothing outside it"),
so hand-writing it is not a small thing.

Fix:
put the receiver in the repository with tests (it is a program,
not a credential),
have the owner copy one file and one unit from the repository as numbered runbook steps,
and add a test that the receiver's manifest parse matches the publisher's writer.

### M5. Swapping Caddy's root to the symlink before any release exists takes the site down

What is wrong:
the root change and the first release are two steps,
and the design orders the root change as setup
("On the host,
over SSH:
a releases directory,
the receiver,
one `systemd` timer,
and the Caddy site block's root pointed at the `current` symlink",
proposal,
"The design end to end",
item 4) without a step that puts content behind `current` first.

Where:
that sentence,
plus decisions line 131,
"The site block the server runs today is `root * /srv/ssg-test`".

What fails:
between the paste and the first successful swap,
`aquati.cat` answers 404 for every path,
including `/` and `/site-build.json`,
so the verify job cannot even see the old build.
Measured on the same Caddyfile behaviour:
a path with no file answers 404 with the not-found body [R,
`keep/caddy-headers-and-404-probe.txt`].

Fix:
make it one step in the runbook:
create `/srv/aquati.cat/releases/<today>` as a copy (or hardlink farm) of `/srv/ssg-test`,
point `current` at it,
verify `aquati.cat/` serves the old build,
and only then reload the new block.

### M6. The mirrors are written before the origin's commit point, so the first publish has no recovery order

What is wrong:
the accepted order publishes both mirrors before the origin has the build,
and the first publish has no previous mirror generation to promote.

Where:
proposal lines 728 to 734 (the pointer is written last,
after the mirror writes),
and the rollback section,
"CloudFront:
re-run the publish for the previous commit" and "Fastly,
Compute route:
promote the previous collection".

What fails:
if the origin step fails on the first publish,
`amazon.aquati.cat` and `fastly.aquati.cat` serve a build
that `aquati.cat` does not,
there is no previous collection to promote,
and the design's only stated recovery is to publish again,
which is the step that just failed.
Version divergence is visitor-visible:
the same URL serves two different pages under two names.

Fix:
order the writes so the visible pointers flip last and reversibly:
origin release,
then origin verified,
then the mirrors' pointer or collection promoted,
with the previous (possibly empty) state named for each so a failed first publish has a stated end state.

### M7. The documented block cannot be checked here, and nothing compares it with the code

What is wrong:
the owner chose a hand-kept block,
so the only guard against drift is a document plus a human paste,
and the design adds no machine check that the document and the code agree.

Where:
decisions lines 178 to 180,
"The server's Caddy site block stays hand-kept:
the repository documents the exact block the server must hold,
and the owner pastes it when it changes."
The block also carries `import tls13` (decisions line 131),
and that snippet exists only in the private file:
`caddy adapt` on a block containing it answers "File to import not found:
tls13" [R,
`keep/caddy-probe-Caddyfile-used.txt` and the `adapt` run].
The repository's `Caddyfile` in turn has `root * dist`,
no `precompressed`,
and no `handle_errors`
(`package/ssg/aquati.cat/Caddyfile` lines 1 to 11).

What fails:
the paste is the only moment the two are reconciled,
the checks are the publish's assertions,
and the divergence is exactly the one that exists today (proposal,
"The cache headers the README promises do not reach a visitor":
the live origin runs a different file from the repository's).
Two of the three deltas are silent:
`precompressed` decides whether `.zst` is served at all,
and the header matcher decides H4.

Fix:
keep the block in the repository with the private parts behind a documented `tls13` stub,
so `caddy adapt` validates it (a fixture snippet is enough for the import to resolve),
and add a task that adapts both files and fails on any difference other than `root`,
`import` and the site address.
Since H4's fix changes the header matcher,
write that test before the first publish,
not after.

### M8. Two cache-header gaps the design's own check does not cover

What is wrong:
neither a missing fingerprinted asset nor `/site-build.json` gets the header the design intends.

Where,
both measured on the repository's Caddyfile with caddy v2.11.9 [R,
`keep/caddy-headers-and-404-probe.txt`]:

- `GET /missing.aaaaaaaaaa.css` answers `404 Not Found` with `Cache-Control: public, max-age=31536000, immutable`,
  because the hashed-path matcher matches the request path and runs before `file_server` decides the file is absent;
- `GET /site-build.json` answers `404` here only because the file does not exist in a build;
  the header question is decided by the same two matchers,
  and neither covers `.json`
  (`@hashed` needs a 10-hex infix,
  `@html` needs `.html`),
  so the origin would send `site-build.json` with no `Cache-Control` at all,
  while the CloudFront copy is given `no-cache` in object metadata
  (proposal,
  question 2,
  option 1).

What fails:
a browser or an edge that asks for a fingerprinted asset during a staged publish can hold the 404 for a year,
which survives the moment the file arrives and looks like a permanently missing stylesheet;
and an old `site-build.json` cached without a directive lets the verify job report the previous build.

Fix:
make the origin send `no-store` (or `no-cache`) on any 404 from `handle_errors`,
so an error cannot be cached for a year,
and add `site-build.json` to the no-cache rule and to the check's assertions.

### M9. GitHub release mechanics the design does not state

What is wrong:
two properties of the repository's release setup decide behaviour here and are unmentioned.

Where:
`.github/workflows/ide-release.yml` records the first,
"Immutable releases (repo setting) means `gh release create` must include every asset at creation time;
you cannot add files later";
GitHub's page for the endpoint records the second,
`make_latest` "Defaults to `true` for newly published releases" [S,
same page as H1].

What fails:
a publish that uploads after creating the release cannot,
so the one-shot shape is forced,
and a rerun
whose tag already exists has no stated behaviour (create fails,
or overwrites nothing);
and each site publish takes the repository's "Latest" badge from the package releases,
so the project's public releases page starts announcing a website build as its newest release.

Fix:
state the one-shot creation,
the rerun rule (reuse the tag if the asset digest matches,
otherwise a new build id),
and pass `make_latest: false`.

### L1. Three survey items that no decision names

What is wrong:
the survey's defect list and the decision's fix list do not pair up exactly,
and the gap is in issues the decision cites.

Where:
the survey's D10 lists "Dates differ by language" (`/en/todo` "Published:
Feb 02,
2025" beside `/ca/todo` "12 de maig del 2026"),
a date that breaks inside itself at 320px,
and "Callouts on `/en/mdx` look alike
(icon and word differ,
no accent colour)",
attributed to issue 1540.
The decision names 1540 only for the quiz,
"Quiz answers show right and wrong by red or green label colour alone ... (issues 1540,
2586 and 2588)".

What fails:
issue 1540 stays half-fixed and the callouts stay indistinguishable,
which is the same visitor-visible defect the owner said to fix;
and the differing dates ship as they are.

Fix:
one sentence each in the decisions file:
that the callout accents are in scope with 1540,
and that per-file git dates make a language pair's dates differ unless the two files are committed together,
so the decision is either "commit each pair together" or "accept differing dates".

### L2. The refresh will date every page it touches, and nothing decides that

What is wrong:
dates come from git history with no opt-out,
so this update's commits become every changed page's "updated" date,
visible to a visitor.

Where:
`package/ssg/aquati.cat/README.md`,
"Every commit touching the file bumps `updated`,
including trivial edits;
there is no opt-out",
and the survey's observation that main already renders "Jul 15,
2026" on 35 post pages because of the bulk rename `ece5b7553f`.

What fails:
after this update,
every touched page says it was updated on the publish day,
including the translations committed in the same change,
which is what the site already looks like after `ece5b7553f`.

Fix:
one line in the decisions:
accepted,
or the fingerprint cache's date rendering gets an explicit
"updated" source for this update (which contradicts the README,
so it needs the owner's answer first).

### L3. The artifact's name and compression disagree between two places, and one form needs a tool on the host

What is wrong:
the design names the artifact `site-<build-id>.tar.zst` in one place and `site-<build-id>.tar.gz` in another,
and a `.tar.zst` must be unpacked on the host.

Where:
proposal line 174,
"`site-<build-id>.tar.zst` and its manifest";
proposal line 720,
"`site-<build-id>.tar.gz`".

What fails:
the timer must know one name and one decompressor,
and I found no statement that the host has `zstd` available to the receiver's user [G:
not measured,
and I could not reach the host].

Fix:
pick one name in the design and record the measured `zstd` version on the host beside it,
or ship plain `.tar` plus the existing digests.

### L4. Two smaller spec mismatches

What is wrong:
the Fastly route's configuration names something this build does not have,
and the CloudFront error mapping is broader than the problem it solves.

Where:
proposal,
question 3 option 1,
"`server.staticItems` naming the fingerprinted directories",
against a build whose fingerprinted assets are root-level files (`/styles.ff45fb5dc8.css` in
`package/ssg/aquati.cat/dist`) with only `client/` and `pagefind/` as folders [S];
proposal,
question 2 option 1,
mapping both `403` and `404` to `/404.html`.

What fails:
the long TTL on static items may not reach the root-level assets,
and the fine print of that configuration is what the owner was told would be free;
mapping `403` hides a genuine bucket or OAC permission error behind the site's not-found page,
which is the error an operator will most want to see during the origin swap.

Fix:
name the static items by pattern rather than by directory,
and map `404` only,
or log a distinctive header on the `403` mapping.

### L5. If technology vetting rejects the Fastly static publisher, the fallback costs money nobody approved

What is wrong:
the Fastly route depends on an unvetted Labs product,
and the ranked fallback is the VCL plus Object Storage route,
whose storage is a paid add-on.

Where:
decisions line 210,
"Fastly's static publisher is a new dependency and goes through the repository's
technology vetting before it is built on";
proposal,
"What Fastly permits and charges",
"Fastly Object Storage is an add-on and is priced in addition to Fastly services".

What fails:
a rejected vetting leaves the owner's "make Fastly serve its own copy" decision without an approved route,
at the end of the update,
with the publish waiting.

Fix:
record the fallback and its monthly cost in the decisions now,
so a rejection is a choice already made.

## What I checked and found sound

- **The origin side of the not-found decision is achievable.**
  `handle_errors { rewrite * /404.html; file_server }` answers `404 Not Found` with the page's body,
  measured on the same Caddy [R,
  `keep/caddy-headers-and-404-probe.txt`].
  The absent `dist/404.html` is real [R:
  `ls` finds none],
  and the decision assigns the build to gain it,
  so that part is owned.
- **`precompressed` and the `.zst` companions fit together on the server.**
  A bare `precompressed` inside a `file_server` block adapts,
  and defaults to `br`,
  `zstd` and `gzip` [R];
  only the inline form fails ("wrong argument count").
  So the block as recorded in decisions line 131 is coherent,
  and `zstd` is in it by default.
- **The release-asset host is inside the ranges `hetzner.tf` already applies.**
  `release-assets.githubusercontent.com` resolved into `185.199.108.0/22`,
  which is in the `hooks`,
  `web`,
  `api` and `git` lists the file fetches,
  and the applied rules are wider than the lists [R and S,
  `hetzner.tf` lines 360,
  588].
  The proposal's "not obviously inside `api.github.com/meta`" is therefore answerable today,
  and it is the one assumption in its list that a read settles without a host.
- **Inbound access is as the proposal says.**
  `ssh_in_rules` opens port 22 only to the home-ISP and Coolify ranges (`hetzner.tf` lines 687 and 834),
  so no option that needs GitHub to reach the host is available without a firewall change,
  and the chosen pull route needs none.
- **The artifact's size is not a constraint.**
  GitHub's release asset limit is 2 GiB and the measured build is 9,349,719 bytes compressed [S,
  proposal line 4 and its references].
- **No other workflow fires on a site release or tag.**
  `grep` over `.github/workflows/` finds no `release:` trigger and no `push: tags:` trigger;
  the `release:` hits are job names [R].
- **The proposal's full-history checkout covers the git-date trap.**
  `package/ssg/aquati.cat/README.md` says shallow clones fall back to `gh api` for `published`,
  and the proposal's runner "checks out with full history (the post dates come from `git log`)" [S],
  so the build's most fragile dependency is named and handled there.
- **The decisions' git-date fact matches git.**
  For `en/todo.mdx`,
  `ca/todo.mdx`,
  `en/about.mdx`,
  `ca/about.mdx` and `en/magicbread.mdx` the oldest and newest author dates are both `2026-07-15T18:55:38-04:00` [R,
  `git log --follow`].
  See L1 for the survey observation this does not explain.
- **The fix list covers the survey's big items.**
  D1 (search at 320px),
  D2 (fallback sentence),
  D3 (quiz colour),
  D4 (stray spaces and hyphen breaks),
  D5 (sideways overflow),
  D6 (card dates),
  D7 (theme toggle),
  D8 (ticker and tag names),
  D9 (todo page) and D10's search and manifest items each have a sentence in the decisions or a later round's decision.
  Only L1's three items are missing.
- **Nothing in the decisions makes a visible thing worse than main**,
  apart from the date effect in L2.
  Removing the todo page is covered by the same round's not-found decision.

## What I did not check

- I made no call to AWS,
  Fastly,
  Cloudflare,
  Njalla,
  Coolify,
  the Hetzner host or GitHub's write endpoints;
  every provider statement above rests on the repository's records and on GitHub's documentation page.
- I did not run `mise run build`,
  so `dist/` is as the survey left it,
  and `site-build.json` was tested only
  as an absent path.
- My Caddy probe used the repository's `Caddyfile` with three deviations from production:
  `root` pointed at a reflink copy of `dist` in the scratch folder,
  a `handle_errors` block was added,
  and a hand-written `404.html` was placed in that copy.
  The config is saved at `keep/caddy-probe-Caddyfile-used.txt` [R].
  I did not test the production block itself,
  which the repository does not hold (M7).
- I did not measure the host's outbound fetch,
  the timer,
  the receiver,
  CloudFront,
  or Fastly.
  I did not probe `bro`/`gzip` negotiation,
  which the check deliberately ignores.
- Whether the host has `zstd`,
  `tar` with `--zstd`,
  and a `systemd` that runs a timer for this unit is a guess [G].

## Where I disagree with the brief's reading

The brief reads the release-asset route and the hand-kept Caddy block as the weakest parts,
because each depends on something unmeasured or on the owner's memory.
I agree they are the weakest parts and disagree about why.

- The hand-kept block's real hazard is not the forgotten paste.
  It is that the block the repository would document cannot pass the design's own assertion,
  and I measured that (H4).
  A remembered paste of the right block still fails on `/`,
  `/en` and `/ca`.
- The release route's real hazard is not the unmeasured firewall.
  Reading `hetzner.tf` and GitHub's meta list settles that in the route's favour (M2).
  The hazards are the token (H1),
  the artifact's contents
  (H2) and the missing origin contract (H3).
- I add a weak part the brief did not name:
  the first publish is also the first exercise of five one-time steps,
  and with the mirrors written before the origin (M6) and the root swapped before any release exists (M5),
  its failure mode is a live site that is down or split,
  not a publish that waits.

## Processes and units

No process and no `systemd-run` unit that this run started is left.
Two loopback Caddy probes ran as `systemd-run --user --scope --slice=agent-work.slice --collect`
(units `run-p2411339-*` and `run-p2484375-*`);
both were stopped,
their scopes collected,
and `systemctl --user list-units --all` names neither [R].
`ps` shows no `caddy` process of this run,
and nothing listens on 4479 or 2019 [R].
No synthetic load was generated:
the only repeated command was a handful of `curl` requests.

## Files this run wrote

Under `~/temp/agent/ssg-aquati-cat-site-update-design-cross-vendor-review-2026-12-02-scratch/`,
all expiring a day after their last change except what a reader needs:

- `keep/report.md`,
  this report;
- `keep/caddy-directive-order.txt`,
  `caddy adapt` on the repository Caddyfile [R];
- `keep/caddy-headers-and-404-probe.txt`,
  `keep/caddy-header-probe-clean-urls-second-pass.txt`,
  the two header and 404 probes [R];
- `keep/caddy-probe-Caddyfile-used.txt`,
  the exact config the probes ran [R];
- `meta.json` and `meta-keys-used.txt`,
  GitHub's published ranges fetched this run [R].
