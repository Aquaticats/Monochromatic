<!-- Kept in the repository on 2026-12-03T01:55:00-05:00 by the session grilling the owner on the site update, because its scratch copy expires a day after its last change; its probe files stay in ~/temp/agent/ssg-aquati-cat-site-update-consolidated-design-cross-vendor-review-2026-12-03-scratch/keep/ until they expire. Unapproved and non-final. -->

# Review: the consolidated design of the aquati.cat site update

**Unapproved and non-final.**
Nothing here is complete,
approved or final.
Reviewed:
`package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md`
(1374 lines,
at `37fd0404dc`,
commits `c170be9342` and `da778a9a10`).
Against:
`package/ssg/aquati.cat/TODO.site-update-decisions-and-open-questions.md`,
`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`,
the package's sources,
`package/config/tofu/hetzner.tf`,
both design reads,
`sysupdate.d(5)`,
`systemd-sysupdate(8)`,
`systemd`'s source,
and GitHub's and Fastly's public documentation.

Reviewed by one cross-vendor run:
Pi on a DeepSeek-family model,
in its own worktree.
It edited no tracked file and made no commit.
No live resource was touched and no credentialed call was made.
Caddy probes ran on loopback only,
under `timeout`.
Evidence is in this run's scratch `keep/` folder,
named where used.
Each finding's basis is marked **real invocation**,
**source**,
or **inference**.

## High

### H1. Nothing ever enables or starts the timer, so the first publish cannot reach the origin

Runbook step 5 (`DESIGN...:1041-1049`) installs the transfer file,
service and timer,
starts the service once by hand,
and ends "Do not enable the timer yet."
(`:1049`).
No later step enables it:
the whole design mentions the timer only at `:668`,
`:970`,
`:1145`.
Part 3 states the intent plainly:
"The server's timer may pick it up at any tick.
Nothing else starts the origin's update."
(`:846`).

Built as written,
the timer never fires,
`current` never moves,
and `wait-origin` (`:678`) polls a build id that never changes for its full 20 minutes and fails;
every later job needs it,
so the site stays seven months old.

Fix:
add `systemctl --no-ask-password enable --now aquati.cat-sysupdate.timer` with a `list-timers` check,
after the seed exists.
**Basis:**
source,
the design's own text plus systemd's timer semantics.

### H2. The build id in `site-build.json` and the release's `VERSION` are computed in different jobs and never reconciled

`dist/site-build.json` is written by `publish:manifest` inside `build` (`:430`,
example at `:398`),
so its `build` field is stamped at build time.
`VERSION` is stamped at release time by `VERSION="$(date --utc +%Y.%m.%d.%H%M%S)-${COMMIT:0:12}"` (`:643`).
Nothing says the two are the same string.

`wait-origin` "succeeds when `build` equals the version" (`:678`),
`aws` passes `--build "$VERSION"` (`:688`),
`verify` compares each base's `build` to `$VERSION` (`:701`).
Two same-shaped strings with different timestamps never compare equal,
so `wait-origin` fails and the mirrors are never written even with H1 fixed.

Fix:
compute the version once,
pass it as a job output,
and have `publish:manifest` take it as an argument.
**Basis:**
source,
`:398`,
`:420-425`,
`:430`,
`:643`,
`:678-701`,
plus two separate `date` calls in two jobs.

### H3. The builds repository is created empty, then the release targets a branch that does not exist

Runbook step 1 (`:998`):
"create `Aquaticats/aquati.cat-builds`,
public,
**no README**".
The release script then runs `--target main` (`:659`).
`gh release create --help` (2.106.0,
run here):
the tag "will automatically get created from the latest state of the default branch.
Use `--target` to point to a different branch or commit."

An empty repository has no commit and no default branch,
and a tag cannot name a commit that does not exist,
so the first release is refused and no build ever reaches the origin.

Fix:
create it with an initial commit,
or drop `--target main`;
and check `.default_branch` in step 1.
**Basis:**
source for `--target`;
the empty-repository consequence is inference,
not a run.

## Medium

### M1. `notes.md` is passed to `gh release create` and never written

`:658` uses `--notes-file notes.md`;
none of the four release steps writes it.
This repository's own precedent writes it first (`.github/workflows/ide-release.yml:666` before `:748`).
The command exits non-zero,
so no release,
no origin update,
no mirrors.
Fix:
add the notes step `:676` already promises.
**Basis:**
source,
plus `gh release create --help`.

### M2. `$BUCKET` has no source anywhere in the workflow

`:688`,
`:690`,
`:973` write `s3://$BUCKET/...`;
the only value defined is `vars.AWS_SITE_ROLE_ARN` (`:609`,
set at `:1070`),
and runbook step 7 creates a bucket without naming it.
`publish:aws` addresses `s3:///path` and fails on the first file.
Fix:
name the bucket and set `vars.AWS_SITE_BUCKET`.
Also `--metadata-directive REPLACE` (`:687`) is a copy-time option that is inert on a local upload.
**Basis:**
source.

### M3. The aws job's prune deletes the rollback archive the same bullet just wrote

`:689-690` prunes "keys under the bucket's root that the manifest does not name" and stores the rollback copy under `s3://$BUCKET/builds/<version>/`.
`builds/` is under the root and in no manifest,
so the prune erases it,
and the rollback at `:973` finds nothing.
This is the one destructive step in the publish,
destroying its own rollback material.
Fix:
exclude the `builds/` prefix by name,
and assert a `builds/<version>/` key still answers.
**Basis:**
source.

### M4. The stub `tls13.caddy` does not make `caddy adapt` resolve `import tls13`

`:441-442` says a stub `tls13.caddy` lets `caddy adapt` resolve `import tls13` (`:451`).
Measured on Caddy 2.11.9,
the version `toolchain.lock.json:347-371` pins:
`File to import not found: tls13, at Caddyfile:3` with `tls13.caddy` present (`keep/caddy-adapt-import-tls13-fails.txt`).
`tls13.caddyfile`,
`tls13.Caddyfile` and `import tls13.caddy` all fail;
only a file named exactly `tls13` is found,
and its content is parsed as a body fragment,
so a `(tls13) { }` declaration in it answers `unrecognized directive: (tls13)`.
`test:caddy-block`,
the design's only control for header order and the 404 page,
cannot start.

Fix:
a file named exactly `tls13` holding only `tls { protocols tls1.3 }`,
or keep the snippet in the test's own outer Caddyfile (adapts cleanly:
`keep/caddy-adapt-self-contained-snippet-Caddyfile.txt`).
**Basis:**
real invocation.

### M5. Triage, one of the two behind-the-scenes work items, is not carried at all

Round one puts "triage the open issues about the site" in scope;
round two bounds it:
"Triage covers only the issues whose effect a visitor can see:
those get fixed,
and every other issue stays open and untouched" (decisions file,
first and second rounds).
The word "triage" appears nowhere in the design,
and no step says the other issues stay open,
so a builder may close issues or write `Closes #N` for them.
Fix:
one paragraph stating the rule and that no other issue gets a `Closes` line.
**Basis:**
source (zero matches for "triage").

### M6. The 480-load sweep has no owning step, and the only copy of its driver expires

Part 2 step 12 (`:539-548`) and the `sweep` job (`:634-638`) require "the sweep driver",
but no step creates it and no task name is given.
The survey's driver exists only in `../ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/driver-scripts/{sweep2,page-metrics}.ts`,
which expires a day after its last change (still present 2026-12-03).
The publish-time control for D1 to D9 therefore has no artifact,
no task and no owner.
Fix:
add it to step 10's code list with its own `mise` task and a red-then-green control.
**Basis:**
source.

### M7. `test:caddy-block` is said to run in "the repository's build container", which this package has none of

`:437-438`.
`package/ssg/aquati.cat` has no `Containerfile`;
Caddy reaches it as a toolchain tool (`toolchain.lock.json:347`,
v2.11.9) and the build runs `node` under `mise`.
Fix:
say it runs `caddy` from the toolchain lock as `dev:serve` does (`mise.toml:57-60`).
**Basis:**
source.

### M8. "A person approves the publish once" is not how required reviewers behave

`:617-618` puts `environment: site-publish` on five jobs "so a person approves the publish once".
GitHub's "Reviewing deployments" has the reviewer select pending jobs and "Once a job is approved ... the job will proceed";
"Deployments and environments" says required reviewers approve "workflow jobs that reference the environment".
Approval is per job,
and only jobs already pending can be selected;
these five run sequentially,
so they are never pending together.
Expect up to five prompts,
and `wait-origin`'s 20 minutes start only after its own approval.
Fix:
gate on `release` alone or state the real cost and drop the environment from `verify`.
Part 5 item 8 is also answerable from the docs:
self-approval is allowed unless "Prevent self-review" is set.
**Basis:**
source,
both GitHub pages quoted;
the five-prompt count is inference from the `needs:` chain.

### M9. The updated-date skip list needs hashes, and the query the design keeps returns only dates

`:317-325` adds `src/lib/updated-date-skips.ts` "exporting full 40-hex hashes ... read by `getPostDates` beside the existing `--follow` query",
but that query is `git log --follow --format=%aI` (`src/lib/git-dates.ts:365-376`):
dates only.
A hash-keyed list applied to a date-only result set is inert,
and the design's control ("delete the skip list and see it fail") still passes.
Fix:
state the new format (`%H %aI`),
the parse,
the filter order,
and make the control's newest commit a listed one.
**Basis:**
source;
also measured that `--follow --diff-filter=AM` on `about.mdx` gives exactly the six commits the design claims at `:313-316`.

### M10. The public key is written to the keyring name systemd only falls back to

Runbook step 3 (`:1017-1019`) writes `/etc/systemd/import-pubring.gpg`.
`sysupdate.d(5)`,
`Verify=`:
"the local keyring in `/etc/systemd/import-pubring.pgp` (or,
if that does not exist,
`/etc/systemd/import-pubring.gpg`)".
A server that ships or later gains `.pgp` makes the `.gpg` file silently ignored,
and every download fails signature verification with no build installing.
Fix:
write `.pgp`,
and print both paths in the check.
**Basis:**
source.

### M11. The zstd assertion in `verify` names a content type Caddy does not send

`:707-709` asserts the origin "answers `application/zstd`".
Measured on the design's own block and Caddy version,
with a `.zst` companion present:
`Content-Encoding: zstd`,
`Content-Type: text/html; charset=utf-8` (`keep/caddy-response-probe-zstd-encoding-header.txt`).
The assertion fails on a correct build and reddens the publish.
Fix:
assert `Content-Encoding: zstd` and a smaller transferred length.
**Basis:**
real invocation.

## Low

- **L1.**
  `publish:verify --only-content` (`:509`) is used once and absent from the task's own option list (`:430-433`).
- **L2.**
  `publish:rollback` (`:434`) is defined and never used;
  Part 3 (`:965-990`) rolls back by hand,
  `publish:aws` and `publish:fastly`.
  The Fastly rollback also never says where the older files come from.
- **L3.**
  `:547`'s "the 42 external links of the changed pages" re-scopes the survey's site-wide 42 (`SURVEY...:249`) without recounting;
  a fresh count of distinct off-site `href`s in `dist/` is 40 (`keep/external-links-in-dist-2026-12-03.txt`).
- **L4.**
  `:846-849` calls `gh release create` "one operation",
  which the help text it quotes denies ("do not form a single atomic operation").
  The real safety is that a draft is not what `/releases/latest` names.
- **L5.**
  The CloudFront function hard-codes `DIRECTORY_INDEXES = ['/en','/ca','/zh','/']` (`:913`) where the build derives `validLangs` (`src/build.ts:333`);
  `AGENTS.md` rule `MGN`.
- **L6.**
  The `sweep` job serves "the release tar" (`:634-636`) that `release` creates later (`:642-645`);
  it serves the artifact's `dist/`.
- **L7.**
  Runbook step 14 says "Needs:
  nothing" (`:1140`) then asks for two commands on the server.
- **L8.**
  Step 16 is titled "retire the seed and the old list" (`:1170`) and removes only `/srv/ssg-test`;
  the seed keeps an `InstancesMax` slot.
- **L9.**
  The decisions file's three exclusions (translation repair,
  generalizing the generator,
  issue 675) appear nowhere in the design.
- **L10.**
  Part 5 item 8 (`:1052-1056`) is answered by the environment docs the design already cites.

## What I found sound

**The new Caddy block behaves as Part 1 promises,
so the design's own "not checked" item can be closed.**
Caddy 2.11.9 on loopback (`keep/loopback-caddyfile-the-new-block-as-tested.txt`,
results in `keep/caddy-response-probe-new-block.txt`):
`/`,
`/en`,
`/en/` and the clean URL `/en/about` answer `no-cache`;
`/en/about.html` answers `no-cache`;
`/styles.ff45fb5dc8.css` answers `public, max-age=31536000, immutable`;
`/en/no-such-page` answers 404 with `404.html`'s body and `no-store`;
`/missing.aaaaaaaaaa.css` answers 404 with `no-store`;
a zstd request carries `Content-Encoding: zstd`;
`precompressed` defaults to `br`,
`zstd`,
`gzip`.

**The `route` reasoning is right and load bearing.**
Without `route`,
`caddy adapt` prints the matcher-bearing `@hashed` header route first and a probe shows a fingerprinted asset demoted to `no-cache` (`keep/caddy-response-probe-without-route.txt`).
The claim at `:466-470` holds.

**The reading of today's `Caddyfile` reproduces exactly** (`keep/caddy-response-probe-todays-block.txt`):
clean URL,
no `Cache-Control`;
`.html`,
`no-cache`;
fingerprinted,
`immutable`;
a missing fingerprinted asset gets 404 **with** the immutable header;
a missing page answers an empty 404.

**The `.transfer` file is right on every key it uses**,
against `sysupdate.d(5)` read whole:
`Verify=` section and meaning,
`url-tar` to `directory` (Table 1),
`Path=` suffixing,
mandatory `@v` in both patterns,
`InstancesMax=` floor of 2,
`CurrentSymlink=` written last,
and `ReadOnly=` meaning the immutable attribute so leaving it out is correct.
The version charset is allowed (`version_is_valid` accepts `ALPHANUMERICAL ".-~^"`),
so `2026.12.03.041500-4f3a1b2c9d0e` and `0.0.0-seed` both pass.
`strverscmp_improved` in `src/sysupdate/sysupdate-resource.c:1067` is verified in systemd's source.

**GitHub's redirect is followed.**
systemd's pull code sets `CURLOPT_FOLLOWLOCATION, 0L` and follows redirects itself (`src/import/pull-job.c:1357-1361`),
so the origin's `/releases/latest/download/...` route is not a library-behaviour gamble.

**`systemd-sysupdate`'s verb and suffix are right**:
`update [--offline] [VERSION]` is documented,
and `sysupdate.c:530-541` reads `.transfer` first and only falls back to `.conf` with a warning.

**The workflow's permission shape matches this repository's precedent** (`ide-release.yml:50`,
`:62-63`,
`:614-616`,
`:618-621`),
including the release job's `contents: read` here for a release created elsewhere.

**The publish order is right and its reason is stated** (`:854-865`),
and it closes the cross-vendor finding it names.

**The self-audit is honest**:
eleven Part 5 items each with who answers,
a check and an exit,
and "What this design could not check" overclaims nothing.
Two items are answerable from sources at hand (M8,
L10);
the rest are real.

**Citations spot-check true.**
These sixteen `path:line` claims were opened and hold:
`postprocess-excludes.ts:15-25`,
`pages.ts:100-170`,
`name.ts:48-56` (the slug as `h1`),
`site-footer.ts:40-61` and `:66-68`,
`git-dates.ts:343-390`,
`README.md:81-83`,
`:297-302`,
`:305-314`,
`monochromatic-lint.config.jsonc:258-260`,
`markdown_break_points.rs:23-27` and `:75-77`,
`hetzner.tf:360-367` and `:588-590`,
`ide-release.yml:15`,
`:50`,
`:614-616`,
`:745-755`.
The held branch is ahead by exactly the four named commits,
`git show --stat 72c435aedf` prints one file (`package/ssg/aquati.cat/README.md`),
so disagreement item 1 is correct,
and `--follow --diff-filter=AM` really does drop `ece5b7553f`.

## What was not checked here

AWS,
Fastly,
the Hetzner server and DNS:
no call,
no credential.
The live site's headers and the survey's browser measurements:
read,
not re-run.
The Fastly static publisher's options.
The 480-load sweep:
no browser was driven,
both because this is a review and because a 480-load run is synthetic host load this run may not generate.

## Processes and units

Every command ran in the foreground under `timeout 60` or less.
Each Caddy probe started one `caddy run` on loopback and stopped it by the process number its own command got back,
before the probe's script ended.
`ps` shows no `caddy` process and `systemctl --user list-units` shows no unit this run started:
**no process and no unit I started is left.**
The worktree is clean and no commit was made.

## State of the work

Unapproved and non-final.
Nothing in the branch was edited and nothing committed.
Open:
the owner's confirmation of the design,
and Part 5's eleven items.
The three High findings each stop the publish on their own and are worth settling before this design goes to the owner.
