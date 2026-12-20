# Site update: decisions and open questions

Unapproved and non-final.
Started 2026-12-02T20:22:00-05:00 by a Claude Code session grilling the owner on the request
"Update my site /grill-me".
The owner has not declared any of it complete.
This file holds the decisions taken so far,
the facts they rest on,
and the questions still open.
The owner confirmed a shared understanding at 2026-12-03T04:27:27-05:00 (section "Decisions of the final round");
building follows the design.

## Decisions

Each was answered by the owner through the question tool at 2026-12-02T20:36:55-05:00.

- "My site" is aquati.cat,
  built from `package/ssg/aquati.cat`.
  The only other site on this machine,
  `~/xinyanchen-portfolio`,
  is client work.
- Visitor-facing work in scope:
  publish current main,
  refresh content (about,
  resume and contact,
  portfolio pages),
  and fix defects a visitor can see.
  New posts or pages are not in scope.
- Behind-the-scenes work in scope:
  triage the open issues about the site,
  and deploy and infrastructure work.
  Generalizing the generator into a publishable package
  (`TODO.generalize-ssg.draft.md`) is not in scope.
- Deploy route today,
  in the owner's words:
  "Right now I'm doing github releases then running some commands on my Hetzner server."

## Decisions of the second round

Each was answered by the owner through the question tool at 2026-12-02T20:46:51-05:00.

- Today's deploy steps:
  "I don't remember,
  you come up with your own ideas."
  So the deploy route is designed afresh,
  and the design is put to the owner.
- Publish once at the end,
  after the content refresh and the defect fixes,
  not now and again later.
  The session had recommended publishing main first,
  because the live site is about seven months behind and a first publish would test the route early;
  the owner's choice saves one round of server steps,
  and the route is first exercised at the end.
- The owner has graduated and is looking for work.
  The about page,
  the resume and contact page and the portfolio intro are rewritten from that.
- The public todo page is removed (English and Catalan,
  and its tag page).
- Every English page this update changes gets its Catalan copy translated in the same change.
- Triage covers only the issues whose effect a visitor can see:
  those get fixed,
  and every other issue stays open and untouched.
- Infrastructure in scope:
  a repeatable deploy,
  a check after each publish that the mirrors serve the same build as the origin,
  and,
  in the owner's words,
  "And make CloudFront and Fastly serve their own static copies."
  The certificate watch of issue 675 is not in scope.

## Decisions of the third round

Answered by the owner through the question tool at 2026-12-02T20:54:53-05:00,
with the graduation answer corrected in plain text right after
("Sorry,
I meant 2026Apr.
And I have no other Dean's Honor").

- The mirrors' own copies are for staying up at their own names:
  `amazon.aquati.cat`,
  `mirror.amazon.aquati.cat` and `fastly.aquati.cat` keep serving the last published build while the Hetzner server is down.
  `aquati.cat` itself still points only at the server;
  no DNS failover.
- The owner supplies a new resume PDF,
  which replaces `public/resume-no-pii.pdf`.
- Work since April is mentioned inside the existing about,
  resume and contact and portfolio pages;
  no new pages.
  The session proposes a list from the repository for the owner to pick from.
- The owner graduated in April 2026.
  The Dean's Honours List of 2024 Fall stays the only honour shown.

## Decisions of the fourth round

Answered by the owner through the question tool at 2026-12-02T20:59:35-05:00.

- Design work the pages mention:
  the music player (`package/music-player`),
  the typeface (`package/typeface/aquaticat`)
  and the Figma to Penpot converter (`package/figma/to-penpot` with `package/figma/kiwi`).
  The client website work is not mentioned
  (superseded by the seventh round:
  it is listed everywhere the site lists work).
- Engineering work the pages mention:
  the self-hosting and CDN setup (the Hetzner server with Coolify and Caddy,
  the npm registry at `pnpr.c.aquati.cat`,
  the CloudFront and Fastly mirrors),
  the agent tooling (the Claude Code,
  Pi and Codex plugins and the subagent driver),
  and the Git policy wrapper (`package/git-policy/cli`).
  Translation repair is not mentioned.
  The wrapper's README calls it unfinished,
  so the pages describe it as work in progress.
- The pages keep presenting the owner as a UI/UX designer and developer
  (superseded by the seventh round:
  the headline and facts follow the resume).
- The resume PDF:
  "I'm working on it and I'll give you as soon as I have it."
  The publish at the end waits for it.

## Decisions of the fifth round

Answered by the owner through the question tool at 2026-12-02T22:29:51-05:00,
on the research proposal `package/ssg/aquati.cat/PROPOSAL.deploy-to-the-origin-and-both-mirrors.md`
(commit `e7ba82900d` on branch `docs/ssg-aquati.cat-deploy-and-mirror-own-copies-research-2026-12-02`,
unapproved).

- The origin gets each build as a GitHub release asset that a timer on the Hetzner server pulls
  (the tag-prefix mechanism below is superseded by the eighth and ninth rounds:
  `systemd-sysupdate` reads the separate builds repository's `/releases/latest/download`).
  The session had recommended pulling from the mirror bucket,
  because this repository already publishes crate and npm releases
  and nobody has measured whether the server's outbound firewall reaches the host that serves release assets.
  So the site's releases carry a tag prefix of their own that the timer selects,
  never "the latest release",
  and the firewall reach is measured before the timer is relied on.
- `fastly.aquati.cat` moves to a Fastly Compute service running Fastly's static publisher over a KV Store.
  Whether the existing certificate carries over is to be checked during the move.
- The publish runs as a GitHub Actions workflow started by hand,
  with AWS access through GitHub OIDC and a Fastly token in the repository's secrets.
- On the server's Caddy configuration,
  the owner answered:
  "Some parts of the caddyfile should not be exposed.
  I don't see a good way to do this."
  The server's Caddyfile holds private global options and other hosts' blocks,
  so the repository must not hold the whole file.
  The site block the server runs today is `root * /srv/ssg-test`,
  `try_files {path} {path}.html {path}/index.html` and `file_server` with `precompressed`,
  inside `aquati.cat { log; import tls13; ... }`;
  it sets no cache headers and no not-found page.
  How the site's own part reaches the server is asked in the sixth round.

## Adopted without a question

The owner chose in the second round that every issue whose effect a visitor can see gets fixed,
and in the first round that visible defects get fixed.
The survey of a build of main (2026-12-02,
report kept at
`~/temp/agent/ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/report.md` until it expires)
found these,
so they are fixed unless the owner says otherwise:

- The search box at 320px wide covers the header and runs 84px off the right edge.
- Pages for a post with no translation (17 Chinese,
  one Catalan) read "的语言选择 about":
  a sentence with no subject ending in the raw file name,
  linking to a root page whose heading is the file name.
  They get a whole sentence in their language and links,
  by title,
  to the languages the post exists in.
- Quiz answers show right and wrong by red or green label colour alone,
  red failing contrast in the light scheme (3.76:1) and green in the dark (4.02:1) (issues 1540,
  2586 and 2588).
- Stray spaces after a full stop from line breaks inside source sentences,
  new on main:
  "MagicBread.
  ca",
  "aquati.
  cat",
  `share. "`;
  and 17 words broken as "in- dependent" on the MagicBread page,
  also live.
  The tool that wrapped the source lines is fixed too,
  so it cannot happen again.
- Sideways overflow at 320px on the MagicBread pages (a long Figma link) and on `/ca/web-resources`.
- Post card dates at 3.34:1 contrast in the light scheme.
- Search:
  the input uses Arial instead of Inter,
  a query with no match shows nothing,
  result links end in `.html`,
  and a failed index load gives no feedback (issue 3483).
- The web manifest holds only icons (issue 3494),
  and post cards read their title twice to screen readers (issue 2592).
- Removed and missing pages answer the site's own not-found page,
  which the build gains,
  on the origin and both mirrors.
- The origin sends the cache headers `package/ssg/aquati.cat/README.md` promises
  (immutable for fingerprinted files,
  `no-cache` for HTML).

Issue 2582 (Firefox console errors from the subset fonts) shows only in a browser's developer console,
so it is not counted as visible to a visitor.

## Decisions of the sixth round

Answered by the owner through the question tool at 2026-12-02T22:33:01-05:00.

- The server's Caddy site block stays hand-kept:
  the repository documents the exact block the server must hold,
  and the owner pastes it when it changes.
  The session had recommended importing a public snippet shipped with each build,
  so the block cannot drift from the repository as it has now;
  the owner's choice keeps every byte of the private file off the build.
- The theme toggle remembers its setting in the browser's `localStorage`,
  applied before the page paints.
- The footer ticker's lines get Catalan and Chinese versions,
  adapted where wordplay does not translate.
- Tags get Catalan and Chinese display names;
  their URLs stay as they are.

## Adopted without a question, sixth round

Each follows from an earlier answer or from the research proposal's measured constraints;
the owner may veto any.

- CloudFront serves its own copy from a private S3 bucket behind origin access control,
  with one viewer-request function for clean URLs and the cache headers in object metadata,
  staying on the Free flat-rate plan (proposal,
  question 2,
  option 1).
- The server's timer checks for a new site release every five minutes,
  (corrected 2026-12-03T01:27-05:00:
  the reason first given,
  GitHub's hourly limit for unauthenticated API reads,
  does not apply,
  since the timer fetches `github.com` download paths and not `api.github.com`;
  the interval stays as adopted,
  and whether GitHub throttles repeated downloads is measured).
- The build keeps writing `.zst` companions,
  since the origin serves them with `precompressed`;
  the mirrors compress on their own.
- The one-time setup steps (the AWS role and bucket,
  the Fastly Compute service and token,
  the server's timer and Caddy block) are the owner's to run from a runbook,
  since no host,
  AWS,
  Fastly or DNS credential is shared with agents
  (amended by the seventh round:
  the owner gives agents short-lived access limited to throwaway AWS and Fastly resources;
  every live step stays the owner's).
- Fastly's static publisher is a new dependency and goes through the repository's technology vetting before it is built on.

## Where the build stands, 2026-12-03T07:35:00-05:00

Every code and content step of the design's Part 2 is on main,
each built by a Pi run on DeepSeek in its own worktree
and merged by the session (unapproved and non-final):
the held quiz-colour branch,
the line-wrapping rule and the lines it broke,
the updated-date rule,
the not-found page and the tested Caddy block,
search,
the quiz's second channel and callout accents,
the smaller visible fixes,
the type-check fix,
the content pass,
the build manifest and publish tasks,
the publish workflow and the Fastly app,
the sweep,
and the design's two correction passes.
Checked on main at 2026-12-03T07:35-05:00:
`build:js:node`,
`lint:types`,
`test:unit` (no failure),
`test:caddy-block`,
`test:cloudfront-function`,
`test:sweep:control` and `publish:verify -- --only-content` all exit 0;
`test:sweep` over a fresh build of main measured 114 pages at 320 and 1280 in both schemes (456 loads)
and found nothing fatal,
only 540 duplicate accessible names it reports without failing.
Nothing live has changed.

Open,
in order:

- The owner's one-time setup (design Part 4,
  "Once"),
  which the owner chose to start once the tooling was merged.
- The agents' throwaway publishes on the short-lived AWS and Fastly access the owner issues (design Part 4,
  step 8 onward).
- The publish itself,
  started by the owner,
  then the live switches of the two mirrors.

Choices the tooling rounds made that no decision records,
open to the owner's veto:
the Fastly app is a pnpm workspace member,
which adds a 256-entry tree to the lock;
a Fastly collection other than `live` expires after 30 days;
the Fastly mirror serves the `.mdx` sources as `text/markdown`;
`@fastly/js-compute` 4.4.2 is in `minimumReleaseAgeExclude` because it was published less than a day before the vetting approved it;
the workflow's `sweep` job runs on `ubuntu-latest`,
because the repository's Playwright image has no Caddy or agent-browser;
`@bytecodealliance/weval`'s `tar` was overridden to `8.0.5`
and that one weval call patched to clear the 19 node-tar advisories on the Fastly app's build;
both entries and the patch were removed on 2026-12-20 when weval 0.5.2 resolved
and read archives through `@napi-rs/tar`
(`doc/troubleshooting/node-tar-8-extract-is-async-and-weval-calls-it-as-a-stream.md`).
Not checked:
the workflow on a runner,
the release step's real `gpg` (an AppArmor denial,
since widened,
stopped the run that wrote it),
and anything on AWS,
Fastly or the server.

- 2026-12-03T09:40-05:00,
  choices the round that made the workflow agree with its tasks made,
  none of them recorded by a decision and each open to the owner's veto:
  the release's three assets reach the `aws` job as the `site-release-assets` workflow artifact
  rather than a download of the builds repository's release,
  so the mirror job needs no token beyond its AWS role;
  `package/ssg/aquati.cat/task.ts` is added,
  because `task-run` loads a package's tasks from it and from no `mise.toml`
  (`doc/decision/mise-free-ci.md`),
  which is what makes every task the workflow calls startable;
  `publish:fastly` becomes `publish/fastly-task.ts`,
  one program running its three steps,
  because `task.ts` cannot hold a mise `usage` body and the publisher's help forbids a cleanup beside a publish;
  and the workflow's artifact paths are `package/ssg/aquati.cat/dist` and `package/ssg/aquati.cat/sweep-report`,
  which are the folders the tasks themselves read and write.
  The control is `package/ssg/aquati.cat/publish/site-publish-workflow-task-invocations.unit.test.ts`.
  No workflow was dispatched and no live call was made.

- 2026-12-03T13:45-05:00,
  choices the round that gave the workflow its tools made,
  none of them recorded by a decision and each open to the owner's veto:
  the `build` job installs `pagefind` and the `sweep` job installs `caddy` and `agent-browser`,
  each from `chromapm.lock.json` through `./.github/actions/repo-tools-setup`,
  because the first dry run of the workflow answered `spawn pagefind ENOENT` (run 47149361226);
  that action gains a route for an archive row whose program sits at the archive root,
  which is how `caddy` is published,
  and a route that installs an npm package at the lock's version with `npm install --global --prefix`,
  which is how `pagefind` and `agent-browser` are published;
  the `agent-browser` route also runs `agent-browser install --with-deps`,
  because the browser that tool drives is not in its package;
  `npm:agent-browser` joins `chromapm.plan.jsonc` at `@latest`,
  so the daily update moves it and the lock records what CI installs;
  and the `sweep` job keeps `ubuntu-latest`,
  now that its own step installs Caddy and agent-browser rather than the Playwright image carrying them.
  Two controls carry it:
  the new cases in `package/monorepo-task/core-exec/src/repo-tools-setup.unit.test.ts`,
  and the programs suite in `site-publish-workflow-task-invocations.unit.test.ts`.
  No workflow was dispatched and no live call was made.

- 2026-12-03T07:38:12-05:00,
  answered by the owner through the question tool:
  the five tooling choices stand ("Accept,
  drop exemption later (Recommended)"),
  and the `minimumReleaseAgeExclude` entry for `@fastly/js-compute` 4.4.2 is removed once that release is more than a day old
  (published 2026-12-02T20:06Z,
  so after 2026-12-03T20:06Z).
  Asked to start the one-time setup from the design's Part 4,
  the owner answered:
  "You're supposed to givbe me a dedicated runbook."
  A runbook is being written as `package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md`.

- 2026-12-03T07:40:08-05:00,
  the owner answered the proposed rule for owed runbooks:
  "Improve the description of the runbook skill instead."
  The skill's description now says it fires whenever the owner must act by hand and that the steps go over as a dedicated runbook
  (`.agents/skills/runbook/SKILL.md`,
  mirrored by `file-enforcer`).
- 2026-12-03T07:41-05:00:
  merging the Fastly app added `tar@7.5.24` to the lock through `@bytecodealliance/weval@0.5.1`
  (from `@fastly/js-compute` 4.4.2),
  and Dependabot opened alerts 87 to 105 on it at 12:26Z (18 high,
  1 medium;
  patched in 8.0.0 and 8.0.2).
  A fix round is clearing them;
  no alert is dismissed.

- 2026-12-03T08:18:47-05:00,
  the owner,
  on the runbook handed over through the question tool:
  "I just looked through it,
  and I believe you can do a lot of it yourself."
  Then,
  in plain text at 2026-12-03T08:19-05:00:
  "I'm granting you permission to do everything you wrote."
  This reverses two earlier decisions of this file:
  that agents hold no AWS,
  Fastly or server access,
  and that the owner makes every live switch from a runbook.
  The session now runs the runbook's steps,
  keeping the design's order (throwaway publishes before anything live),
  and leaves each publish's one approval in GitHub to the owner,
  because approving with the owner's own account would empty that check.
- 2026-12-03T08:21-05:00,
  the owner,
  in plain text:
  "Not agent confinement.
  Widen apparmor instead for gpg."
  The earlier reading that "this machine's confinement refused `gpg-agent`" was wrong.
  Measured:
  the AppArmor `gpg` profile denied `mknod` of gpg's dotlock in a throwaway `GNUPGHOME` under `~/temp/agent`,
  then reading files there;
  the `gpg-agent` profile denied `mkdir` of `private-keys-v1.d/` in such a home.
  Both profiles' `local/` files now allow the scratch tree,
  recorded in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`;
  key generation,
  export,
  signing and verification then ran with no denial.
- 2026-12-03T08:36:22-05:00,
  the owner's answers on access:
  AWS "I just signed in to AWS."
  (an `aws login` console session);
  Fastly "I just logged in to fastly."
  (a stored CLI token);
  the server:
  "I keep the server steps" (steps 4 to 6,
  15,
  16 and 20 stay the owner's);
  the publishing token of step 2:
  "Done."
  (`SITE_BUILDS_TOKEN` set at 2026-12-03T13:36:12Z).
- 2026-12-03T08:20-05:00,
  done by the session before the grant arrived,
  on "you can do a lot of it yourself":
  step 1 (`Aquaticats/aquati.cat-builds` created public with a README,
  release immutability on,
  `{"enabled":true}`) and step 8's environment (`site-publish`,
  one required reviewer,
  the owner).
- Found while checking step 3:
  the runbook installed the armored public key as `/etc/systemd/import-pubring.{pgp,gpg}`,
  and `systemd-pull` copies that file and passes it to `gpg --keyring=` (systemd `src/import/pull-common.c`,
  `verify_gpg`),
  which reads no armored file:
  measured,
  `--keyring <armored>` answers `Can't check signature: No public key`
  and `--keyring <binary export>` answers `Good signature`.
  The server's keyring is the binary export (`gpg --export`,
  no `--armor`).

- 2026-12-03T08:37 to 08:55-05:00,
  the session ran runbook steps 3,
  7,
  8,
  9 and 10 on the owner's sessions:
  the signing key (fingerprint `890E1591DEC6CCAE41F1C301D636EEEFA98CEAD6`,
  expiring 2028-12-02,
  two secrets set);
  the live bucket `aquaticats-aquati-cat-site` in `us-east-1` with public access blocked and a policy for distribution `EYK5GXXEGWEYZ`,
  the OAC `aquaticats-aquati-cat-site-oac`,
  the GitHub OIDC provider,
  the role `aquaticats-aquati-cat-site-publisher`
  and the variables `AWS_SITE_BUCKET`,
  `AWS_SITE_REGION`,
  `AWS_SITE_ROLE_ARN`;
  the CloudFront function `aquaticats-aquati-cat-site-clean-url` (LIVE);
  the Fastly Compute service "aquati.cat static mirror" (`FASTLY_SERVICE`) and the KV Store `site-content`.
  Step 8's throwaway role and throwaway Fastly token were not made:
  they gave an agent narrow access,
  and the session held the owner's sessions instead.
  The throwaway bucket,
  distribution and Compute service were made for steps 9 and 10,
  then deleted.
- Found in step 9,
  the open risk the design named:
  with the live distribution's policies
  (`UseOriginCacheControlHeaders-QueryStrings` and `Managed-AllViewer`),
  the private S3 origin answered every path `<Code>NotFound</Code>` from `server: AmazonS3`.
  Both "UseOriginCacheControlHeaders" cache policies put `host` in the cache key,
  which CloudFront also forwards to the origin whatever the origin request policy says (`aws cloudfront get-cache-policy`,
  read 2026-12-03),
  so switching only the origin request policy could not help.
  With the managed `Managed-CachingOptimized` (no header in the key;
  TTL 1 s minimum,
  1 day default,
  1 year maximum,
  honouring the origin's `Cache-Control`) and the managed `Managed-AllViewerExceptHostHeader`,
  every mirror assertion of `publish:verify` passed:
  the build id,
  every digest,
  the routes,
  `immutable` on the fingerprinted asset,
  `no-cache` on HTML and the not-found body with 404.
  Step 17 sets those two managed policies on the live distribution.
- Found in step 10:
  the Fastly account had neither Compute nor KV Store;
  the owner added both ("Done.",
  08:44 and 08:50).
  `fastly.toml`'s `[setup]` runs only when `fastly compute publish` creates the service,
  so a service made first gets no store:
  the store was created with `fastly kv-store create --name site-content` and linked with `fastly service resource-link create --name site-content`.
  For about a minute after the first content publish the service answered 500 with an empty body,
  then 200;
  the cause is unmeasured (the log tail caught no line),
  and the vetting records KV Store as eventually consistent.
  The throwaway publish then passed every mirror assertion,
  the not-found page with `no-store` included.
- Found in steps 9 and 10,
  a defect of `publish:verify`:
  `--origin` must be one of the `--base` values,
  so a run against one mirror asserts the origin-only classes on it (`no-store` on the not-found page,
  and the zstd control),
  which a mirror does not serve.
  The runbook's steps 9 and 10 expected every line `ok` from such a run.
- Found while installing the app:
  `pnpm install` reports `ERR_PNPM_IGNORED_BUILDS` for `@fastly/js-compute@4.4.2`,
  which `allowBuilds` in `pnpm-workspace.yaml` does not name.
- The Fastly automation token for `FASTLY_API_TOKEN` is the owner's to create:
  Fastly's API reference says only a superuser in sudo mode creates one,
  and an account with MFA cannot create one through the API.

- 2026-12-03T08:58:49-05:00,
  the owner's answers on the server handover:
  on the runbook,
  "You're supposed to trim the runbook to only what I need to read.";
  on keeping a copy of the signing key,
  "How about regnerating it in two years?".
  So `HANDOVER.first-publish-setup-and-publish.md` now holds only the owner's steps (the server steps of 3 to 6,
  15,
  20 and 21,
  and the one approval of 14),
  and the whole runbook as written moved to `HANDOVER.first-publish-session-steps.md` for the session.
  No copy of the secret key is kept:
  the session deleted the keyring,
  the exported secret key and the passphrase at 08:59,
  and the renewal makes a new key.
  That works because the server only ever verifies the newest release,
  and a rollback republishes as a new release signed by the key of its day;
  until the first release signed by a new key exists,
  each timer tick fails to verify the old release and installs nothing,
  so the session publishes once right after a renewal.

- 2026-12-03T09:12:32-05:00,
  the owner on the trimmed runbook:
  "Assume I only have access to a virtual terminal."
  and on the proposed skill sentence:
  "Canonical runbooks are fine to be infinitely long.
  It's only that when you present things to me that you gotta give me something reasonable for a human to read."
  So `HANDOVER.first-publish-setup-and-publish.md` is again the one canonical runbook with every step,
  opening with "Your steps,
  in short":
  the owner's commands only,
  typed in a virtual terminal,
  with every long file fetched by `curl` from `server-files-for-sysupdate/` (new:
  the transfer file,
  the service,
  the timer,
  the binary public key and a signed check set) and `caddy-site-block/`.
  The server's Caddyfile now imports the block from `/etc/caddy/aquati.cat.caddy` instead of holding a pasted copy.
  The runbook skill gained "Presenting a runbook to its reader".

- 2026-12-03T11:19-05:00:
  `allowBuilds` in `pnpm-workspace.yaml` now names `@fastly/js-compute` as `false` (`962855b06c`).
  Measured before:
  `pnpm install --frozen-lockfile` exited 1 with `ERR_PNPM_IGNORED_BUILDS`;
  after:
  exit 0,
  with no lock change.
- 2026-12-03T11:20-05:00:
  the first dry run of the publish workflow (run 47149361226,
  `dry-run=true`,
  commit `962855b06c`) passed `version`
  and failed `build` at "Build the site":
  `build:postprocess` runs `pagefind --site dist` and the runner answered `spawn pagefind ENOENT`,
  because the job installs Node,
  pnpm and the workspace and no toolchain program.
  The `sweep` job needs `caddy` and `agent-browser` the same way.
  A round is giving every job the programs its tasks run,
  at the lock's versions;
  another adds a mirrors-only mode to `publish:verify`.
- The two questions handing the owner the server commands (11:17 and 11:20) each reached the question tool's two-hour limit unanswered.

- 2026-12-03T13:58-05:00:
  dry runs 2 and 3 of the publish workflow failed in `build:compress` with `ERR_MODULE_NOT_FOUND`:
  `src/build/compress.ts` imported `@monochromatic-dev/or-throw-core` and `@monochromatic-dev/logger-core` by their root exports,
  which point at built output a fresh checkout does not hold (rule `ST3` asks for the `/ts` subpath).
  Both now import `/ts` (`68f3570b29`,
  `fbbbcb53ec`);
  a walk of every import reachable from the scripts CI runs found no other.
  Dry run 4 (run 47179933682,
  commit `fbbbcb53ec`) passed `version`,
  `build` and `sweep` on a GitHub runner.
- Runbook step 17 now names the two managed policies and the clean-URL function the throwaway distribution passed with.

- 2026-12-04T07:18:55-05:00,
  the owner's server is Ubuntu 24.04,
  and `command -v systemd-sysupdate` printed nothing there.
  Measured in `ubuntu:24.04` containers (systemd 255.4-1ubuntu8.19):
  the binary is `/usr/lib/systemd/systemd-sysupdate`,
  off `PATH`;
  `systemd-pull` comes in `systemd-container`;
  systemd 255 reads only `.conf` files from `sysupdate.d` and has no `--offline`.
  So the transfer file is now `70-aquati.cat.conf`,
  the runbook installs `systemd-container`,
  the parse check is `list` (expecting the 404 for `SHA256SUMS` before any release),
  and the first publish starts the service once by hand.
  On systemd 255 the real file read and reached GitHub,
  the real key verified the `signature-check/` files,
  and a full update of a throwaway-signed tar installed and moved `current`,
  each with a failing control.
  Design section "Corrections from the owner's Ubuntu 24.04 server";
  record `doc/troubleshooting/systemd-sysupdate-255-on-ubuntu-24-04-reads-only-conf-files.md`.

- 2026-12-04T07:46:08-05:00,
  answered by the owner through the question tool:
  "Everything matched.
  I'm just before "At the first publish"."
  So the key check printed `Good signature`,
  and the corrected updater,
  transfer,
  seed and Caddy blocks all matched their Expect lines on the server.
  The session dispatched the first publish at that commit:
  run 47337251580,
  commit `e3b3f06f85750093fdb2b9d63f7d6489252dc118`,
  `dry-run=false`.

- 2026-12-04T07:59:37-05:00,
  the first publish's `aws` job failed to assume the site role:
  `Could not assume role with OIDC: Not authorized to perform sts:AssumeRoleWithWebIdentity`.
  The repository has GitHub's immutable subject on,
  so the token's subject is `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main`,
  and the trust named the name-only form.
  The trust now names the minted subject (the old document is kept outside the repository),
  and the failed jobs were re-run on run 47337251580.
  Design section "Corrections from the first publish's `aws` job".
  The origin already served build `2026.12.04.124636-e3b3f06f8575` before the failure,
  and to "What did readlink print?"
  the owner answered "empty."
  (verbatim);
  the origin serving the new build shows `current` named it then.

- 2026-12-04T08:15:11-05:00,
  steps 17 to 19 done by the session,
  on build `2026.12.04.124636-e3b3f06f8575`:
  - Step 17:
    the live CloudFront distribution now has the bucket origin through the OAC,
    `Managed-CachingOptimized`,
    `Managed-AllViewerExceptHostHeader`,
    the function `aquaticats-aquati-cat-site-clean-url`,
    one 404 entry mapped to `/404.html`,
    and compression;
    status `Deployed`.
    What it replaced,
    for a rebuild if the saved copy is gone:
    one custom origin `aquati.cat` (id `caddy-aquati-cat`),
    cache policy `4cc15a8a-d715-48a4-82b8-cc0b614638fe`,
    origin request policy `216adef6-5c7f-47e4-b989-5492eafa07d3`,
    viewer-request function `AquatiCat-OriginHost`,
    no error responses,
    compression on.
    The saved configuration and its ETag sit outside the repository,
    because they name the account.
  - The check task's first run on the AWS names read `site-build.json` as 403:
    the distribution's web ACL (`AWSManagedRulesCommonRuleSet`,
    rule `NoUserAgent_HEADER`) blocks requests with no `User-Agent`,
    and the task sent none;
    commit `46fc3002f5` makes it send one.
  - Step 18:
    `fastly.aquati.cat` is an account-level Fastly domain;
    one `fastly domain update` moved it to the Compute service.
    `mirror.fastly.aquati.cat` stays on the VCL service,
    which answers from the origin.
  - Step 19:
    `publish:verify` on all four names exited 0,
    with 46 `ok` lines and no `FAILED` line.
  - The run's own `verify` job failed,
    as the runbook expects for a first publish,
    on the two AWS names only.

- 2026-12-04T08:22:22-05:00,
  the owner's server answers,
  pasted through the question tool:
  `systemctl is-enabled aquati.cat-sysupdate.timer` printed `enabled`;
  `list-timers` showed the last run at 13:15:15 UTC and the next five minutes later;
  `ls -l /srv/aquati.cat/releases` showed the seed,
  `aquati.cat_2026.12.04.124636-e3b3f06f8575`,
  and `current -> aquati.cat_2026.12.04.124636-e3b3f06f8575`.
  The owner chose "Move it to Compute (Recommended)" for `mirror.fastly.aquati.cat`;
  one `fastly domain update` moved it,
  it now answers with the Compute hostname's `etag` and `last-modified`,
  and `publish:verify --mirrors-only` on it exited 0 with 11 `ok` lines.

- 2026-12-04T08:50:00-05:00,
  found by the session while answering the owner's "What do you think of this site?
  I think it's still not good enough."
  (verbatim):
  every raster image of the first publish is its Git LFS pointer,
  on all four names.
  `https://aquati.cat/portfolio-website-homepage.2ea16bb0a7.avif` answers 200,
  `image/avif`,
  131 bytes beginning `version https://git-lfs.github.com/spec/v1`,
  and every photo page shows alternative text.
  The build job checked out without LFS (`actions/checkout`'s `lfs` defaults to false),
  and no check read an image's bytes:
  `publish:verify` compares served files with the build's manifest,
  and the sweep reads requests and console messages,
  where a pointer answers 200 and logs nothing.
  Record:
  `doc/troubleshooting/actions-checkout-leaves-git-lfs-pointers-and-a-site-build-ships-them.md`.
  - Commit `515f014eed`:
    the build job runs `git lfs pull --include="package/ssg/aquati.cat/**"`
    (the site needs 20 of the repository's 1689 LFS-pattern files;
    the LFS server answers anonymous downloads),
    and the build refuses any static file that is a pointer,
    naming it and that command.
    Its suite failed when the check was forced off,
    and passes with it.
  - Commit `eb0dbe5522`:
    the sweep fails a page whose image does not decode,
    and its control plants this pointer as an `image/avif` data URL;
    `test:sweep:control` holds all 10 checks.
  - Run 47346111961 publishes commit `515f014eed` (dispatched 2026-12-04T13:40:42Z,
    `dry-run=false`);
    its release waits for the owner's approval.

- 2026-12-04T08:52:00-05:00,
  answered by the owner through the question tool:
  run 47346111961 approved,
  with "Can you make everything like this auto approve?
  I just approved."
  (verbatim);
  audience "Employers (Recommended)";
  what is not good enough:
  "First screen (Recommended),
  Case studies,
  Visual design" (the tone of the footer ticker was not chosen,
  so it stays).
  The `site-publish` environment was the only one in the repository with a required reviewer
  (`copilot` has no rule,
  `github-pages` a branch rule only),
  so the session removed that reviewer and added a deployment branch rule for `main`,
  which keeps a workflow edited on another branch away from `SITE_BUILDS_TOKEN` now that no person looks at each run;
  read back:
  one `branch_policy` rule,
  no reviewer.
  The owner then said "Fix even if pre-existing."
  (verbatim) of the lint findings,
  which covers the oxlint errors and warnings and the Markdown findings of this package's files.

- 2026-12-04T09:14:00-05:00,
  answered by the owner through the question tool,
  after the session built three first-screen directions
  (`design/first-screen-directions-2026-12-04/`,
  commit `95c48b8c79`):
  - "On the home page:
    None of these are satisfactory.
    AI is still unable to make good designs.
    Keep the general design unchanged for now."
    (verbatim),
    so the first-screen layout and the visual design stay as they are,
    and the directions stay on record as rejected;
  - "Strip their metadata" for the four photo originals,
    whose EXIF and XMP held the camera body serial number and Lightroom data
    (no GPS,
    no name):
    commit `5f4f402c65` rewrote them with `jpegtran -copy icc`,
    same decoded pixels;
  - "Delete old release archives" for the copies of `src/content/monochromatic-homepage.avif`,
    a screenshot that names the college,
    which commit `76b73849ba` removed from the content (and whose message quotes the image's text,
    the session's mistake);
  - "It's a public site and we don't need any permission."
    (verbatim) for a screenshot of Xinyan Chen's site.
  Found while answering:
    every build's archive is also served from the bucket's rollback prefix through CloudFront
  (`https://amazon.aquati.cat/builds/<build>/aquati.cat_<build>.tar` answered 200 on 2026-12-04),
  so deleting a GitHub release leaves its archive public until the bucket's `builds/<build>/` copy goes too.

- 2026-12-04T09:25:00-05:00,
  the session acted on the owner's "Delete old release archives":
  run 47350855296 published `76b73849ba` (build `2026.12.04.140949-76b73849ba12`,
  all eight jobs green);
  then the releases `2026.12.04.134136-515f014eed11` and `2026.12.04.124636-e3b3f06f8575` of `Aquaticats/aquati.cat-builds` were deleted with their tags
  (GitHub allows deleting an immutable release,
  and its tag name cannot be reused),
  their `builds/<build>/` copies in the bucket were deleted,
  and CloudFront `/builds/*` was invalidated.
  Checked after:
  `/monochromatic-homepage.5884e1ecca.avif` answers 404 on all five names,
  and the old archive answers 404 on both AWS names and as a GitHub release download.
  A rollback to those two builds is no longer possible,
  which the owner accepted with that option.
  The owner answered "Draft them;
  I correct (Recommended)" for the case studies;
  a Pi writer drafts them on the branch `feat/ssg-aquati-cat-case-study-drafts`,
  and nothing is published until the owner corrects them.

- 2026-12-04T09:58:00-05:00:
  run 47352311833 published the stripped photos (the live `slinky.a70444ae86.jpg` reads no metadata with `exiv2 -pa`),
  and run 47354208183 published commit `ed76c9991c`,
  where the Using MDX page stops calling the site "this Astro theme"
  (a leftover from the template it was copied from) in English,
  Catalan and Chinese;
  the live `/en/mdx` reads "on this site".

- 2026-12-04T12:15:18-05:00:
  the lint run's branch is merged as `2d938a4a94`,
  after the session's commit `04c32d8195` moved four suppressions into the disable and enable pair
  that `AGENTS.md` rule `LN6` asks for.
  Checked at `04c32d8195`:
  the package's `lint` task exits 0 ("Found 0 warnings and 0 errors."),
  `lint:types` exits 0,
  and `test:unit` passes 87 tests with none failing;
  the run's own check held `test:sweep:control` at 10 checks.
  A porcelain word diff of the package's Markdown against main removed no word,
  and the only added words are the `sweep/README.md` sections that give each suppression its reason.
  This file and the first-screen directions README were then joined by hand and lint clean.
  Still open from the lint request:
  135 findings in 13 `src/content` MDX pages,
  which `monochromatic-lint` reports over the folder and the package's `lint` task does not run;
  the lint plugin's warning that `task.ts` sits in no TypeScript project,
  so the readonly-parameter rule reads that file without types,
  which is filed as issue 6918 because every package leaves its `task.ts` out the same way;
  the lint brief's test of "`monochromatic-lint <file>` exits 0" was wrong,
  because warnings leave the exit status at 0 by design unless `--max-warnings` is passed
  (`package/linter/monochromatic-lint/README.md`,
  "Exit statuses"),
  so a clean file is one checked with `--max-warnings 0`.

- 2026-12-04T12:29:28-05:00:
  `7d0a6db5d3` clears the Markdown findings of the English and Catalan magicbread posts
  and turns the Catalan about page's bold diploma line into the heading it reads as;
  a build before and after renders both posts to the same HTML once whitespace is collapsed.
  That comparison also showed two builds of one content tree disagreeing:
  the root language chooser listed its languages in a new order
  and the root `/mdx` chooser changed language,
  because `groupByLang` and `groupByName` kept the order posts arrive in,
  which is newest first.
  `b214110824` makes both follow the site's language order (`locales`),
  with `src/lib/content-group.unit.test.ts` failing on the old groupers and passing on the new;
  a build with the old groupers lists English before Catalan on the Chinese "On Humanity" fallback page,
  and one with the new lists Catalan first.
  Adopted under the consolidated design's "first available language" for the root chooser pages,
  open to the owner's veto:
  "first" now means first in the site's order,
  so a root chooser page heads with Catalan wherever a Catalan translation exists.
  A trailing-newline edit to a Chinese post was tried as a second control
  and moved nothing under either grouper,
  so it could not show a difference;
  why the first pair of builds moved and that edit did not is not read.
- 2026-12-04T12:29:28-05:00:
  the case-study run ended with three commits on `feat/ssg-aquati-cat-case-study-drafts`;
  the session checked its numbers against the root README,
  the site README,
  the typeface and the music player READMEs,
  and corrected two sentences its sources do not support (`docs(ssg-aquati.cat): two draft sentences keep to what their sources say`).
  The run probed `sudo -n true` once to read the audit log,
  which `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` forbids;
  the probe answered 0,
  so passwordless `sudo` reaches agent commands on this machine,
  and the run used it for nothing further.
  Its browser check failed on a Chrome launch and on AppArmor-confined browsers,
  so the session renders the drafts itself.

- Where the work stands,
  2026-12-05T04:27:00-05:00:
  the case studies and the root language pages are live on all five names as build `2026.12.05.084345-3f4ed4c739a3`
  (squash merge `3f4ed4c739`,
  publish run 47500505935,
  every job green);
  the branch,
  its worktree and its preview unit are gone,
  as the owner chose ("Squash at merge,
  delete branch").
  The facts came from the owner's Figma exports of the two team projects
  (`DONE project presentation.deck`,
  `Todo app - Personas and creative brief.fig`,
  `Team 6 Maze usability report.fig`,
  `Morph presentation.deck`,
  `Branding style guide draft 2 (wip).deck`),
  from the code of `package/done/app` and `package/typeface/aquaticat`,
  and from the owner's answers of 2026-12-05,
  recorded in the squash commit's message.
  Agent wording follows the owner's resume ("directing AI coding agents"),
  adopted and open to the owner's veto.
- The publish's speed,
  2026-12-05T04:27:00-05:00.
  The owner asked "Can we fix the slowness?
  Surely pnpm supports caching with gh actions?".
  Measured in run 47500505935:
  `wait-origin` 7 min 38 s,
  the mirror write over 3 min,
  setup with the whole-workspace install 25 to 43 s per job.
  A pnpm store cache lost on Linux when measured in October (`doc/decision/ci-caching.md`),
  so the owner chose "Trim the install (Recommended)":
  `d030bd82e8` installs only the site package with this runner's native binaries,
  through a new `native-binaries` input of `.github/actions/task-cli-setup`;
  setup then took 5 s (build),
  6 to 8 s (sweep) and 8 s (aws) in runs 47502680080 and 47503543569.
  Run 47503543569 then failed in `fastly`:
  the filtered install left out the separate workspace package `@monochromatic-dev/ssg-aquati.cat-fastly-serve`,
  whose `compute-js-static-publish` `publish:fastly` starts (spawn ENOENT),
  so the Fastly names kept the previous build while the origin and the AWS names took the new one,
  with the same content.
  `1cf8a053cb` adds a guard to the workflow test,
  shown red on that workflow,
  and `2ae136aca0` lets `install-filter` take several selectors and gives the `fastly` job the Fastly app too.
  Run 47505051987 then lost its sweep to an EPIPE nothing listened for:
  `runBrowserCommand` wrote standard input to an `agent-browser` that had already exited.
  `310b57c30f` and `05b51f7d3b` handle that error,
  with a test shown red without the listener,
  and the run's failed jobs were re-run:
  every job passed,
  and all five names serve build `2026.12.05.093636-2ae136aca0ee`.
  `9a9de6a80a` adds `mirror.fastly.aquati.cat` to the `verify` job,
  which had asked four names,
  after a local `publish:verify` of that build passed on all five.
  The owner then chose "Drop the wait" over keeping it:
  `4cdf229d2c` writes the mirrors right after the release while `wait-origin` polls beside them,
  and `verify` waits for both;
  a failed origin install now leaves the mirrors ahead of the origin until fixed (review finding M6,
  accepted).
  For the origin's five-minute timer the owner chose a GitHub release webhook
  ("Webhook through Caddy (Recommended)",
  receiver "Ubuntu's webhook package (Recommended)",
  timer "Keep 5 minutes" as the backstop),
  after an SSH trigger proved unworkable:
  `package/config/tofu/hetzner.tf` admits SSH only from the home ISP and Coolify ranges,
  and GitHub-hosted runners come from 8,350 ranges.
  `fd192efc36` and `4fdff9463d` hold the Caddy route
  (GitHub's nine hook ranges only,
  with a test shown red without the range line),
  the hooks file,
  unit and polkit rule,
  and `HANDOVER.origin-webhook-setup.md`,
  which the owner runs on the server and in GitHub's webhook form;
  no firewall rule is needed,
  because 443 is already open and the receiver listens on loopback.
- The owner ran `HANDOVER.origin-webhook-setup.md` on 2026-12-06
  (GitHub's ping reached the hook at 10:42:12Z).
  Publish run 47640041787 (`5d15ee363a`) passed every job:
  the `published` delivery answered `200` at 10:50:49Z,
  `wait-origin`'s wait step took one second,
  because the origin answered the new build on its first poll,
  and `verify` passed on all five names.
  `ccbf5039ec` corrects the wait's failure message,
  which still said no mirror was written.
  Two more publishes that morning measured the webhook again.
  In run 47641525550 the `published` delivery answered `200` at 11:07:16Z,
  yet the origin served the new build only at 11:12:58Z,
  about when the timer next fired.
  In run 47643024240 it answered `200` at 11:23:49Z,
  and the origin served the build by 11:23:53Z.
  A poller on the workstation during that run saw GitHub's `releases/latest` name the new release only at 11:24:04Z,
  17 s after it was published and after the origin already had it,
  so the pointer the server reads moves at different times in different places.
  That the miss at 11:07Z was the server reading `latest` before it moved is inferred,
  not confirmed:
  the journal of `aquati.cat-sysupdate.service` for that minute would show it.
- `af223dd344` runs `fastly` beside `aws`,
  both after the release
  (run 47641525550:
  `fastly` from 11:07:20Z to 11:08:08Z while `aws` ran),
  so an `aws` failure no longer holds the Fastly name back.
  `164c56d938` runs the S3 uploads and deletes side by side,
  as many as the runner has processors,
  with tests shown red against a missing barrier,
  a missing stop after a failure and a missing refusal of zero.
  The S3 write took 81 s in run 47643024240,
  against 201 s and 243 s one at a time in runs 47640041787 and 47641525550,
  and that publish took 9 min 10 s from dispatch to the end of `verify`,
  against 12 min 15 s and 12 min 31 s.
- On the miss the owner chose "Retry until it lands (Recommended)",
  2026-12-06.
  `276f2bf88b` adds `aquati.cat-sysupdate-release@.service`,
  started by the webhook with the build id as its instance:
  each run starts the update and succeeds only once the releases folder holds that build,
  otherwise again 15 s later,
  eight runs at most.
  The hooks file also requires the tag to match the release job's `BUILD_PATTERN`,
  and the polkit rule now lets the receiver start only those instances;
  a test keeps the three copies of the pattern equal.
  In an `ubuntu:24.04` container with systemd 255.4-1ubuntu8.19 and a stand-in update,
  a release landing on the third run failed twice and then succeeded,
  a release that never landed stopped after eight runs,
  bad tags,
  unsigned requests and `edited` releases got `403`,
  and polkit refused the receiver's user the plain update and a non-build instance.
  The receiver unit and `polkit.service` could not start under rootless podman,
  so both ran by hand there.
- The owner asked on 2026-12-06 to look into three more speed-ups,
  each measured before any change:
  - Sparse checkouts,
    on the trial branch `ci/site-publish-sparse-partial-checkout-trial` as dry runs of `292f5cba9b`.
    A tree-less clone (`filter: tree:0`) cut `version`'s checkout from 55 s to 4 s and 6 s,
    and a depth-1 blob-less clone (`filter: blob:none`) with a sparse list cut `sweep`'s from 29 s to 2 s and 6 s;
    run 47647984273 passed version,
    build and sweep.
    A blob-less clone of `build` made its `git lfs pull` take 287 s instead of about 1 s
    (run 47647000450),
    so `build` keeps its full checkout.
    The sparse list that worked:
    `.github`,
    `patches`,
    `package/pnpm-override`,
    `package/async-time/core`,
    `package/caught-value/core`,
    `package/config/rolldown`,
    `package/config/typescript`,
    `package/const/core`,
    `package/fs-path/core`,
    `package/hyperscript/core`,
    `package/i18n-compose/core`,
    `package/logger/core`,
    `package/numeric-format/core`,
    `package/or-throw/core`,
    `package/ownership-marker/foreign-borrowed`,
    `package/ssg/aquati.cat`,
    `package/test-harness/core`,
    `package/test-harness/core-diagnostic`,
    `package/test-harness/core-expect`,
    `package/test-harness/core-sandbox`,
    `package/monorepo-task/cli`,
    `package/monorepo-task/core-exec`.
    `patches` and `package/pnpm-override` were found by the install failing without them
    (`ERR_PNPM_PATCH_NOT_FOUND`,
    `ERR_PNPM_LOCAL_SUBDEP_NOT_ALLOWED`).
  - Unchanged uploads,
    from the manifests of four builds:
    two publishes with no content change in between had all 237 files identical,
    and the content change from 2026-12-04 to 2026-12-05 changed 134,
    added 27 and removed 26,
    so 161 of 237 files and 8.4 of 11.5 MB would still be uploaded.
  - The sweep:
    four passes of 114 pages (320 and 1280 px,
    light and dark) of about 36 s each,
    one after another in one browser session.
    Locally at four CPUs (`CPUQuota=400%`) on build 111824,
    one process took 147 s and 140 s,
    four processes with one pass and one session each took 45 s and 50 s,
    and every pass measured 114 of 114 pages.
- The owner chose all three on 2026-12-06,
  and each is built:
  `bd6f19529e` makes every checkout but `build`'s sparse and partial
  (guarded by `publish/site-publish-sparse-checkout.unit.test.ts`,
  `b7bd13d792`),
  `979be9c765` skips unchanged S3 uploads,
  with a `rewrite-all` input,
  and `bd5d66b97c` runs the sweep's four arms side by side,
  41.6 s locally at four CPUs.
  The owner also ran the runbook section "The update that retries until the release lands" that day.
  Publish run 47653454693 (`a9be157252`) then passed every job in 3 min 56 s from dispatch to the end of `verify`,
  against 12 min 15 s that morning:
  checkouts of 3 s in sweep,
  release,
  aws,
  fastly and verify and 6 s in version,
  the sweep 41 s,
  the S3 write 9 s with no served file uploaded (nine commands),
  and the origin on the new build about 31 s after the `published` delivery answered `200` at 13:13:56Z.
- Next:
  the owner retires the seed a week after the first publish (runbook step 20).

## Found while building

- 2026-12-03T04:55-05:00,
  the vetting of Fastly's static publisher
  (`package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`,
  unapproved):
  it passes at `@fastly/compute-js-static-publish` 8.1.1 with `@fastly/js-compute` 4.4.2 and `@fastly/cli` 17.2.0,
  with seven conditions.
  Measured under `fastly compute serve` on the real `dist/`:
  the publisher sends no `Cache-Control` on HTML,
  feeds,
  the search index or the manifest,
  and `max-age=31536000` without `public` or `immutable` on static items.
  So the fifth round's question was wrong to say the cache times "come from the publisher's own settings":
  the Compute app the publisher scaffolds sets the header classes in a few lines of its own,
  which the next design pass writes out.
  The ranking against the VCL route stands,
  since that route needed hand-written cache rules too.
  The design also gains from the vetting:
  `.zst` companions excluded from the Fastly publish,
  a cleanup of expired collections that never overlaps a publish,
  the app deployed and the KV Store bound before the first publish,
  and rollback by republishing to the live collection.

- 2026-12-03T06:51:36-05:00,
  answered by the owner through the question tool:
  the rewritten content (about,
  resume and contact,
  the four portfolio pages and their Catalan copies,
  both PDFs),
  read on a local preview of main after two slips were fixed (the GitHub profile link and the diploma line,
  commit of 2026-12-03T06:49-05:00),
  "They look right";
  and the owner's one-time setup steps (design Part 4,
  "Once") start after the workflow,
  the Fastly app and the publish tasks are merged,
  when the session tells the owner.

## Decisions of the final round, and the owner's confirmation

Answered by the owner through the question tool at 2026-12-03T04:27:27-05:00.

- The old hashed resume link `/resume-no-pii.1b9eea04ad.pdf` answers the site's not-found page after the publish;
  no redirect.
  (The session had said in the seventh round that `/resume-no-pii.pdf` was the URL people hold;
  it answers 404 on the live site,
  and the live page links the hashed name.
  Corrected in the same round.)
- The design's own choices stand
  (the builds repository `Aquaticats/aquati.cat-builds`,
  public with a starter README;
  the bucket `aquaticats-aquati-cat-site`;
  one approval prompt,
  on the release job;
  the sweep blocking a publish on any failure;
  `InstancesMax=3`;
  a signing key with a two-year expiry and a renewal reminder;
  a public `/site-build.json`;
  an English-only not-found page),
  and the gate that held the publish for a new resume PDF is dropped.
- The owner confirmed a shared understanding of the plan:
  this file plus `DESIGN.site-update-of-2026-12.md`,
  with its section "Corrections from the second gate read".
  Building starts;
  nothing live changes except through the owner's runbook steps.

## Decisions of the ninth round, on where the server reads builds

The cross-vendor read found,
and the session confirmed,
that this repository has immutable releases on
(`gh api repos/Aquaticats/Monochromatic/immutable-releases` answered `{"enabled":true}` at 2026-12-02T23:36-05:00),
so no release here can gain or replace files and the eighth round's fixed-tag release cannot exist.
The owner asked whether GitHub serves releases at `/latest/`;
it does (`/releases/latest/download/<asset-name>`,
GitHub's page "Linking to releases"),
but in this repository "latest" is whichever package release was made last
(`monochromatic-cargo-shadow-v0.1.5-alpha.34` at 2026-12-03T03:56:41Z when measured).
Answered by the owner through the question tool at 2026-12-02T23:38:59-05:00:

- Site builds go to a separate repository (proposed name `Aquaticats/aquati.cat-builds`,
  open to the owner's veto),
  one new release per publish,
  always that repository's latest,
  with immutable releases on there too.
  Each release holds `aquati.cat_<version>.tar`,
  a `SHA256SUMS` naming it,
  and `SHA256SUMS.gpg`.
- `systemd-sysupdate` on the server reads `https://github.com/Aquaticats/aquati.cat-builds/releases/latest/download`.
  GitHub's release downloads resolved into `185.199.108.0/22`,
  which the server's firewall already allows (the cross-vendor read,
  from `package/config/tofu/hetzner.tf` lines 360 and 588).
- The publish workflow here holds one more secret:
  a fine-grained token that can create releases in that repository and nothing else.
  The owner creates the repository and the token.

## Adopted from the design reviews

Both reads are kept in the package
(`REVIEW.site-update-design-gate-read-on-sonnet-2026-12-02.md`,
a second pass;
`REVIEW.site-update-design-cross-vendor-read-on-deepseek-2026-12-02.md`,
cross-vendor).
Each finding below is taken into the design unless the owner says otherwise;
findings the later rounds made moot are named as such.

- One consolidated design document replaces the research proposal before the owner confirms it.
- The Caddy block the repository documents sends `no-cache` on clean URLs too:
  `@html path *.html` matches before `try_files` rewrites,
  measured with Caddy 2.11.9
  (`/en/about` answered with no `Cache-Control`).
  The rule becomes `no-cache` for everything and the immutable header for fingerprinted paths,
  and a test runs the documented block in Caddy and asserts both on clean URLs,
  `.html` paths and the 404 page.
- Every file without a fingerprint gets `no-cache` (search index,
  feeds,
  manifest,
  robots),
  on all three names.
- The publish order:
  the build release is created first,
  all assets at once;
  the origin is checked to serve the new build;
  only then are the mirrors written.
- The first cut-over seeds `current` from `/srv/ssg-test` before Caddy's root points at it,
  so the site never answers empty.
- The owner's runbook lists every live step:
  creating the builds repository and its token,
  the AWS role and bucket,
  the CloudFront distribution's edit (origin to the bucket,
  functions,
  error mapping) with its saved previous configuration,
  the Fastly Compute service,
  the move of `fastly.aquati.cat` with its certificate and DNS,
  the Fastly token secret,
  the GPG public key,
  the `.transfer` file and timer on the server,
  and the hand-kept Caddy block.
- CloudFront is tried first on a throwaway distribution with the live policies,
  since the live origin request policy forwards the viewer's `Host` header,
  which an S3 origin may refuse;
  Fastly is tried first on the Compute service's own default domain.
- The S3 origin access grants listing,
  so a missing page answers 404 rather than 403,
  and only 404 maps to the not-found page.
- The release job alone gets `contents: write`-equivalent rights,
  on the builds repository through its token.
- The build release holds the whole `dist/`,
  `.zst` companions included.
- Fastly's static publisher names fingerprinted files by pattern,
  since they sit at the root beside the HTML.
- The held branch `fix/ssg-aquati-cat-ready-bugs` (owner answer of 2026-11-10:
  it "lands as it stands") lands first,
  then contrast is measured again and only the rest of the quiz fix is built (a second visible channel beside colour).
- Issue 1540's callout accents are fixed with it.
- The root-level fallback pages (`/about` and the rest) get a heading and `lang` that match their content.
- The date at 320px no longer breaks inside itself.
- The line-wrapping tool,
  the lint rule `markdown/semantic-line-breaks` (break points at `markdown_break_points.rs:75-77`,
  per the consolidated design),
  is fixed before the content is rewritten,
  with a test that `.ca` and `.cat` survive;
  the content commits it broke are `f096c5f4a9` and `503a2ce20e`,
  not `72c435aedf`,
  which touched only `README.md`.
- The visible-defect sweep runs again on the build the workflow produces,
  before the publish,
  and the external links on the refreshed pages are fetched.
- If technology vetting rejects Fastly's static publisher,
  the question returns to the owner with the VCL and Object Storage route and its price.
- A Catalan page's dates differ from its English page's when the translation was committed later;
  that is each file's own history and stays.
- Moot after later rounds:
  the bucket-pointer commit point,
  the receiver program,
  tag-prefix discovery and `releases/latest` in this repository.
- Dismissed:
  the cross-vendor read's claim that every post's oldest author date is 2026-07-15,
  which came from `git log --follow --reverse` (see the corrected fact).

## Decisions of the eighth round

Answered by the owner through the question tool at 2026-12-02T23:17:37-05:00.

- The server takes each site build with `systemd-sysupdate` (systemd 251 and later):
  one `.transfer` file with a `url-tar` source and a `directory` target,
  `CurrentSymlink=` for the folder Caddy serves,
  `InstancesMax=` for old copies,
  and its timer.
  We own no program on the server.
  Because `url-tar` reads every version from one address plus `/SHA256SUMS`,
  site builds go into one GitHub release whose tag never changes (for example `site-aquati.cat`)
  (superseded by the ninth round:
  immutable releases forbid that here,
  so builds go to a separate repository,
  one release each),
  each build adding `aquati.cat_<version>.tar` and an updated `SHA256SUMS`;
  it is never marked the latest release.
  Whether the server has `systemd-sysupdate` is to be checked during setup.
- Site builds are signed:
  the workflow signs `SHA256SUMS` with a GPG key kept in the repository's secrets,
  and the server holds its public key,
  with `Verify=yes`.
  Correction at 2026-12-02T23:18-05:00:
  the question said signing stops even a compromised GitHub account;
  it does not stop anyone who can run the publish workflow,
  since the key is in that workflow's secrets.
  It stops changes to the release's files or the download by anyone who cannot.
  Put back to the owner in the same turn,
  who answered "Keep signing (Recommended)" at 2026-12-02T23:20:04-05:00.

## Decisions of the seventh round, on the design reviews

Answered by the owner through the question tool at 2026-12-02T23:13:45-05:00,
on findings of the gate read kept at `package/ssg/aquati.cat/REVIEW.site-update-design-gate-read-on-sonnet-2026-12-02.md`.

- A post's updated date counts only commits that changed the file's content,
  so a pure move is skipped by itself,
  and a checked-in list names mechanical commits to skip as well
  (the bulk rename `ece5b7553f` and the line-wrapping commits among them;
  corrected 2026-12-03T01:27-05:00:
  `72c435aedf` touched only `README.md` by `git show --stat`,
  and `git blame` puts the broken lines in `f096c5f4a9` and `503a2ce20e`).
  The README's rule "Every commit touching the file bumps `updated`" changes to match.
- The owner gives agents short-lived access limited to throwaway resources:
  an AWS role for one test bucket and one test distribution,
  and a Fastly token for one test service.
  Agents build and test on those;
  the owner makes every live switch from a runbook.
- If the server's outbound firewall does not reach GitHub's release downloads,
  an agent widens `package/config/tofu/hetzner.tf` in a commit and the owner applies it.
- The client website work is listed on the about page,
  the resume and contact page and in both PDFs,
  with no portfolio page of its own.
- What program runs on the server:
  the owner asked "Surely there is something already out there and we don't need to own new code?"
  instead of choosing,
  so existing tools are researched before anything is written.
- The owner recovered the server's site block,
  the same one recorded in the fifth round:
  `aquati.cat { log; import tls13; root * /srv/ssg-test; try_files {path} {path}.html {path}/index.html; file_server { precompressed } }`.

## Decisions of the seventh round, on the resume and CV

Answered by the owner through the question tool at 2026-12-02T23:09:36-05:00.

- `resume-aquaticat.pdf` is published at the old URL `/resume-no-pii.pdf`,
  and `cv-aquaticat.pdf` at `/cv-no-pii.pdf`;
  the resume and contact page links both.
- The site withholds the college's name as the PDFs do ("an Ontario college"),
  in English and Catalan.
- The client website work is listed everywhere the site lists work,
  in the owner's words:
  "Keep the client website work everywhere,
  the client is okay with real name everywhere."
  This reverses the fourth round's choice to leave it off.
- The site's facts and headline follow the resume:
  "Front-End Developer · UI/UX Designer · TypeScript,
  Rust,
  AI Coding-Agent Tooling",
  "Mandarin Chinese (Fluent)",
  the Dean's Honours List once,
  and no Frontend Masters line.

## The resume and CV the owner supplied

Given by the owner at 2026-12-02T23:05-05:00 as two paths on this machine
(a folder outside the repository;
its name is not recorded here,
because it names the college the owner chose to withhold):
`resume-aquaticat.pdf` (one page) and `cv-aquaticat.pdf` (six pages),
both made with Typst 0.15.1 and dated 2026-12-01.
Read whole by text and by a rendering of every page at 2026-12-02T23:06-05:00:
each is marked "Sanitized copy:
identifying details removed.
Full version on request:
<an@aquati.cat>",
holds no photograph,
names the college only as "Ontario college (name withheld in this copy)",
and its document information names only the author "Aquaticat".
(`pdfimages` and `pdfdetach` were refused with "Permission denied" by this machine's confinement,
so embedded images and attachments were judged from the rendered pages.)
Facts in them that differ from the site's pages today:
the headline "Front-End Developer · UI/UX Designer · TypeScript,
Rust,
AI Coding-Agent Tooling";
"Mandarin Chinese (Fluent)" where the about page says "(Native)";
freelance work for a named client (Oct to Nov 2026);
the college name withheld;
the repository at `github.com/Aquaticats/Monochromatic`;
and no Frontend Masters line.

## Facts measured on 2026-12-02

- The live homepage answers with `Last-Modified: Tue, 12 May 2026 18:15:37 GMT`
  (`curl --include https://aquati.cat/`),
  and the live English index does not link `/en/guess-the-tagline`,
  which main has.
  So the live site is older than main.
- `aquati.cat`,
  `pnpr.c.aquati.cat` and `penpot.c.aquati.cat` resolve to the same address (`dig +short`),
  the Coolify host whose runbook (`doc/runbook/deploy-pnpr-registry.md`) records that agents get no host SSH,
  Coolify API or DNS token.
- No GitHub release of `Aquaticats/Monochromatic` has a tag naming the site
  (`gh release list --limit 1000`,
  tags matched against `ssg`,
  `aquati` and `site`),
  `mise.toml` has no deploy task,
  and `~/.ssh/config` names no Hetzner host.
  Which release and which server commands the owner uses is still open.
- 86 open issues mention `aquati.cat`
  (`gh issue list --state open --search 'aquati.cat in:title,body' --limit 1000`):
  labels bug 31,
  documentation 30,
  enhancement 24,
  needs-triage 61,
  ready-for-agent 17,
  ready-for-human 8,
  needs-human-review 17.
- `src/content/en/about.mdx` calls the owner an Interactive Media Design student,
  lists the program as 2023 to 2026,
  and says the owner is looking for opportunities.
  `public/resume-no-pii.pdf` was last modified 2026-04-16 on disk.
- Corrected 2026-12-02T22:49:00-05:00:
  an earlier line here said git dates cannot date the content,
  because every post's oldest author date read 2026-07-15.
  That reading came from `git log --follow --reverse`,
  which stops following at the first rename;
  `git log --follow` without `--reverse`,
  which `src/lib/git-dates.ts` runs,
  follows the history back
  (for `src/content/en/magicbread.mdx` its oldest commit is `616bd6a8d5`,
  2025-02-02,
  across the moves from `packages/webapp-content/ssg-test` and `packages/ssg/aquati.cat`).
  So published dates are right.
  What the survey saw is the updated date:
  the README's rule counts every commit that touches a file,
  so the bulk rename `ece5b7553f` (2026-07-15,
  9,312 files,
  every content file an exact rename) became nearly every post's "Updated" date and the date on its card.
- Catalan has 17 posts beside English's 18 (no `guess-the-tagline`);
  Chinese has one (`mdx.mdx`).
- The public page `src/content/en/todo.mdx` says the site "was hastily constructed" and lists one item:
  the "-> en" and "-> zh" links need better styling.

## The page of other people's sites, 2026-12-06T08:57:53-05:00

Unapproved and non-final:
built by the session from the owner's answers;
the owner declares completion.

The owner asked on 2026-12-06:
"Add a friendly links page to my site.
Links:
kit0444.github.io cathy-cai.page",
then "It probably shouldn't be a post.",
then "And it probably shouldn't be framed as \"friends\"?
Maybe just \"interesting sites\" or something?"

Answers of 2026-12-06T08:37:52-05:00,
to choices put with built screenshots in
`design/interesting-sites-page-2026-12-06/review-form-pick-where-the-interesting-sites-page-is-linked-from.html`:

- Where the link goes:
  "Header icon",
  over the footer (ranked first) and the landing page.
- The address:
  "/en/links (Recommended)".
- A line about each site:
  "Add the drafted lines",
  over name and host only (ranked first),
  with the risk that a degree or an affiliation in a line goes out of date stated in the option.
  The lines are the drafts put to the owner in full,
  in English,
  Catalan and Chinese.
- Publishing:
  "Publish after building (Recommended)".

Answer of 2026-12-06T08:57:53-05:00:
four 48 pixel controls and the name need 314 pixels where a 320 pixel screen leaves 288,
so the owner chose "Wrap icons to a second row" over hiding the name text on narrow screens (ranked first).
The header wraps with `flex-wrap`,
so the nav takes a line of its own only when the line cannot hold it.

Found while building:
the theme toggle's target was 20 by 20 pixels,
under the 48 pixel floor the other header controls keep.
Both options of the 08:57:53 question made it 48 by 48,
and it is.

Stated without a question:

- The page has no MDX,
  dates or tags,
  so it is in no post grid,
  tag page,
  feed or search index.
- The build refuses a post named `links`,
  which would be written over the page
  (a planted `src/content/en/links.mdx` stopped the build with `PostNamedLikeTheSitesPageError`).
- The bare `/links`,
  with no language,
  answers the not-found page,
  as a tag page's bare address does.

Published:
run 47658896262 of `site-publish` built commit `5aefad2552` as `2026.12.06.140705-5aefad255237`,
and every job passed,
6 minutes 45 seconds from dispatch to the end of `verify`,
which asked all five names for the build.
Its `wait-origin` job took 2 minutes 47 seconds,
against 27 seconds in run 47653454693 that morning;
the server's journal would say how many retries the origin's update made,
and that is the owner's to read.
`https://aquati.cat/en/links` was then read in agent-browser at 320 pixels:
the two-line header,
the icon linking `/en/links`,
the lines in English and in Chinese,
no overflow and no page error.

## Faster publishes by merging jobs, 2026-12-06T09:19:45-05:00

Unapproved and non-final:
built by the session from the owner's answers;
the owner declares completion.

The owner wrote on 2026-12-06:
"You can make the gh actions much faster by merging and avoiding doing the same work multiple times."
Run 47658896262 had taken 6 minutes 45 seconds across 8 jobs,
most of which checked the repository out and installed Node,
pnpm and the dependencies again.

Answers of 2026-12-06T09:19:45-05:00:

- `version`,
  `build` and `sweep` as one job:
  "Merge them (Recommended)".
- The origin wait as a step of `verify`:
  "Fold it in (Recommended)".
- The two merges that would put a credential beside code that does not need it
  (`release` into `build`,
  and `aws` with `fastly`):
  "Neither (Recommended)",
  with "Neither now,
  but start researching how we can merge even more while not exposing secrets to who don't need it,
  and check prior arts."
- Caching between runs:
  "Look into caching (Recommended)".

Built:
`47a5320abe` merges the jobs and folds the wait;
`37ce0f6507` makes the merged job read the build id from its own stamp step
and adds `publish/site-publish-job-outputs.unit.test.ts`;
`f3f5e49a40` widens that suite to step-output reads.
The stamp checks the commit's shape and its ancestry before it checks the commit out,
so the input is still never used before it is checked.

Measured:

- Dry run 47660682514 of `47a5320abe` stopped at the manifest step with "the build id is empty":
  the step read `needs.build.outputs.build`,
  which is empty inside the job that makes it.
  The new suite fails on that read,
  and on a `steps.stamp` read planted in `verify`,
  each shown before the fix was kept.
- Dry run 47661060157 of `37ce0f6507` passed;
  its `build` job took 2 minutes 41 seconds.
- Publish run 47661713872 of `f3f5e49a40` passed in 4 minutes 6 seconds,
  every job green and `verify` reading all five names.
  Its origin wait took 1 second,
  because the origin served the build before the mirrors finished.
- Step by step against run 47658896262,
  the merge removed the `version` job's 11 seconds and its hand-off,
  and the sweep job's hand-off,
  checkout,
  download and setup,
  14 seconds;
  the merged job adds a Node setup of 1 to 2 seconds.
  That is about 25 seconds a run.
- The fold saves the setup `verify` used to do after the wait only when the origin is the last name to take the build;
  in run 47661713872 it was not.
- Whole runs are not compared:
  the sweep's tool install alone took 18,
  37 and 40 seconds in the three runs of the merged job,
  more than the merge saves.

Caching,
looked into:

- No allow-list change would be needed:
  the repository allows `actions/*`,
  GitHub-owned and verified actions,
  with SHA pinning required
  (`gh api repos/Aquaticats/Monochromatic/actions/permissions/selected-actions`,
  read 2026-12-06).
- The sweep's tool install of run 47658896262 took 20.7 seconds:
  `apt-get update` about 5.8,
  `apt-get install` of the browser's system libraries about 10
  (fetching about 5,
  including `fonts-noto-cjk` at 61 MB),
  the 198 MB Chrome download about 3,
  and `caddy` with the `agent-browser` package about 2.
  Each job's Node and pnpm setup took about 7 seconds:
  Node 1.2,
  pnpm 1.9,
  the filtered dependency install 3.7.
- `doc/decision/ci-caching.md` measured a pnpm store cache as a loss on Linux
  (a restore of 7 seconds plus an install of 8,
  against 8 to 9 without),
  and its rules require each entry to pay for its restore and its share of the 10 GB cap.
  By that measure neither the browser nor the apt packages would pay,
  and `apt-get update` and the install itself would still run,
  so no cache is proposed.
  The apt work is the larger cost,
  and the research below covers ways to need less of it.

Research:
the Pi run `research-merging-site-publish-jobs-without-shared-credentials`
wrote it on branch `docs/ssg-aquati-cat-research-merging-publish-jobs-without-shared-credentials`,
after it was sent the caching policy and the CI plan of the same day
(`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`).

Research,
answered:
`RESEARCH.merging-site-publish-jobs-without-sharing-credentials-2026-12-06.md` (merged as `af49c91a86`;
two of its citations checked against their sources by the coordinating session) finds that no merge of `release`,
`aws`,
`fastly` or `verify` keeps each credential from the other job's code,
because permissions,
environments and the fresh machine are all set per job.
It ranks by wall time a job image holding Node,
pnpm and the tools first
(ceiling 18 to 40 seconds,
its pull unmeasured),
then trimming the setup of `release` and `verify`,
then a cache (ceiling about 5 seconds),
then reusable workflows (none),
then a credential's step in a container inside a merged job
(no established saving,
and the one option that crosses credentials).
`zizmor` in its auditor persona warns that `FASTLY_API_TOKEN` is read outside an environment.

Answers of 2026-12-06T10:33:51-05:00,
to the research's open choices:

- A prebuilt job image:
  "Skip the image",
  over measuring one on a trial branch (ranked first).
- `release`'s checkout:
  "Check out only what it reads (Recommended)".
  Built in `22ff4acb30`:
  `.github/actions/task-cli-setup` and `package/monorepo-task/cli`,
  with the root files cone mode keeps.
- `verify`'s five-name check:
  "Keep the package task (Recommended)".
- The Fastly token:
  "Move it (Recommended)".
  The session created the environment `site-publish-fastly`
  (deployment branch policy `main`,
  no reviewer) and `22ff4acb30` makes the `fastly` job name it;
  GitHub hands the job the repository secret until the token is set in the environment,
  which `HANDOVER.fastly-token-environment.md` has the owner do.

## The new logo, 2026-12-06

Unapproved and non-final:
built by the session from the owner's file;
the owner declares completion.

The owner asked on 2026-12-06 to update the logo and favicon from a new SVG they sent.
`91ffcebb31` makes it `public/favicon.svg` byte for byte
(it carries no editor metadata,
comments,
text or embedded images),
so the header logo and the SVG favicon change,
and `generate:favicons` rebuilt the ICO and the four PNG icons from it.
It is the same diamond in deeper purples with finer shading,
and reads at 16 pixels on the light and dark page colours.
It weighs 456,970 bytes against the old 2,711:
about 30 KB with the zstd the site serves,
fetched once per visitor and then cached as an immutable fingerprinted file.
The generator now ends `manifest.webmanifest` with a newline,
as the committed copy does.

Published,
with the new logo:
run 47669131138 of `site-publish` built `d4134879c4` as `2026.12.06.154901-d4134879c434`
and passed every job in 4 minutes 6 seconds.
`release`'s checkout took 2 seconds,
against 3 and 6 seconds in the two runs before the trim.
GitHub recorded the `fastly` job's deployment under `site-publish-fastly`,
so the environment applies;
the token it read is still the repository secret until the owner runs the Fastly runbook.
`https://aquati.cat/en` was then read in agent-browser:
the header logo and every favicon link name the new fingerprinted files,
and the SVG is served with zstd at 30,558 bytes.

The Fastly token,
moved:
the owner's first copy of the runbook's commands changed nothing
(`gh` answered `HTTP 404` for a URL holding `Monochromatic%C2%A0`),
because `glow` pads inline code with U+00A0
(`doc/troubleshooting/glow-pads-inline-code-with-non-breaking-spaces-that-copied-commands-carry.md`);
the owner then typed the commands,
and at 2026-12-06T17:35:12Z the environment held `FASTLY_API_TOKEN` and the repository no longer did,
read as names only.
Publish run 47680136991 of `e43e442b95` passed every job in 4 minutes 14 seconds,
its `fastly` job publishing with the environment's token,
and GitHub recorded that job's deployment under `site-publish-fastly`.

## Open questions

None for the owner now.
The design's Part 5 lists the unknowns found out while building,
each with who finds it out and an exit.

## Stated without a question

- Links to `github.com/Aquaticat/Monochromatic` in the content name the repository's old place;
  it is now `github.com/Aquaticats/Monochromatic`,
  so the refresh points them there.
- A removed page answers with the site's own not-found page.

## Decisions of 2026-12-07: the site as a design portfolio

Answered by the owner through the question tool and in plain text on 2026-12-07,
while a Claude Code session wrote a design-internship application.
They supersede the second round's "new posts or pages are not in scope" for portfolio pages.
Recorded 2026-12-07T17:59:44-05:00.

- "aquati.cat should be a portfolio.
  If it isn't yet,
  then we must fix it."
  The bar the session used is the internship posting's:
  three or more projects across at least two mediums,
  each with its design rationale,
  from idea to execution.
- A case study of the browser editor the owner built for Tales for Safer Trails,
  a team campaign with a public health unit that took part in the project:
  "Show it,
  but don't say" the city.
  The page names neither the city nor the unit,
  and its screenshot is cropped above the one-pager's footer,
  which carries both;
  it links no source folder,
  because the editor's bundled one-pager carries them too.
- The motion-design course piece stays off the site:
  its character is an existing one,
  and the owner judged that showing it "could count as commercial use".
- The owner exports the Figma frames for the DONE and Morph Apply pages themselves;
  the list the session asked for is in the owner's application folder,
  `figma-exports-for-aquati-cat/README.txt`.
- The Music Player is design work,
  and the old one-line description ("local-first player ... true-peak metering") hid that:
  the owner,
  after the session misread it as engineering,
  said "if you misunderstood the music player entry,
  it means we have fixes to do anyway."
  So the player has its own case study,
  and the about page,
  the resume and the CV describe it as product design.
- Publish early and often this session:
  improve what is live without waiting for the owner at each step.

Published on 2026-12-07 by the session:
the diploma fix (`0fa5a89380`,
run 47936059193),
the Music Player and Safer Trails case studies with the corrected PDFs (`563c8dec43`,
run 47938019151),
and the about page's Music Player bullet (`c306079552`).
Open:
the owner's Figma exports,
the Catalan of every page written that day,
which no Catalan reader has checked,
and the owner's review of both case studies.
- The DONE case study's usability findings stay as written,
  now credited to the team's report on the tests rather than stated in the owner's voice;
  the owner chose to leave them (2026-12-07) and asked that no page imply the testers were at fault.
