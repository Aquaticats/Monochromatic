# The aquati.cat site update of December 2026: one design

Note 2026-12-15T19:07:00-05:00:
`toolchain.plan.jsonc` and `toolchain.lock.json` are now `chromapm.plan.jsonc` and `chromapm.lock.json`
(renamed on 2026-12-14 in `f6f0e0ef8b`);
where this page says what was done it keeps the old names.

**Unapproved and non-final.**
The owner has declared nothing here complete.
Its source is the owner's own decisions,
`package/ssg/aquati.cat/TODO.site-update-decisions-and-open-questions.md`
(nine rounds on 2026-12-02,
its final round on 2026-12-03,
plus what the session adopted without a question
and every finding of the two design reviews it took in).
Each decision there is the project's own requirement;
where a later round changed an earlier one,
the later one holds,
and this document follows the later one.
Nothing here is built,
nothing was deployed,
no live resource was touched and no credentialed call was made.

This document **supersedes** `package/ssg/aquati.cat/PROPOSAL.deploy-to-the-origin-and-both-mirrors.md`
(read at `git show e7ba82900d:...`,
unapproved),
whose route the owner changed in the fifth,
eighth and ninth rounds.
Where the two differ,
this document decides and the proposal is history.
It also settles the findings of `package/ssg/aquati.cat/REVIEW.site-update-design-gate-read-on-sonnet-2026-12-02.md`
(a second pass,
not independent) and `package/ssg/aquati.cat/REVIEW.site-update-design-cross-vendor-read-on-deepseek-2026-12-02.md`
(cross-vendor),
except where a later round of the decisions file already made one moot.

Written 2026-12-03 by a Pi run on DeepSeek,
in the worktree `.claude/worktrees/ssg-aquati-cat-site-update-consolidated-design-2026-12-02`.
What this run did:
read the decisions file,
the proposal,
the survey and both reviews whole,
read the `systemd-sysupdate` transfer-file documentation,
and read the package's code,
`Caddyfile`,
`mise.toml`,
parts of the firewall source
and one release workflow.
What it could not do:
it ran no probe of the Caddy block that answers requests
(see "What this design could not check").
Every fact below carries the file and line,
the command,
or the page it rests on,
and anything not checked says so where it is used.

Mended 2026-12-03 by a second Pi run,
in the worktree `.claude/worktrees/ssg-aquati-cat-site-update-design-fixes-from-the-cross-vendor-read-2026-12-03`,
against `package/ssg/aquati.cat/REVIEW.site-update-consolidated-design-cross-vendor-read-on-deepseek-2026-12-03.md`,
called the consolidated-design read below.
That read found H1 to H3,
M1 to M11 and L1 to L10 against the version written on 2026-12-02;
every one is mended here,
and the mending run's own probes are named where they decide a sentence.
The read's own control,
`test:caddy-block`,
is the durable one:
the probe files it cites expire a day after their last change.

## Corrections from the second gate read

Folded into the text they override on 2026-12-03T04:32:44-05:00,
before any building step,
by a Pi run on DeepSeek in the worktree
`.claude/worktrees/ssg-aquati-cat-design-corrections-folded-into-its-text-2026-12-03`,
together with the final round of the decisions file.
The corrections came from `package/ssg/aquati.cat/REVIEW.site-update-mended-design-gate-read-on-sonnet-2026-12-03.md`
(a same-vendor second pass,
unapproved and non-final),
and that read stays in the package as the record of what they were.
A cross-vendor advisor read of the folded text (a model of another vendor,
consulted through this run's advisor tool) found contradictions in the runbook's order that the fold itself introduced:
the throwaway Fastly service deleted before the domain moved onto it,
the timer enabled before the release it fetches existed,
and the renewal step needing a secret key nothing kept.
Each is mended in the text it lives in,
and no other review of this fold was run.

Where each folded correction lives:

- the OIDC subject the `aws` job presents,
  and the role trust that must name it (Part 3,
  runbook step 7),
  with the agent-run assume on the throwaway role in runbook step 8;
- the signing keyring written under both names systemd reads,
  and the key made in a fresh `GNUPGHOME` with fingerprint-named exports and a renewal step (Part 3,
  runbook step 3);
- the `systemd-sysupdate` binary's full path in the unit and in the runbook (Part 3,
  runbook steps 4,
  5 and 20),
  beside the `gpg` and `systemd-pull` checks;
- every job's `needs` list naming `version`,
  the `version` job's own `outputs:` map,
  the input passed through `env`,
  and the dry run's condition (Part 3);
- the runbook's order:
  firewall reach measured on an existing public release asset,
  the timer enabled only once a release exists,
  and both mirror switches after the first publish (Part 3,
  runbook steps 4,
  9,
  15,
  17 and 18);
- the S3 prune before the manifest write,
  the role's `s3:GetObject` and `s3:AbortMultipartUpload`,
  and the bucket's region (Part 3,
  runbook step 7);
- `no-store` asserted on the origin alone,
  with each mirror's error headers read on the throwaway copies
  (Part 1,
  Part 3,
  Part 2 step 12,
  runbook steps 9 and 10);
- the agent-run throwaway publishes,
  and the owner's steps that issue and revoke their access
  (Part 2 step 12,
  runbook steps 8,
  9,
  10 and 12);
- the college's name withheld in all eight content files,
  with a control over `dist/` and the PDF text
  (Part 1,
  Part 2 step 9);
- the stale `github.com/Aquaticat/Monochromatic` links repaired in all four files (Part 1);
- the old hashed resume link answering the not-found page,
  and no `resume-pdf-sha256` gate anywhere
  (Part 1,
  Part 3,
  runbook steps 13 and 14);
- the `test:caddy-block` wrapper Caddyfile (Part 2 step 8);
- the timer sentence,
  the manifest's second clock,
  the release job's token and artifact,
  the dry run's condition,
  the rollback's oldest version and the rename filter (Part 3,
  Part 2 step 3).

## Corrections from the Fastly vetting of the static publisher

Folded into the text they override on 2026-12-03T05:38:09-05:00,
before any step that touches the Fastly mirror,
by a Pi run on DeepSeek in the worktree of this branch,
which is `.claude/worktrees/ssg-aquati-cat-design-takes-the-fastly-vetting-2026-12-03`.
Its source is the record `package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`,
which is unapproved,
and which recommends `@fastly/compute-js-static-publish` 8.1.1 with `@fastly/js-compute` 4.4.2
and `@fastly/cli` 17.2.0 under seven conditions.
That record measured the publisher under Fastly's local Compute server on this site's own `dist/`,
so where it and an earlier paragraph of this design differ the record wins,
and the sentence that was wrong is named where it stood.
Neither that run nor this one called a Fastly account,
so the record holds the measurements,
and the control named under each correction is what keeps them true after its probe files expire.

Where each correction lives:

- the three versions the record approved are pinned exactly in the app's `package.json`,
  and Part 2 step 11 says which five of the record's seven conditions this design carries;
- all three cache classes are set by the Compute app's own code because the publisher can express none,
  as Part 1 and Part 3 "The Fastly side" say;
- `.zst` companions are left out of the Fastly publish,
  as Part 3 "The Fastly side" says;
- the app is deployed and the KV Store bound before the first content publish,
  per Part 3 and runbook steps 10 and 11;
- the cleanup runs where no publish can overlap it,
  per Part 3's `fastly` job;
- rollback republishes the older build to `live` and is no `collections promote`,
  per Part 3 "Rollback";
- the not-found item closes as a measurement question and keeps its number,
  while the one difference it leaves for the owner is written inside it,
  per Part 5 item 6;
- the assumptions and the unchecked list narrow to what the record measured and what it left open.

## Corrections from the round that made the workflow agree with its tasks

Folded into the text they override on 2026-12-03,
with no building step after them,
by a Pi run on DeepSeek in the worktree `.claude/worktrees/ssg-aquati-cat-workflow-and-publish-tasks-agree-2026-12-03`.
The workflow and the publish tasks were written by two separate rounds against this design's names,
and nothing compared them,
so the first real publish would have stopped at the `aws` job.
Every disagreement below was measured on the branch before it was mended,
and the durable control is the suite named under each one;
no run dispatched a workflow,
called AWS,
Fastly or the server,
or wrote a release.
A task this design writes as `mise run //package/ssg/aquati.cat:<task>` is a `task.ts` task,
which CI starts with `task-run //package/ssg/aquati.cat:<task>`:
the decision `doc/decision/mise-free-ci.md` took mise out of every workflow on 2026-10-25,
and a local `mise run` still reaches the same body through `mise.toml`.

Where each correction lives:

- `publish:aws` refuses to run without `--bucket` and `--release-assets`
  (`publish/aws-publish.ts`,
  `requireOption`),
  so the `aws` job gives both,
  and the release's three assets reach it as the `site-release-assets`
  workflow artifact the `release` job uploads rather than a `curl` of the builds repository's release;
  that choice is the artifact branch of the two this section's Part 3 leaves open,
  and it keeps `publish/README.md`'s sentence about the caller placing the files true
  (Part 3,
  "The workflow";
  Part 2 step 10);
- the site tree is `package/ssg/aquati.cat/dist` on both sides of every artifact and in the release job's archive,
  because a publish task resolves `dist` against the package folder and `task-run` runs a package
  task with the package as its working directory,
  so a tree at the workspace root is a tree no task reads (Part 3,
  "The workflow");
- the sweep's report is uploaded from `package/ssg/aquati.cat/sweep-report`,
  which is where `test:sweep` writes it when `--dist` names a tree inside the package (Part 2 step 10,
  Part 3);
- every task the workflow calls is declared in `package/ssg/aquati.cat/task.ts`,
  because `task-run` loads a package's tasks from that file and from no `mise.toml`
  (`doc/decision/mise-free-ci.md`),
  which is what every one of this design's `mise run` examples has to read as (Part 2 step 10,
  Part 3);
- `publish:fastly` is one task running the publish,
  the promotion and the cleanup in that order,
  and no `publish:fastly:clean` exists,
  because the publisher's own help forbids a cleanup beside a publish
  and both then sit in one job under the workflow's one concurrency group (Part 3,
  "The workflow",
  `fastly`);
- the control over all of it is `package/ssg/aquati.cat/publish/site-publish-workflow-task-invocations.unit.test.ts`,
  which reads the workflow,
  holds each call to the options the called task refuses to run without,
  and holds each artifact path to the tree or folder the task itself reads (Part 3).

## Corrections from the round that gave the workflow its tools

Folded into the text they override on 2026-12-03,
by a Pi run on DeepSeek in the worktree `.claude/worktrees/ssg-aquati-cat-site-publish-ci-gets-its-tools-2026-12-03`.
The workflow's first dry run (run 47149361226) stopped in the `build` job at "Build the site":
`build:postprocess` starts `pagefind`,
a developer machine gets that program from the repository toolchain,
and the job's only setup was `./.github/actions/task-cli-setup`,
which installs Node,
pnpm and `task-run`
and no locked program,
so Node answered `spawn pagefind ENOENT`.
The `sweep` job would have met the same gap,
because `test:caddy-block` and `test:sweep` start `caddy` and `agent-browser`.
So every job of the workflow that runs a task now installs the programs that task starts,
at the versions `chromapm.lock.json` records,
with `./.github/actions/repo-tools-setup` after the Node setup:
`pagefind` in `build`,
and `caddy` with `agent-browser` in `sweep`.

That action gained two routes:

- an archive row whose program sits at the archive root,
  which is how `caddy` publishes it (`LICENSE`,
  `README.md` and `caddy` at the top of the tarball,
  measured on `caddy_2.11.9_linux_amd64.tar.gz`,
  whose SHA-256 is the one the lock records),
  so `unpack` finds the member wherever it stands and strips the folders above it;
- an npm route,
  for a row that holds a version and no archive (`npm:pagefind`,
  `npm:agent-browser`),
  which installs the package with `npm install --global --prefix <this step's own folder>` at the lock's version,
  runs the program to prove it starts,
  and then runs what the tool needs beyond its package:
  for `agent-browser` that is `agent-browser install --with-deps`,
  which fetches the Chrome for Testing the tool drives
  (its own README,
  "Install").

`npm:agent-browser` joined `toolchain.plan.jsonc` at `@latest`,
so the lock records 0.45.0
and the daily update owns the move;
the lock's diff is that row and the digest.
`repo-tools-setup-lock-rows.ts` holds the two row readers both installer routes use.

Controls:
the new cases in `package/monorepo-task/core-exec/src/repo-tools-setup.unit.test.ts`,
one per route and one per refusal,
and the suite "the programs the workflow's jobs install" in
`package/ssg/aquati.cat/publish/site-publish-workflow-task-invocations.unit.test.ts`,
which reads the programs each called task starts from the task's own module,
holds each to an earlier install step of the same job,
and reddens on the workflow as it stood before this round.
No workflow was dispatched and no live call was made.

## Corrections from the first publish's `aws` job

Recorded at 2026-12-04T07:59:37-05:00.
The first publish (run 47337251580,
commit `e3b3f06f85`) passed `version`,
`build`,
`sweep`,
`release` and `wait-origin`,
and the origin served build `2026.12.04.124636-e3b3f06f8575`.
Its `aws` job then failed at "Assume the site role through GitHub OIDC",
twelve times:
`Could not assume role with OIDC: Not authorized to perform sts:AssumeRoleWithWebIdentity`.
The repository has GitHub's immutable subject on
(`gh api repos/Aquaticats/Monochromatic/actions/oidc/customization/sub` answers
`{"use_default":true,"use_immutable_subject":true,"sub_claim_prefix":"repo:Aquaticats@343218767/Monochromatic@710240121"}`),
so the token's subject is `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main`,
and the role's trust named `repo:Aquaticats/Monochromatic:ref:refs/heads/main`.
This repository met the same rewrite on 2026-10-21 for pnpr
(`doc/troubleshooting/pnpr-oidc-github-actions-subject-claim.md`).
The trust policy now names the minted subject,
with `job_workflow_ref` and `aud` unchanged
(AWS lists `token.actions.githubusercontent.com:job_workflow_ref` among its GitHub condition keys),
and the failed jobs were re-run on the same run.
No run proved the assume from a GitHub runner before this one:
runbook step 8's throwaway role was never made
(decisions file:
"the session held the owner's sessions instead"),
so the throwaway publishes ran on the owner's own session and never presented the token.

## Corrections from the owner's Ubuntu 24.04 server

Folded into the runbook and the server files at 2026-12-04T07:18:55-05:00,
after the owner reported that the server runs Ubuntu 24.04
and that `command -v systemd-sysupdate` prints nothing.
Measured the same morning in `ubuntu:24.04` containers holding Ubuntu's `systemd 255 (255.4-1ubuntu8.19)`,
against this repository's own transfer file,
signing key and `signature-check/` files
(record:
`doc/troubleshooting/systemd-sysupdate-255-on-ubuntu-24-04-reads-only-conf-files.md`):

- The binary is `/usr/lib/systemd/systemd-sysupdate`,
  from the `systemd` package,
  and not on `PATH`,
  so an empty `command -v` is expected there.
- `systemd-pull`,
  which `systemd-sysupdate` runs for every download,
  comes in the separate package `systemd-container`,
  so the runbook installs that package.
- systemd 255 reads only `.conf` files from `sysupdate.d`;
  as `70-aquati.cat.transfer` the file answers `No transfer definitions found.`
  Later releases read `.transfer` files first and fall back to `.conf` when there are none,
  so the file is now `70-aquati.cat.conf`.
  The section "The server's `.transfer` file,
  in full" keeps its old name with a note.
- systemd 255 has no `--offline` (`unrecognized option '--offline'`) and its `list` always fetches,
  so the check before the first release is `list`,
  and it expects the 404 for `SHA256SUMS`.
- At the first publish the owner starts the service once by hand after enabling the timer,
  so the release installs at once instead of at the timer's first tick.

What passed on systemd 255,
each with a control that failed:

- the real transfer file,
  as `.conf`,
  was read and reached GitHub,
  answering the 404 for `SHA256SUMS` because no release exists
  (as `.transfer`:
  `No transfer definitions found.`);
- the real key,
  as a binary keyring at `/etc/systemd/import-pubring.gpg`,
  verified this repository's `signature-check/` files through `systemd-sysupdate`
  (an armored keyring:
  `DOWNLOAD INVALID: Signature verification failed.`);
- a full `update` of a tar built the way the release job builds it and signed by a throwaway key
  installed `aquati.cat_<version>` with modes 755 and 644,
  moved `current` off the seed,
  and read back as `nobody`
  (a newer build signed by another key:
  refused,
  and `current` did not move).

## Corrections from the images the first publish served

Recorded 2026-12-04T08:50:00-05:00.
The first publish served every raster image as its Git LFS pointer,
because the build job's checkout did not fetch LFS objects and no check read an image's bytes
(record:
`doc/troubleshooting/actions-checkout-leaves-git-lfs-pointers-and-a-site-build-ships-them.md`).
Part 3's build job gains a step after the checkout that runs `git lfs pull` for this package alone,
and the build refuses a pointer among the files it copies (`src/build/refuse-git-lfs-pointer-files.ts`).
Step 13's sweep gains a fifth measurement beside the failure list this document gave it
(console errors,
overflow,
contrast and failed internal requests):
an image that does not decode is a fatal finding,
and the control plants one.
The survey measured broken images on a workstation build,
where LFS files were present,
and the port of its probe into `sweep/` left that measurement out.

## How to read this document

- **A fact with a path and a line** was read in this worktree at the commit this design is written on.
- **A fact with a command** is the output of that command,
  run by this run or by the record named.
- **A fact with a documentation page** rests on the page,
  quoted where the wording decides.
- **"Not checked"** means nobody has run it;
  the sentence says who must,
  and how.
- **A decision marker** `D5`,
  `D8` and so on names the round of the decisions file a requirement comes from,
  and "adopted" names one of that file's lists of choices taken without a question.

The work happens in five parts,
in this order:

1.  What visitors get.
2.  What changes in the code and the repository,
    in the order it must happen.
3.  The publish,
    end to end.
4.  The owner's runbook.
5.  What is not known yet,
    and who finds it out.

## Part 1: what visitors get

### The site is published at all, after about seven months

The live homepage answered with `Last-Modified: Tue, 12 May 2026 18:15:37 GMT`
(`curl --include https://aquati.cat/`,
recorded in the decisions file,
"Facts measured on 2026-12-02"),
and the live pages lack what `main` has.
Publishing replaces a site built from a May 2026 tree with one built from this update's tree.
Everything below is what that changes for a reader.

### Content

**The about page is rewritten for a graduate who is looking for work** (`D2`,
`D7`).
`src/content/en/about.mdx` today calls the owner an Interactive Media Design student,
dates the program 2023 to 2026 and says the owner is looking for opportunities
(read at `package/ssg/aquati.cat/src/content/en/about.mdx`,
section "Professional introduction").
The new text says the owner graduated in April 2026 and is looking for work,
and follows the resume the owner supplied (`D7`,
"the resume and CV",
below):

- the headline "Front-End Developer · UI/UX Designer · TypeScript,
  Rust,
  AI Coding-Agent Tooling";
- "Mandarin Chinese (Fluent)" where the page says "(Native)" (`src/content/en/about.mdx`,
  section "Languages");
- the Dean's Honours List of 2024 Fall stays the only honour shown (`D3`);
- the Frontend Masters line and its 27 courses go (`D7`,
  "no Frontend Masters line");
- the college is named only as an Ontario college,
  in English and Catalan (`D7`),
  in all eight content files that name it today:
  `about`,
  `portfolio-website`,
  `portfolio-done` and `portfolio-morph-apply`,
  each in `en` and `ca`
  (measured by `rg --files-with-matches -i college src/content`,
  eight files),
  with a control that searches `dist/` and both PDFs' text for the name and finds nothing
  (Part 2 step 9;
  second gate read,
  A2);
- work since April is mentioned inside the existing pages,
  with no new page (`D3`),
  and the items to mention are round four's (`D4`):
  the music player (`package/music-player`),
  the typeface (`package/typeface/aquaticat`),
  the Figma to Penpot converter (`package/figma/to-penpot` with `package/figma/kiwi`),
  the self-hosting and CDN setup (the Hetzner server with Coolify and Caddy,
  the npm registry at `pnpr.c.aquati.cat`,
  the CloudFront and Fastly mirrors),
  the agent tooling (the Claude Code,
  Pi and Codex plugins and the subagent driver),
  and the Git policy wrapper,
  described as work in progress because its README calls it unfinished (`D4`).
- the client website work is listed on the about page,
  the resume and contact page and in both PDFs,
  with no portfolio page of its own (`D7`,
  reversing `D4`);
- the pages keep presenting the owner as a UI/UX designer and developer (`D4`).

**The resume and contact page is rewritten** (`D7`).
`src/content/en/resume-contact.mdx` today links only `/resume-no-pii.pdf`,
points at `github.com/Aquaticat` and lists Frontend Masters.
It gains both documents and loses the course list:

- `resume-aquaticat.pdf` is published at the old URL `/resume-no-pii.pdf`;
- `cv-aquaticat.pdf` is published at `/cv-no-pii.pdf`;
- the page links both,
  and the GitHub links point at `github.com/Aquaticats/Monochromatic`
  (the old name is recorded as stale in the decisions file,
  "Stated without a question");
- the hashed name the live page links today,
  `/resume-no-pii.1b9eea04ad.pdf`,
  is not written by the build once `.pdf` stops being fingerprinted,
  so it answers the site's not-found page with status 404 after the publish,
  and no redirect is written for it (final round of the decisions file;
  measured 2026-12-03:
  the live resume page links that hashed name,
  and `/resume-no-pii.pdf` answers 404 there today).

**The portfolio pages are refreshed** (`D2`,
`D3`):
`portfolio-website`,
`portfolio-morph-apply`,
`portfolio-monochromatic` and `portfolio-done` gain the work since April inside their existing text,
and every place the site lists work names the client engagement,
which today appears nowhere (`D7`).
The four stale `github.com/Aquaticat/Monochromatic` links are repaired with them:
`portfolio-monochromatic` and `portfolio-website`,
in `en` and `ca`
(measured by `rg --files-with-matches 'github\.com/Aquaticat/' src/content`,
four files;
second gate read,
A4).

**The two PDFs replace and join `public/resume-no-pii.pdf`.**
The owner supplied `resume-aquaticat.pdf` (one page) and `cv-aquaticat.pdf` (six pages),
from a folder on the owner's machine,
both made with Typst 0.15.1 and dated 2026-12-01 (`D7`).
`public/resume-no-pii.pdf` on disk was last modified 2026-04-16 (decisions file,
measured facts),
so the new resume lands at that path over the old file.
Both PDFs keep their plain names.
Today a static asset in `public/` is fingerprinted and every reference to it is rewritten
(`README.md`,
"Asset fingerprinting"),
so the page's link would become `/resume-no-pii.<hash>.pdf` and the old URL would stop resolving.
The decision is that the resume stays at the old URL,
so `.pdf` joins the suffix exclusions in `src/build/postprocess-excludes.ts:15-25`,
and both documents are served under a stable name.
The cost is that they fall in the `no-cache` class like any other unhashed file,
which means a browser revalidates them on each visit instead of pinning last year's resume.
That is the right trade for a document a recruiter opens from a search result.

**The public to-do page is removed** (`D2`),
in English and Catalan,
and so are its tag pages `/en/tag/todo` and `/ca/tag/todo`.
`src/content/en/todo.mdx` and `src/content/ca/todo.mdx` are deleted;
the `meta` tag stays because `src/content/en/design-file.mdx` also carries it
(measured by the gate read,
finding L15).
`/en/todo`,
`/ca/todo`,
`/zh/todo` and `/todo` then answer the site's not-found page,
because nothing writes a page for a slug the content no longer holds
(`src/build/pages.ts:126-152` writes one page per slug each language has),
so the origin's block answers the missing path through `handle_errors`
(second gate read,
A4:
the outcome stood and the reason did not).

**Catalan copies are translated in the same change** as every English page the update touches (`D2`),
and the Chinese copy of `mdx.mdx` is left alone because it is the only Chinese post.
The one page that exists in English only,
`guess-the-tagline`,
gets no Catalan copy
(measured:
the decisions file's "Catalan has 17 posts beside English's 18").

**The footer ticker and the tag names get Catalan and Chinese versions** (`D6`).
The ticker lines live in one English array,
`TICKER_QUOTES`,
in `src/component/site-footer.ts:40-61`,
and the whole footer's CSS derives from that array's length
(`QUOTE_COUNT`,
`src/component/site-footer.ts:66-68`,
and the delay rules at `:284-300`),
so the change is per-locale arrays and per-locale CSS,
not a lookup at render time.
Tags get translated display names while their URLs stay as they are (`D6`),
so `/en/tag/design` and `/ca/tag/design` keep one slug and two labels.

### Every defect a visitor can see is fixed

The list is the decisions file's "Adopted without a question",
each item measured by `package/ssg/aquati.cat/SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`
(the survey),
whose defect numbers D1 to D10 this document reuses.

- **The search box at 320px** covers the brand,
  ends 84px off the right edge and cuts result text (survey D1).
- **A post with no translation** shows a subjectless sentence ending in a raw slug (survey D2):
  `/zh/about` renders `<h1>无该语言的页面</h1><p>的语言选择 <a href="/about">about</a></p>`.
  It gets a whole sentence in its own language and links,
  by title,
  to the languages the post exists in.
  The 18 root-level chooser pages (`/about` and so on) get a heading and a `lang` that match their content
  instead of the raw slug and `lang="ca"` (survey D2,
  gate read finding 14;
  today `src/page/name.ts:48-56` writes the slug as the heading).
- **Quiz verdicts show right and wrong by colour alone**,
  red at 3.76:1 in the light scheme and green at 4.02:1 in the dark (survey D3,
  issues 1540,
  2586,
  2588).
  The held branch supplies theme tokens and a legal name for each verdict hue;
  the rest of the fix is a second visible channel,
  a word and an icon beside the colour.
- **Callout accents are indistinguishable** (issue 1540,
  survey D10,
  gate read finding 14).
  The held branch removes the per-type accent and leaves the icon and the label
  (`git diff main...fix/ssg-aquati-cat-ready-bugs -- package/ssg/aquati.cat/src/component/callout-alert.ts`).
- **A stray space after a full stop** in running text,
  new on main:
  "MagicBread.
  ca",
  "aquati.
  cat",
  `share. "` (survey D4),
  and 17 words broken as "in- dependent" on the MagicBread page,
  also live.
  The source lines are the cause:
  `src/content/en/magicbread.mdx:70-71` holds "we chose MagicBread" then "ca as the name.",
  and `src/content/en/link-vs-button-quiz.mdx:16-17` breaks after "share.".
- **Sideways overflow at 320px** on `/en/magicbread` and `/ca/magicbread` (a Figma URL with no break point)
  and on `/ca/web-resources` (the unbreakable Catalan compound "dissenyador/desenvolupador") (survey D5).
  At 320px a date must also stop breaking inside itself (survey D10).
- **Post card dates at 3.34:1** in the light scheme (survey D6).
- **Search**:
  the input renders in Arial instead of Inter,
  a query with no match shows nothing,
  result links end in `.html`,
  and a failed index load gives no feedback (survey D10,
  issue 3483).
- **The web manifest holds only icons** (issue 3494,
  survey D10),
  written by `src/build/favicon.ts` (its doc says it generates icon,
  PNG and manifest files).
- **A post card reads its title twice to a screen reader** (issue 2592,
  survey D10),
  because the overlay link's text equals the heading's.
- **The theme toggle forgets its setting** on every navigation (survey D7,
  `D6` round six):
  it comes back in `localStorage`,
  applied before the page paints.

### Triage, and the three things this update leaves out

Triage is one of the two behind-the-scenes work items,
and its bound is the owner's:
only the issues whose effect a visitor can see get fixed,
every other issue stays open and untouched,
and no commit names such an issue in a `Closes` line (`D1`;
`D2`,
second round).
So `Closes #N` belongs to a visible defect this update fixes and to nothing else.
86 open issues mention `aquati.cat` (decisions file,
measured on 2026-12-02),
most of them invisible to a visitor,
so most of them stay as they are;
a builder who finds a defect in one of those reports it and changes nothing
(consolidated-design read,
M5).

Three things the owner's answers keep out of this update,
restated here so that no step wanders into them
(consolidated-design read,
L9):

- **Translation repair is not mentioned** among the work the pages list (`D4`).
  The pages name the self-hosting setup,
  the agent tooling and the Git policy wrapper,
  and no translation work;
  the Catalan text this update writes is the new copy of the pages it changes,
  not a repair of the old one.
- **The generator is not generalized** into a publishable package (`D1`;
  `TODO.generalize-ssg.draft.md`).
  Every change in Part 2 serves this site,
  and none is a step toward a reusable one.
- **The certificate watch of issue 675 is not in scope** (`D2`,
  second round).
  The certificate moves in runbook step 18,
  and nothing watches it afterwards.

### The not-found page, on all four hostnames

A removed or missing page answers the site's own page with status 404,
not the empty body the live site answers today (survey,
measured;
`D2`,
adopted fixes).
That needs a page the build writes,
`dist/404.html`,
and three configurations to serve it:

- the origin's Caddy block,
  through `handle_errors`;
- the CloudFront distribution,
  through a custom error response;
- the Fastly service,
  through the static publisher's `notFoundPageFile`.

The split between "missing" and "forbidden" matters:
only a 404 maps to the not-found page,
so a genuine bucket or signing fault still surfaces as itself (cross-vendor read,
finding L4).

### The cache headers the README promises

`package/ssg/aquati.cat/README.md:297-302` promises two classes:
fingerprinted assets `public, max-age=31536000, immutable`,
HTML `no-cache`.
Measured on the live site,
no response carried `Cache-Control` at all,
on `/`,
`/en/about`,
`/en/about.html` and a fingerprinted stylesheet (proposal,
measured).
The repository's own file does not deliver it either:
`package/ssg/aquati.cat/Caddyfile:9-10` matches `@html path *.html`,
and Caddy orders that header route before the `try_files` rewrite
(`caddy adapt` on that file,
run by the cross-vendor read and again by this run),
so a clean URL is answered with no `Cache-Control` while `/en/about.html` gets `no-cache`
(measured in the cross-vendor read's `caddy-headers-and-404-probe.txt` and
`caddy-header-probe-clean-urls-second-pass.txt`,
in the keep folder named under "What this design could not check").

After this update a visitor gets three classes;
the first two hold on all four hostnames:

- a name holding a ten-hex fingerprint (`.ff45fb5dc8.`) gets the immutable header;
- every other served file gets `no-cache`,
  which covers HTML,
  search index,
  feeds,
  manifest and robots
  (gate read finding 10);
- an error response gets `no-store`,
  so a missing fingerprinted asset cannot be pinned for a year
  (cross-vendor read,
  finding M8:
  today `/missing.aaaaaaaaaa.css` answers 404 *with* the immutable header,
  measured in the same probe file).

The `no-store` class is the origin's alone:
the mirrors set headers per object,
and the manifest carries no such entry (Part 2 step 8),
so `publish:verify` asserts it on the origin only.
What each mirror sends for an error is unmeasured,
and the throwaway copies of runbook steps 9 and 10 are
where it is read (second gate read,
B9).

The mirrors carry the other two classes in their own metadata,
because they do not read the origin's headers:
S3 object metadata for CloudFront,
and the Compute app's own code for Fastly.

That second one was wrong in the earlier text of this document,
which said the classes came from "the publisher's configuration for Fastly".
They cannot:
the vetting measured the following under Fastly's local Compute server on this build.
A file its `server.staticItems` pattern matches is answered with `max-age=31536000`.
Its not-found page carries `no-store`.
Everything else is answered with no `Cache-Control` at all,
the HTML,
the feeds,
the search index and the manifest among them,
as the vetting record's section on what its configuration cannot express says.
None of the three classes this document promises is expressible there,
and neither is `public` or `immutable` on the class it does send,
so the app writes all three as Part 3 "The Fastly side" describes.

## Part 2: what changes in the code and the repository

The order matters:
each step's control assumes the steps before it.
Every command is a `mise run` task (`AGENTS.md` rule `CM3`),
and a new task is added to `package/ssg/aquati.cat/mise.toml` beside its siblings.

### 1. Land the held branch first

`fix/ssg-aquati-cat-ready-bugs` is ahead of `main` by `7c8530f8b6`,
`4b56a3a235`,
`af11e78eb7` and the merge `85348f9688` (`git log --oneline main..fix/ssg-aquati-cat-ready-bugs`).
It takes the quiz verdict colours from theme tokens (`--color-ok`,
`--color-err` in `src/style/tokens.ts`,
light `#15803d`/`#b91c1c`,
dark `#4ade80`/`#f87171`) and drops the callout's per-type accent (measured:
`git diff main...fix/ssg-aquati-cat-ready-bugs`).
The owner answered on 2026-11-10 that it "lands as it stands" (`README.md:305-314`).
It lands before anything else because the survey measured `main` without it,
so re-measuring contrast on `main` now would measure a tree that is about to change.

- Control:
  the branch's own test `src/component/quiz-verdict.unit.test.ts` passes on the merged tree,
  and the sweep of step 13 measures the verdict colours again.

### 2. Fix the line-wrapping rule, then the source lines it broke

**Which tool.**
The wrapping comes from `monochromatic-lint`'s Markdown rule `markdown/semantic-line-breaks`,
enabled at `error` in `monochromatic-lint.config.jsonc:258-260`,
whose fixer is the only thing in this repository that inserts a line break into prose
(`mise.toml:1239-1245` states that plain `--fix` adds nothing but a break and a continuation marker).
Its break points are `, . ; : ? !` (`package/linter/monochromatic-lint/src/markdown_break_points.rs:75-77`),
and `is_break_point` is what both the rule and the fragment-join check read.

**The defect.**
The rule breaks after a break point and the folded text then reads with a space,
so a break inside a token that carries a period splits it:
"MagicBread.ca" becomes "MagicBread." + break + "ca",
which renders as "MagicBread.
ca".
`src/content/en/magicbread.mdx:70-71` and `src/content/en/link-vs-button-quiz.mdx:16-17` hold that shape today.

**Where them from.**
Neither line comes from the commit the decisions file names.
`git show --stat 72c435aedf` prints one changed file,
`package/ssg/aquati.cat/README.md`,
and nothing else;
`git blame` puts `magicbread.mdx:70-71` in `f096c5f4a9` (2026-06-29 07:39 -04:00,
"Apply repository-wide documentation and lint updates")
and `link-vs-button-quiz.mdx:16-17` in `503a2ce20e` (2026-06-29 08:24 -04:00,
"docs(*):
restore accidentally emptied files").
So the rule and those two commits are the fix's subject,
not `72c435aedf` (see "Where this design disagrees",
item 1).

**The rule change.**
A break may only be inserted where the break point ends a written word,
so the character after the break point must be whitespace or a line end,
and the run before the break point must not be a token that continues past the period (a dotted name,
a domain,
a file name,
an abbreviation).
`ABBREVIATIONS` at `markdown_break_points.rs:23-27` is the existing precedent for excluding a shape.

- Control:
  `mise run //package/linter/monochromatic-lint:test` with new cases that assert `.ca`,
  `.cat`,
  `.com`,
  `aquati.cat` and `share."` survive,
  and that a sentence end still breaks.
  Then `mise run format:monochromatic-lint` over the two files and a diff that shows only the joins restored.
  The control must be shown able to fail first:
  revert the rule hunk,
  run the new case,
  see it red
  (`AGENTS.md` rule `GFP`).

**The source repair.**
Join the broken tokens in `magicbread.mdx` (English and Catalan),
`link-vs-button-quiz.mdx`,
`portfolio-monochromatic.mdx`,
`portfolio-done.mdx` and the README's own "github." + "com" (survey D4,
`README.md:93-95`).
Then rewrite the content of step 9,
so new prose is wrapped by the fixed rule and not by the old one.

### 3. The updated date counts content, with a skip list

Today every commit that touches a file bumps `updated` (`README.md:81-83`),
and the rule is implemented by one query,
`git log --follow --format=%aI -- <path>` (`src/lib/git-dates.ts:343-390`),
whose first line is the newest touching commit.

Three changes,
and the first decides the query's shape:

- **The query returns a hash with each date.**
  A list keyed by hash cannot filter a result set that holds dates alone,
  so the one query becomes `git log --follow --format='%H %aI' -- <path>`,
  and each line is split once on its first space into a hash and an ISO-8601 author date
  (`src/lib/git-dates.ts:365-388`;
  consolidated-design read,
  M9:
  with the date-only format the list is inert
  and its control still passes).
  `gitLogDates` returns the pairs newest-first.
- **A pure move is skipped by itself.**
  Git classifies a pure rename as `R100`,
  so restricting the query to added and modified paths drops it without a list.
  Not checked by a run:
  `git log --follow --format='%h %aI' --diff-filter=AM -- <path>` was run once by this design
  on `src/content/en/about.mdx` and printed 2026-06-29,
  2026-05-14,
  2026-05-10 and 2026-04-17,
  with no 2026-07-15,
  so the bulk rename `ece5b7553f` is already excluded by that flag set there.
  The control extends it to every content file.
- **A checked-in list names mechanical commits to skip as well** (`D7`):
  a new module `src/lib/updated-date-skips.ts` exporting full 40-hex hashes with a comment naming each,
  read by `getPostDates` beside the `--follow` query.
  The line-wrapping commit the decisions file names,
  `72c435aedf`,
  is harmless in the list because it touched no content file
  (measured above);
  `ece5b7553f` stays listed although `--diff-filter=AM` already drops it,
  because git reports a rename whose content also changed as `R<100` and drops that too,
  so the entry costs nothing and covers the case where the classification changes (second gate read,
  B11),
  and `f096c5f4a9` and `503a2ce20e` are listed because they are repository-wide rewrites.

The filter order is fixed and is what the control asserts:
`--diff-filter=AM` first (git's own drop of pure renames),
then any pair whose hash the list names is dropped,
then the newest pair left gives `updated` and the oldest gives `published`.
A listed hash is dropped wherever it sits,
so a listed commit newer than every content change leaves the next older unlisted date in place,
which is the case the control builds.

The list holds hashes alone,
and each one's comment names the commit it stands for,
so a reader can check an entry without running `git`.

The README's rule sentence changes with the code (`README.md:81-83`),
and the RSS feeds and card dates follow the same value (`src/template/pretty-date.ts`,
`src/lib/rss.ts`).

- Control:
  a unit test in `src/lib/git-dates.unit.test.ts` that builds a throwaway repository,
  creates a file,
  moves it,
  edits it,
  then rewraps it in one more commit whose hash the test writes into the skip list,
  so the newest touching commit is a listed one.
  It asserts `updated` is the edit's date and `published` the move's source date;
  then it removes that hash from the list and asserts the test fails,
  which is the proof the filter reads the hash and not the date (`AGENTS.md` rule `GFP`).

### 4. The not-found page

- `src/page/not-found.ts`:
  one page,
  the site's chrome,
  a heading and a short line,
  and a link home.
  Its text comes from two new labels.
- `src/i18n/labels-types.ts`,
  `src/i18n/en/index.ts`,
  `src/i18n/ca/index.ts`,
  `src/i18n/zh/index.ts`:
  `notFoundTitle` and `notFoundBody`,
  authored with the translation pass of step 9.
- `src/build/pages.ts`:
  one more `writePage` writing `404.html`
  (the file list at `src/build/pages.ts:100-170` is where the other four index pages are written).
- `src/build/postprocess-excludes.ts`:
  `404.html` is HTML,
  so it is not fingerprinted and needs no entry
  unless the page names an asset that is fingerprinted,
  which the rewrite pass covers (`src/build/postprocess.ts:288-322`).

- Control:
  `mise run //package/ssg/aquati.cat:build` writes `dist/404.html`;
  `mise run //package/ssg/aquati.cat:test:caddy-block` asserts a missing path answers 404 with that body;
  the workflow's check asserts the same on all four hostnames.

### 5. Search

- `src/component/site-search.ts`:
  the input takes the body font token instead of a user agent default,
  and at 320px the panel is bounded by the viewport (survey D1,
  D10).
- `src/client/search.ts`:
  strip the `.html` suffix from result URLs,
  render a "no results" line,
  and show a failure line when the index or a fragment cannot be fetched (survey D10,
  issue 3483).
- `src/i18n/*/index.ts`:
  `searchNoResults` and `searchFailed` labels.

- Control:
  `mise run //package/ssg/aquati.cat:test:unit` for the label table,
  and the step 13 sweep at 320px in both schemes with a blocked pagefind fragment (the survey's own positive control:
  a blocked font appeared in its failed-request list).

### 6. Contrast and a second channel

- `src/component/post-card.ts`:
  the date uses a text token that clears 4.5:1 in the light scheme
  (survey D6);
  the same token reaches the card's date rule in `src/style/tokens.ts`.
- `src/component/question-radio.ts` and `src/component/question-checkbox.ts`:
  beside the verdict colour,
  the option gains a word ("Correct" / "Not this one") from two new labels and an existing Material Symbols icon
  (`icon('check')`,
  `icon('close')`),
  so colour is not the only channel (`AGENTS.md` rule `CXD`;
  the survey's D3 is the finding).
  The held branch's tokens supply the hues;
  this step adds the channel.

- Control:
  re-run the sweep's contrast check and assert the verdict text clears 4.5:1 in both schemes,
  and read the rendered state through `agent-browser eval` for the two words and their icons
  (`AGENTS.md` rule `VB5`).

### 7. Smaller fixes, same pass

- `src/component/post-card.ts`:
  the overlay link's duplicate text gets `aria-hidden`,
  leaving the heading as the card's one accessible name (issue 2592).
- `src/build/favicon.ts`:
  the manifest gains `name`,
  `short_name`,
  `start_url`,
  `display`,
  `theme_color` and `background_color` beside `icons` (issue 3494).
- `src/page/post.ts`:
  the missing-translation page renders a full sentence
  and one link per language the post exists in,
  labelled by that language's own title (survey D2).
  It reads the titles it already receives as `availableInLangs`,
  extended to carry the pairs.
- `src/page/name.ts`:
  the chooser page's heading is the post's title in the first available language,
  and its `lang` is that language (survey D2,
  gate read finding 14).
- `src/component/site-footer.ts`:
  per-locale ticker arrays and per-locale animation CSS (Part 1,
  `D6`).
- `src/component/post-card.ts`,
  `src/page/tag.ts`:
  tag labels come from the locale's label table,
  URLs unchanged (`D6`).
- The prose link rule gains `overflow-wrap: anywhere` for a URL in body text,
  and the Catalan heading gets `hyphens: auto` with `lang="ca"` on the document,
  which is the survey's D5 cause (`dissenyador/desenvolupador`).
  Where the style lives:
  the prose rules in `src/style/global.ts`.
  A date at 320px stops breaking inside itself by making the date line a single non-breaking run
  (`src/template/pretty-date.ts` plus its rule).
- `src/component/theme-toggle.ts` and `src/template/head.ts`:
  an inline script in `<head>` reads `localStorage.getItem('theme')` and sets the root attribute before first paint;
  the checkbox writes the same key (`D6`).
  The site sets no cookies today,
  so this adds the first storage key,
  which the privacy note does not mention:
  recorded here as a content question for the owner (Part 5).

- Control:
  each item is asserted in the step 13 sweep,
  except the manifest,
  which is fetched
  (`curl --silent https://<name>/manifest.webmanifest | jq keys`) and the theme toggle,
  which is driven twice through `agent-browser` with a reload between (`AGENTS.md` rule `VB5`).

### 8. `dist/site-build.json`, the publish tasks and the Caddy block

**The build manifest.**
A new `src/build/publish-manifest.ts`,
writing `dist/site-build.json`:

```json
{
  "schemaVersion": 1,
  "build": "2026.12.03.041500-4f3a1b2c9d0e",
  "commit": "4f3a1b2c9d0e...",
  "builtAt": "2026-12-03T04:15:00Z",
  "files": {
    "index.html": {
      "sha256": "...", "bytes": 3445,
      "contentType": "text/html; charset=utf-8", "cacheControl": "no-cache"
    },
    "styles.ff45fb5dc8.css": {
      "sha256": "...", "bytes": 12478,
      "contentType": "text/css; charset=utf-8",
      "cacheControl": "public, max-age=31536000, immutable"
    }
  }
}
```

It is produced by one walk of `dist/` after `build:compress`,
and it lists what a visitor is served:
no `files` entry names a `.zst` companion,
because no visitor asks for one by name.
The companions travel as archive members so the origin's `precompressed` has something to serve,
and the archive's own digest covers them,
which is the one place their bytes are accounted for.
Three rules decide a served file's class.
The same module is the only place the manifest writes them,
and the Compute app writes the same three rules for the Fastly service,
because no build module reaches into the Wasm bundle,
and `test:fastly-serve` compares the two as Part 3 "The Fastly side" says.

- a name matching `\.[0-9a-f]{10}\.` is immutable;
- every other file is `no-cache`;
- an error response is `no-store`,
  which only a server configuration sets,
  so no manifest entry carries it.

`site-build.json` itself is `no-cache` and is written before the walk's digest of itself is taken,
so it lists every file but not itself (`files` holds no entry for `site-build.json`).
`builtAt` records when the walk ran and nothing compares it:
`build` is the one string the release,
the manifest and every check carry,
so no version is derived from a second clock (second gate read,
B11).

**New tasks** in `package/ssg/aquati.cat/mise.toml`:

- `publish:manifest -- --build <id>`:
  runs the manifest writer over `dist/`,
  stamping the one build id the workflow computed into `build`,
  so the manifest's id and the release's `VERSION` are the same string (consolidated-design read,
  H2).
- `publish:verify -- --build <id> [--base <url> ...] [--only-content]`:
  fetches `/site-build.json` from each base,
  compares the build id,
  then compares a fixed route sample (`/`,
  `/en`,
  `/en/about`,
  two tag pages,
  `/ca`,
  `/404.html` through a missing path),
  one fingerprinted asset,
  and the `Cache-Control` value of each class,
  printing one line per assertion and failing on any,
  with `no-store` asserted on the origin alone because the mirrors set headers per object
  (second gate read,
  B9).
  It compares decoded bodies,
  never transferred bytes,
  because the three edges encode differently
  (proposal,
  measured:
  `zstd`,
  identity and `br` for one stylesheet).
  `--only-content` makes no network request and asserts the content tree alone,
  which is the English/Catalan sibling rule of step 9's control (consolidated-design read,
  L1).
- `test:caddy-block`:
  runs `caddy` from the toolchain lock (v2.11.9,
  `toolchain.lock.json:347-371`) over a throwaway `dist/`,
  the way `dev:serve` runs it (`mise.toml:57-60`),
  and asserts the six request classes of Part 1.
  This package has no `Containerfile`,
  so there is no build container to run it in;
  the task runs the tool on the machine or the runner that calls it (consolidated-design read,
  M7).
  A wrapper `Caddyfile` of the task's own is what lets a runner serve the block at all,
  because the block names `aquati.cat`,
  gets automatic HTTPS,
  and roots itself at `/srv/aquati.cat/releases/current`
  (second gate read,
  B10):
  the wrapper's global block turns `auto_https` off,
  sets one HTTP port on `127.0.0.1` and `admin off`,
  and its site block imports the checked-in file,
  so the shipped lines are served unchanged and only the transport,
  the address and the root come from the wrapper.
  The throwaway tree is placed at the block's own root path inside a mount namespace or a container
  (`podman run` with `--cpus`,
  `--memory` and `--pids-limit`,
  as `AGENTS.md` rule `HXR` asks),
  which keeps the block byte-identical to what the owner pastes.
  The requests carry `Host: aquati.cat`,
  and the task prints the port it chose and stops the server when it ends.
  Whether the runner has `podman` is **not checked**;
  a runner without it fails the task loudly rather than testing a rewritten block.

**The Caddy block,
in full.**
It lives at `package/ssg/aquati.cat/caddy-site-block/Caddyfile`,
with a stand-in beside it so `caddy adapt` resolves the import;
the real snippet exists only in the server's private file (cross-vendor read,
finding M7).
Only the block is pasted on the server,
and the stand-in is for the test.

The stand-in's name and shape are load bearing (consolidated-design read,
M4,
measured on v2.11.9):
`import tls13` finds a file named exactly `tls13` and nothing else,
so `tls13.caddy` answers `File to import not found: tls13`.
Its content is a body fragment,
not a declaration,
because `(tls13) { }` inside the imported file answers `unrecognized directive: (tls13)`,
and the fragment has to be written on more than one line,
because a one-line
`tls { protocols tls1.3 }` answers `Unexpected next token after '{' on same line` (this run's own `caddy adapt`).
So the stand-in is `package/ssg/aquati.cat/caddy-site-block/tls13` and holds three lines:
`tls {`,
`protocols tls1.3`,
`}`.
With that file in place the checked-in block adapts and carries the protocol list into
`tls_connection_policies` (this run's `caddy adapt` on the block plus the stand-in,
exit 0:
`"tls_connection_policies":[{"match":{"sni":["aquati.cat"]},"protocol_min":"tls1.3"},{}]`).

```caddyfile
# package/ssg/aquati.cat/caddy-site-block/Caddyfile
# The site block the server must hold. Paste only this file's content, not the stand-in beside it.
aquati.cat {
	log
	import tls13

	root * /srv/aquati.cat/releases/current
	try_files {path} {path}.html {path}/index.html

	# Written order is load bearing: an unfiltered header route sorts after a
	# matcher-bearing one, so without route the immutable value loses to no-cache.
	route {
		header Cache-Control "no-cache"
		@hashed path_regexp \.[0-9a-f]{10}\.
		header @hashed Cache-Control "public, max-age=31536000, immutable"
		file_server {
			precompressed
		}
	}

	handle_errors {
		header Cache-Control "no-store"
		rewrite * /404.html
		file_server
	}
}
```

How it works,
clause by clause:

- `root` is a symlink `systemd-sysupdate` moves at the end of each update,
  and `try_files` keeps clean URLs working for flat `.html` files and for the four `index.html` pages;
- `precompressed` (block form) serves the `.zst`,
  `br` and `gzip` companions,
  defaulting to `br`,
  `zstd` and `gzip` (cross-vendor read,
  measured with `caddy adapt`;
  this run's own `caddy adapt` of the block printed the same three names);
- `route` holds the header order,
  because an unfiltered `header` route is adapted *after* a matcher-bearing one
  (measured by this run's `caddy adapt` of the same block:
  the `@hashed` header route printed before the unfiltered `no-cache` route),
  and the unbroken order is what makes the fingerprinted class win;
- `handle_errors` runs after the main route,
  so its `no-store` replaces a class value an error inherited,
  which is the fix for the year-long 404 measured on the repository's current file.

The header ordering and the `no-store` override are **measured in a response**.
The consolidated-design read served this block from a throwaway `dist/` on loopback with Caddy 2.11.9
and read every class of Part 1 back (`keep/caddy-response-probe-new-block.txt`,
whose README names the port
and how the throwaway tree was made):
`/`,
`/en`,
`/en/`,
`/en/about` and `/en/about.html` answer `no-cache`,
`/styles.ff45fb5dc8.css` answers `public, max-age=31536000, immutable`,
and `/en/no-such-page` and `/missing.aaaaaaaaaa.css` both answer 404 with the not-found body and `no-store`.
`route` is load bearing rather than decorative:
without it the fingerprinted asset is demoted to `no-cache`,
measured against the same tree (`keep/caddy-response-probe-without-route.txt`).
It also reproduces today's file exactly (`keep/caddy-response-probe-todays-block.txt`):
a clean URL with no `Cache-Control`,
`.html` as `no-cache`,
a fingerprinted asset as `immutable`,
a missing fingerprinted asset as 404 **with** `immutable`,
and a missing page as an empty 404.
`test:caddy-block` remains the control that keeps this true in this repository,
and it must still be shown red on the current block before the new one is pasted.
The probe files expire a day after their last change;
the committed test is what lasts.

The repository's development `Caddyfile` (`package/ssg/aquati.cat/Caddyfile`,
11 lines today) is replaced by the same route shape with `root * dist`,
so the dev server stops promising what it does not deliver.

### 9. The content pass

Order inside this step,
because each depends on the one before:

1.  the two PDFs into `public/` (the old resume over `public/resume-no-pii.pdf`,
    the CV at `public/cv-no-pii.pdf`);
2.  `src/content/en/about.mdx` and `src/content/ca/about.mdx`;
3.  `src/content/en/resume-contact.mdx` and its Catalan copy;
4.  the four portfolio pages,
    English and Catalan;
5.  deletion of `src/content/en/todo.mdx` and `src/content/ca/todo.mdx`;
6.  the Catalan copies of every English page changed above,
    in the same commit;
7.  the ticker and tag translations of `D6`,
    which are code (Part 2,
    step 7) with their text.

- Control:
  `mise run //package/ssg/aquati.cat:build` and then the check that every changed English page has a
  Catalan sibling with the same slug:
  a one-line assertion in `publish:verify --only-content`
  (a `find` over `src/content/en/*.mdx` against `src/content/ca/`),
  which is the same rule the site's own pages obey.
- Control for the withheld college name:
  a search of `dist/` for the name,
  and the same search over the text of both PDFs,
  prints no line,
  so a file the edit missed fails the step (second gate read,
  A2).
  The two searches run over `dist/` and the two files under `public/`,
  and the search pattern is kept out of the committed log,
  so no commit writes the name this step withholds.

### 10. The publish tooling, the workflow, the two mirrors

Code,
in this order:

1.  `.github/workflows/site-publish.yml` (Part 3,
    "The workflow");
2.  `package/ssg/aquati.cat/publish/` holding the uploader for both mirrors beside the S3 metadata writer,
    and the Fastly publisher call and the Fastly cleanup call,
    as TypeScript run through `mise` tasks (a program,
    not a credential;
    cross-vendor read,
    finding M4,
    applied to our side of the publish);
3.  the CloudFront function:
    its template `package/ssg/aquati.cat/cloudfront/clean-url-rewrite.template.js`,
    the rendered `clean-url-rewrite.js`,
    the task that renders it (`publish:cloudfront-function`),
    the test that compares the render with the content's languages (`test:cloudfront-function`),
    and the distribution change written into `cloudfront/README.md`;
4.  the sweep driver under `package/ssg/aquati.cat/sweep/`,
    with its `test:sweep` task (below);
5.  the Fastly Compute app under `package/ssg/aquati.cat/fastly-serve/`,
    whose `package.json` pins the three versions of step 11 exactly,
    whose `publish-content.config.js` holds the publish and server settings,
    whose `static-publish.rc.js` names the KV Store and the `live` collection,
    and whose `src/index.js` carries the header classes,
    with a `test:fastly-serve` task beside them that serves a build locally and reads every class back.

**The sweep driver,
and why it is committed (consolidated-design read,
M6).**
Steps 1 and 13 and the workflow's `sweep` job all lean on "the sweep driver",
and nothing in the design wrote,
named or owned it:
the survey's own drivers live only in that survey's scratch folder
(`keep/driver-scripts/sweep2.ts` and `page-metrics.ts`),
which expires a day after its last change.
So the driver is committed here,
rewritten from the survey's,
as two files:
`sweep.ts` drives `agent-browser` over a page list at one width and one colour scheme and appends one JSON line
per page,
and `page-metrics.ts` is the in-page probe it evaluates
(overflow and the elements that cause it,
console errors,
failed requests,
the computed colour of each token in use beside its background,
and duplicate accessible names).
The task is `test:sweep -- --dist <dir>`:
it serves `dist/` with the same Caddy invocation `test:caddy-block` uses,
drives the loads,
and writes a report.
The 480 is 120 pages at two widths (320px and 1280px) in two colour schemes,
which is the survey's own shape (survey,
its first measured line:
"All 120 pages at 320px and 1280px wide,
in light and dark (480 loads)").

- Control for the driver:
  `test:sweep` is shown red on a planted defect before it is trusted on a real build,
  with two plants it must catch:
  a fixed-width box that overflows at 320px and a date given a colour below 4.5:1.
  Those are the survey's two positive controls in their cheapest form,
  and a null result from a probe shown unable to fail counts as nothing (`AGENTS.md` rule `QPC`).

- Control:
  a dispatch with `dry-run` true builds,
  sweeps and writes nothing;
  the end-to-end control is the owner's four-name `publish:verify` of runbook step 19,
  not the publish job's own `verify`,
  because that job fails on the three mirror names until runbook steps 17 and 18 move their live pointers (Part 3,
  "The order of a publish").

### 11. Technology vetting for the Fastly static publisher

The sixth round's adopted list requires it before anything is built on it (`D6`),
and the record of it exists.
`.agents/skills/choosing-technology/SKILL.md` is the skill it was done under,
the work happened before this design pass,
and the record is `package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`.
That record is unapproved and not final,
because only the owner closes a vetting,
so what follows is its recommendation and not an adoption.

It recommends the publisher,
at `@fastly/compute-js-static-publish` 8.1.1 with `@fastly/js-compute` 4.4.2 and `@fastly/cli` 17.2.0,
with seven conditions.
Every hard gate it set passed,
and it loses on two measured criteria,
of which the first is the cache policy this document had wrongly expected from configuration alone (Part 1),
and of which the second is how much of the publisher there is to read (its criterion on human-auditability).
Five of its conditions are this design's and are written where they belong in Part 3 and the runbook:
the three versions pinned exactly,
the `.zst` exclusion,
the cleanup,
the deploy and store binding before the first publish,
and the token passed as `FASTLY_API_TOKEN` rather than as `--fastly-api-token`.
The other two belong to the publish task and to the runbook,
and they are named here so that neither of them goes missing quietly:
a `contentTypes` entry for `.webmanifest` beside a decision on the `.mdx` policy,
and the purge permission with its silent failure written into the runbook.

- If the owner does not adopt it,
  the question returns to the owner with the VCL plus Object Storage route and its price,
  because that storage is an add-on (the proposal's section on what Fastly permits and charges).
  The design does not silently fall back,
  as the cross-vendor read's finding L5 asks.
- Control:
  `package/ssg/aquati.cat/fastly-serve/package.json` pins exactly the three versions the record names,
  and `test:fastly-serve` is the control for what the record measured on this build,
  as Part 3 "The Fastly side" says.

### 12. The throwaway publishes, run by an agent

Before any live switch,
an agent runs the three publish tasks against throwaway resources,
which is the seventh round's decision (agents get short-lived access limited to throwaway AWS and Fastly resources,
and the owner makes every live switch):

- `mise run //package/ssg/aquati.cat:publish:aws -- --build <id> --bucket <test bucket> --region <test region>`
  against the throwaway bucket behind the throwaway distribution's OAC,
  so the per-file metadata,
  the prune and the rollback copy are exercised on real S3;
- `mise run //package/ssg/aquati.cat:publish:fastly -- --build <id> --service <throwaway service>` against the
  throwaway Compute service,
  publishing into its `live` collection and then running its cleanup,
  which needs that service deployed with its KV Store bound first (runbook step 8);
- `mise run //package/ssg/aquati.cat:publish:verify -- --build <id> --base https://<throwaway domain>`
  and `--base https://<throwaway service domain>`,
  which is where each mirror's class and error headers are read,
  and where the S3 `Host` question of Part 5 item 3 is answered.
  The Fastly name is also the first place the app's three classes are read on a real service,
  because the vetting measured them under Fastly's local Compute server and nowhere else.

The two overrides are what make a throwaway run possible:
without them the tasks read `vars.AWS_SITE_BUCKET` and `vars.AWS_SITE_REGION` and the live service,
so a test run would write the bucket and collection a visitor is served (second gate read,
A1's demand that the tests run against throwaway resources).

The owner issues that access and revokes it (runbook steps 8 and 12),
and no live name is touched.

- Control:
  every `publish:verify` assertion passes on both throwaway names,
  and a second upload of a different
  build leaves no key the newer manifest does not name while `site-build.json` still answers,
  which is the prune's own control (second gate read,
  A1 and B7).

### 13. The sweep on the artifact that will ship

The survey measured a build of `main` on this workstation at `906984403c`;
the publish builds on a runner instead,
because that keeps every publishing credential in GitHub,
where the owner can scope and revoke it.
So the 480-load sweep runs again on the workflow's own artifact,
before any live switch.
It serves the artifact's own `dist/`,
not "the release tar":
`sweep` runs before `release`,
and `release` is the job that makes the tar (consolidated-design read,
L6).

- Control:
  the sweep report's numbers are re-read against the fixed defect list:
  D1 to D9 clear,
  every off-site link in `dist/` fetched with its status printed,
  and the two positive controls the survey used (a blocked font,
  an injected low-contrast element) repeated,
  because a null result counts only from a probe proven able to show one (`AGENTS.md` rule `QPC`).
  The off-site count is 40 distinct links,
  taken from the consolidated-design read's
  `keep/external-links-in-dist-2026-12-03.txt` (161 distinct hrefs in `dist/`,
  the site's four hostnames removed),
  not the survey's site-wide 42:
  re-scoping a site-wide count to "the changed pages" without recounting
  states a number nobody measured (consolidated-design read,
  L3).

## Part 3: the publish, end to end

### The shape, in one paragraph

A person dispatches one workflow on `main`.
It builds the site once,
sweeps it,
then creates one release in the builds repository holding a tar of the whole `dist/`,
a `SHA256SUMS` naming that tar and its GPG signature.
A timer on the Hetzner server runs `systemd-sysupdate`,
which reads the release through `releases/latest/download`,
verifies the signature and the digests,
unpacks into a version directory
and moves a `current` symlink that Caddy serves.
Once the origin answers the new build id,
the workflow writes the two mirrors' own copies:
S3 behind CloudFront,
and Fastly's KV Store behind its Compute service.
Last,
one job asks all four hostnames which build they serve and fails loudly on any difference.

### The workflow

File:
`.github/workflows/site-publish.yml`.
It runs on GitHub's hosted runners in `Aquaticats/Monochromatic`:
nothing of the publish runs on the owner's machine,
and nothing runs on the server beyond the timer.
Amended 2026-12-05:
the owner chose a release webhook,
so once `HANDOVER.origin-webhook-setup.md` is run,
Ubuntu's `webhook` program also runs on the server,
listening on loopback behind Caddy.
Trigger:
`workflow_dispatch` only,
never a push (`D5`).
A push to `main` publishes nothing,
which is why the live site is seven months old.

```yaml
name: site-publish
on:
  workflow_dispatch:
    inputs:
      commit:
        description: 'Full commit hash to publish (must be on main)'
        required: true
        type: string
      dry-run:
        description: 'Build and sweep only, no release, no mirror write'
        type: boolean
        default: true
permissions: {}
concurrency:
  group: site-publish
  cancel-in-progress: false
```

`permissions: {}` at the top and per job below,
following `.github/workflows/ide-release.yml:50` and its per-job blocks at `:62-63` and `:618-621`.

Each job,
its runner,
its permissions and what it holds:

- `version`:
  `ubuntu-latest`,
  `contents: read`,
  no secret.
- `build`:
  `ubuntu-latest`,
  `contents: read`,
  no secret.
- `sweep`:
  `ubuntu-latest` in the repository's Playwright image,
  `contents: read`,
  no secret.
- `release`:
  `ubuntu-latest`,
  `contents: read` on this repository,
  and the secrets `SITE_BUILDS_TOKEN` (write on the builds repository only),
  `SITE_BUILDS_GPG_KEY` and `SITE_BUILDS_GPG_PASSPHRASE`.
- `wait-origin`:
  `ubuntu-latest`,
  `contents: read`,
  no secret.
- `aws`:
  `ubuntu-latest`,
  `contents: read` and `id-token: write`,
  and no stored key:
  it assumes `vars.AWS_SITE_ROLE_ARN` through the OIDC token,
  in `vars.AWS_SITE_REGION`.
- `fastly`:
  `ubuntu-latest`,
  `contents: read`,
  and the secret `FASTLY_API_TOKEN`.
- `verify`:
  `ubuntu-latest`,
  `contents: read`,
  no secret.

One job writes to any repository from a token stored in this one:
`release`.
Its `contents: read` on this repository is deliberate,
because the release it creates belongs to another one.

The `needs:` chain is `version` → `build` → `sweep` → `release` → `wait-origin` → `aws` → `fastly` → `verify`,
so each job starts only after the one before it finished,
and nothing downstream can publish anything until `release` has finished.
Every job names `version` in its own `needs` beside its predecessor,
as `needs: [version, build]` and so on,
because the `needs` context holds the outputs of a job's direct dependencies and not those of a dependency's
dependency (second gate read,
B6;
GitHub's contexts page).

Amended 2026-12-06T09:19:45-05:00,
the owner's answers "Merge them (Recommended)" and "Fold it in (Recommended)":
`version`,
`build` and `sweep` are one job,
`build`,
and `wait-origin` is a step of `verify`.
The jobs now run `build`,
then `release`,
then `aws` and `fastly` side by side,
then `verify`,
which needs `build`,
`release`,
`aws` and `fastly`.
`release`,
`aws` and `fastly` stay apart because each holds its own credential
(the owner,
the same day:
"Neither now").
The job list and the chain in this section are the design as it stood before;
the decisions file holds the measurements
(`TODO.site-update-decisions-and-open-questions.md`,
"Faster publishes by merging jobs").
Each job after `sweep` carries `if: ${{ ! inputs.dry-run }}` on its own job block,
so a dry run builds and sweeps
and stops before `release`,
which is the condition a dry run lacked (second gate read,
B11).

Only one job carries `environment: site-publish`,
and it is `release` (consolidated-design read,
M8).
That environment holds the required reviewer,
so one approval gates the publish;
no decision records the environment as its gate,
which is why the second gate read lists it as a choice open to veto,
and this document names it here rather than in the decisions list.
Approval is per job and a job can be selected only while it is pending,
and these jobs run one after another,
so an environment on all five would prompt up to five times
and would start `wait-origin`'s 20-minute clock only after its own approval.
`release` is the right single gate because it is the origin's commit point:
nothing after it can start until it finishes.
So `wait-origin`,
`aws`,
`fastly` and `verify` carry no environment and need no approval of their own.
GitHub lets an approver approve their own run unless the environment enables "Prevent self-review"
(its "Deployments and environments" page,
read by the consolidated-design read,
which also closed Part 5's question about it),
so this environment leaves that rule off and the owner approves the run they dispatched.

Because `aws` carries no environment,
the OIDC token it presents names the branch and not the environment:
its subject is `repo:Aquaticats/Monochromatic:ref:refs/heads/main` (second gate read,
B1,
from GitHub's OIDC reference).
Corrected 2026-12-04:
this repository has GitHub's immutable subject on,
so the subject the `aws` job presents is `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main`,
and the name-only subject failed the first publish's `aws` job
(section "Corrections from the first publish's `aws` job").
The role's trust policy names that subject,
with `job_workflow_ref` pinned to `.github/workflows/site-publish.yml@refs/heads/main`,
so only this workflow on `main` can assume it (runbook step 7).
An agent proves the whole assume on the throwaway role before the owner creates the live one (runbook step 8),
and no dry run can prove it,
because a dry run stops before the `aws` job.

**`version`.**
Resolves the commit and stamps the build id once,
so the manifest,
the release and every check carry one string (consolidated-design read,
H2).
It checks out at full depth,
takes the input through `env` so no value is interpolated into the script before it is checked,
and declares the job's `outputs:` map,
which the second gate read found missing (B6).
The fragment below is the job's own block,
so it starts at `outputs:`:

```yaml
outputs:
  commit: ${{ steps.stamp.outputs.commit }}
  build: ${{ steps.stamp.outputs.build }}
env:
  INPUT_COMMIT: ${{ inputs.commit }}
steps:
  - id: stamp
    shell: bash
    run: |
      set -euo pipefail
      if [[ ! "$INPUT_COMMIT" =~ ^[0-9a-f]{40}$ ]]; then
        printf 'commit input is not a full 40-hex hash: %s\n' "$INPUT_COMMIT" >&2
        exit 1
      fi
      git merge-base --is-ancestor "$INPUT_COMMIT" origin/main
      BUILD="$(date --utc +%Y.%m.%d.%H%M%S)-${INPUT_COMMIT:0:12}"
      printf 'commit=%s\nbuild=%s\n' "$INPUT_COMMIT" "$BUILD" >>"$GITHUB_OUTPUT"
```

No other job calls `date` or derives a version from anything else.

**`build`.**
Checks out `needs.version.outputs.commit` with full history,
because the post dates come from `git log` (`README.md:87-105`;
`src/lib/git-dates.ts:343-390`),
sets the task CLI up the way `.github/workflows/pnpr-publish.yml` does,
runs `mise run //package/ssg/aquati.cat:build`,
then `mise run //package/ssg/aquati.cat:publish:manifest -- --build "${{ needs.version.outputs.build }}"`,
so the `build` field of `dist/site-build.json` is that string,
and `builtAt` beside it records the walk's clock and is compared by nothing (second gate read,
B11).

The PDF gate this job used to carry is gone:
the final round of the decisions file drops it on 2026-12-03,
because both PDFs were already supplied,
and the input would have compared the owner's own checkout with itself
(second gate read,
A4).
No `resume-pdf-sha256` input exists anywhere in the workflow or the runbook.

Artifacts uploaded:
`dist/` and `site-build.json` as one workflow artifact,
retained 7 days.

**`sweep`.**
Downloads the artifact,
serves it with the checked-in site block through Caddy
(`mise run //package/ssg/aquati.cat:test:caddy-block` first,
then the sweep driver),
runs the 480 loads,
and uploads its report.
It fails on any new console error,
any overflow,
any contrast below 4.5:1 in either scheme,
and any failed internal request.

**`release`.**
Runs the signing and creation steps,
in this order:

```sh
# 1. The release notes, written before the call that reads them (consolidated-design read, M1).
VERSION="${{ needs.version.outputs.build }}"
COMMIT="${{ needs.version.outputs.commit }}"
{
  printf 'aquati.cat %s\n\n' "$VERSION"
  printf 'Commit: %s\n' "$COMMIT"
  printf 'Sweep report: %s/%s/actions/runs/%s\n' \
    "$GITHUB_SERVER_URL" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID"
} > notes.md
# 2. The archive, from the artifact's own bytes.
tar --create --file "aquati.cat_${VERSION}.tar" \
  --directory dist --sort=name --owner=0 --group=0 --numeric-owner .
# 3. The manifest, in sha256sum's own format (sysupdate.d(5), "SHA256SUMS manifest files").
sha256sum --binary "aquati.cat_${VERSION}.tar" > SHA256SUMS
# 4. The detached signature over the manifest.
gpg --batch --yes --import <<< "$SITE_BUILDS_GPG_KEY"
printf '%s' "$SITE_BUILDS_GPG_PASSPHRASE" \
  | gpg --batch --yes --pinentry-mode loopback --passphrase-fd 0 \
      --detach-sign --output SHA256SUMS.gpg SHA256SUMS
# 5. One call, every asset (immutable releases forbid adding files later;
#    .github/workflows/ide-release.yml:15 and :614-616 say the same).
gh release create "$VERSION" \
  "aquati.cat_${VERSION}.tar" SHA256SUMS SHA256SUMS.gpg \
  --repo Aquaticats/aquati.cat-builds \
  --title "aquati.cat ${VERSION}" --notes-file notes.md --latest
```

`notes.md` has to exist before the call that reads it,
or the command exits non-zero and no release exists
(consolidated-design read,
M1;
this repository's own `.github/workflows/ide-release.yml` writes its notes
before the same call,
at `:666` before `:748`).
The job downloads the `build` job's artifact and unpacks it into `dist/` before step 2,
because the artifact is a separate download and no step placed it anywhere (second gate read,
B11).
The step that runs step 5 maps `GH_TOKEN: ${{ secrets.SITE_BUILDS_TOKEN }}`,
because `gh` reads the token from
that variable and this call writes to another repository,
which the job's own `GITHUB_TOKEN` cannot reach
(second gate read,
B11).
The version string is the one `version` stamped:
UTC creation time with dots between its fields
plus the commit's first twelve hex characters.
`systemd-sysupdate` orders versions with `strverscmp_improved`
(`src/sysupdate/sysupdate-resource.c:1067`);
the numeric fields order by date and the suffix only breaks a tie inside one second.
Whether such a string is a "valid version string" for the wildcard `@v`
(`sysupdate.d(5)`,
Table 2) is not checked by a run:
the runbook's `systemd-sysupdate list` shows the candidate
before the timer is enabled,
and Part 5 names that check.

`--target` is left out,
and that is a fix rather than an omission (consolidated-design read,
H3).
`gh release create --help` says the tag "will automatically get created from the latest state of the default branch.
Use `--target` to point to a different branch or commit",
and an empty repository has no commit for a tag to name;
the builds repository is therefore created with an initial commit (runbook step 1),
and the tag forms from that branch's head,
which is the only commit it ever holds.
Runbook step 1 also checks that a default branch exists at all
(`gh api repos/Aquaticats/aquati.cat-builds --jq .default_branch` answers a name),
because a repository with no commit and no default branch is the state that refuses the first release.

`--latest` is explicit because the builds repository's whole purpose is that URL:
`/releases/latest/download` must name the newest site build,
and nothing else is released there.
That is also how the fifth round's two rules about releases are satisfied rather than broken:
never "the latest release" of this repository,
where latest is whichever package release came last (the fifth round's tag-prefix rule is moot,
as the decisions file records;
nothing here selects a tag prefix,
so nothing can break it).
Moving builds to a repository of their own made `latest` mean the site build and nothing else (`D9`).
The release notes name the commit,
the build id and the sweep report's artifact link.

**`wait-origin`.**
Polls `https://aquati.cat/site-build.json` every 20 seconds up to 20 minutes
and succeeds when `build` equals `needs.version.outputs.build`.

**`aws`.**
Assumes the role through `aws-actions/configure-aws-credentials` with the OIDC token
(`https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws`
for the federation itself),
then runs `mise run //package/ssg/aquati.cat:publish:aws -- --build "${{ needs.version.outputs.build }}"
--bucket "$AWS_SITE_BUCKET" --release-assets "$RELEASE_ASSETS"`,
where `$RELEASE_ASSETS` is the absolute folder the job downloaded the `site-release-assets` artifact into
(the correction above:
the task refuses to run without both options),
and which:

- reads the bucket name from `vars.AWS_SITE_BUCKET`,
  whose value runbook step 7 creates:
  `aquaticats-aquati-cat-site` (consolidated-design read,
  M2:
  nothing in the design named a bucket,
  so `s3://$BUCKET/...` addressed `s3:///...` and the first upload failed),
  and the region from `vars.AWS_SITE_REGION`,
  which `configure-aws-credentials` needs and which the runbook step names,
  because CloudFront's own "global" is not a region any S3 call accepts (second gate read,
  B7);
  `--bucket` and `--region` override both,
  which is how Part 2 step 12 points the task at a test bucket,
  and the job passes the variable as `--bucket` rather than relying on the environment alone,
  so a missing variable stops the task with its own refusal instead of addressing `s3:///...`;
  reads `site-build.json`,
  and for each file it names issues
  `aws s3 cp --cache-control <class> --content-type <type>` to `s3://aquaticats-aquati-cat-site/<path>`
  (a mirror gets no `.zst` companion,
  because it compresses on its own);
  `--metadata-directive REPLACE` is a copy-time option and is inert on an upload from disk,
  so it is not used;
- stores the release's three assets,
  which `--release-assets` names,
  and the dist manifest under `s3://aquaticats-aquati-cat-site/builds/<version>/` for rollback,
  then prunes keys under the bucket's root that the new manifest does not name,
  skipping `site-build.json` and the `builds/` prefix by name
  (`builds/` is under that root and in no manifest,
  so an unfiltered prune would delete the rollback copy this job just wrote;
  consolidated-design read,
  M3);
  the prune runs **before** `site-build.json` is written,
  because the manifest has no entry for itself,
  so a prune
  after the write would delete the file it is written from (second gate read,
  B7);
- writes `site-build.json` last,
  and its last assertion reads `builds/<version>/SHA256SUMS` and `/site-build.json`
  back from the bucket and fails if either is gone.
  Both reads need `s3:GetObject`,
  which is why the role policy carries it beside `s3:PutObject`,
  `s3:DeleteObject`,
  `s3:ListBucket` and `s3:AbortMultipartUpload` (second gate read,
  B7;
  runbook step 7 lists the same five actions).

The `fastly` job publishes first and cleans afterwards,
and the two sit in one job and in the workflow's one `site-publish` concurrency group,
which is what the publisher's help asks for and what no overlap between them needs.
It runs one task,
`mise run //package/ssg/aquati.cat:publish:fastly -- --build "${{ needs.version.outputs.build }}"`,
which publishes the build's files into a collection named for the build,
promotes that collection to `live`,
and then runs the cleanup,
in that order and inside that one program
(`publish/fastly-task.ts`;
the correction above says why there is no second task).
The service is the one named by `vars.FASTLY_SERVICE`,
which is runbook step 10's service,
and `--service` names another service,
which is how Part 2 step 12 points it at a test one.
The task's last step is the publisher's `clean --delete-expired-collections` against the same service.
That cleanup sits in the same job and in the workflow's one `site-publish` concurrency group,
and that is what the cleanup needs:
the tool's own help says:
"Do not run clean while publish-content can run for the same storage",
because "clean can delete files that a publish uses before the publish writes its index",
and it asks for one group over every job that publishes or cleans (`clean.ts` in 8.1.1).
The job prints what the cleanup deleted and fails on its nonzero exit,
so a cleanup that could not delete anything is seen rather than assumed.

What holds storage in bounds is three things the publisher states itself.
A publish writes content-hashed blobs and an index,
and a file whose content is unchanged is written once under its hash and reused,
so a second publish of mostly unchanged content adds almost nothing.
The default collection never expires,
as the publisher's `README.md` says under "Expiration (Auto-cleanup)",
so this design gives no collection an expiry and has no second collection that could.
And `clean` removes the blobs and index parts that no live collection references,
which is what turns a year of builds in the store into the current build alone.
A rollback that needs a blob the cleanup removed is not lost,
because the rollback republishes the older build's tar under the rollback section below,
and that republish writes the blobs again.

The publisher's CLI takes the service as an id and the token from the environment,
so `publish:fastly` resolves the name in `vars.FASTLY_SERVICE` to the id that `--fastly-service-id` takes,
and the token reaches the CLI as `FASTLY_API_TOKEN` rather than as a `--fastly-api-token` argument,
which any process of the runner could read with `ps`.

**`verify`.**
Runs `mise run //package/ssg/aquati.cat:publish:verify -- --build "${{ needs.version.outputs.build }}"
--base https://aquati.cat --base https://amazon.aquati.cat --base https://mirror.amazon.aquati.cat
--base https://fastly.aquati.cat`,
printing one line per assertion:

- every base answers `/site-build.json` with the same `build` and the same per-file digests;
- for `/`,
  `/en`,
  `/en/about`,
  `/ca`,
  one tag page and one language index,
  the status and the decoded body's SHA-256 equal the manifest's;
- one fingerprinted asset named by `/` answers the immutable header and the same decoded digest on all four;
- HTML answers `no-cache` on all four;
- a missing path answers 404 with the not-found page's digest on all four;
- the origin's error response answers `no-store`,
  and no mirror is asserted for it,
  because the mirrors set
  headers per object and what each sends for an error is measured on the throwaway copies rather than assumed
  (second gate read,
  B9;
  runbook steps 9 and 10);
- a request with `Accept-Encoding: zstd` for one HTML path on the origin answers `Content-Encoding: zstd`
  with a transferred length smaller than that page's `bytes` in the manifest,
  and the same request on a mirror is allowed to answer gzip or Brotli.
  This is the positive control that proves the probe can tell compressed from plain,
  and it reads `Content-Encoding` rather than the content type:
  on this block Caddy sends `Content-Encoding: zstd` beside `Content-Type: text/html; charset=utf-8`
  (`keep/caddy-response-probe-zstd-encoding-header.txt`),
  so asserting `application/zstd` as the content type would fail on a correct build (consolidated-design read,
  M11).

The job polls with a deadline,
so a slow origin fails the run instead of passing early.
On the first publish this job fails on the three mirror names,
because the live CloudFront switch and the Fastly move happen in runbook steps 17 and 18,
after the bucket and the collection hold a build (second gate read,
B8).
That one failure is expected,
and the owner's own `publish:verify` in step 19 is the check that closes it.

### The build release, and why it is not in this repository

This repository has immutable releases on,
so no release here can gain or replace files,
and "latest" here is whichever package release was made last;
[Decisions of the ninth round, on where the server reads builds][decision-ninth]
records the measurements and the decision.
The build goes to `Aquaticats/aquati.cat-builds`,
one release per publish,
always its latest,
immutable releases on there too (`D9`).
Each release holds exactly three assets:
`aquati.cat_<version>.tar`,
`SHA256SUMS`,
`SHA256SUMS.gpg`.

What is in the tar:
the whole `dist/`,
`.zst` companions included,
because the origin serves them through `precompressed` and nothing on the server creates them
(`D8` keeps them;
the proposal excluded them,
which the cross-vendor read's finding H2 shows would have quietly turned compression off at the origin).
The measured build is 432 files,
245 of them without a companion,
about 9.3 MB compressed
(proposal,
measured),
so one tar is about 19 MB uncompressed plus companions,
far inside GitHub's 2 GiB asset limit
(`https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases`).

### The server's `.transfer` file, in full

Renamed `70-aquati.cat.conf` on 2026-12-04,
because systemd 255 reads only `.conf` files
(section "Corrections from the owner's Ubuntu 24.04 server").

```ini
# /etc/sysupdate.d/70-aquati.cat.transfer
# Reads the site build from the builds repository's newest release.
# Verify=yes checks SHA256SUMS.gpg against the system keyring, which runbook step 3 writes
# under both names systemd reads.
[Transfer]
Verify=yes

[Source]
Type=url-tar
Path=https://github.com/Aquaticats/aquati.cat-builds/releases/latest/download
MatchPattern=aquati.cat_@v.tar

[Target]
Type=directory
Path=/srv/aquati.cat/releases
MatchPattern=aquati.cat_@v
CurrentSymlink=current
InstancesMax=3
```

Every key,
and what it does:

- `Verify=yes` (`sysupdate.d(5)`,
  `[Transfer]`) validates the detached signature of `SHA256SUMS` against the system keyring,
  and which file that is depends on the systemd version:
  releases before 258 read `/etc/systemd/import-pubring.gpg` only,
  and 258 and later read `/etc/systemd/import-pubring.pgp` first
  (second gate read,
  B2,
  from systemd's root `meson.build` and from NEWS;
  the man page the earlier read cited comes from a release newer than the floor `D8` accepts,
  which is 251).
  So runbook step 3 writes the one public key under both names,
  and the transfer file is the same either way.
  It does not stop anyone who can run the publish workflow,
  because the signing key is a secret of that workflow;
  it stops anyone who cannot (`D8`'s correction of 2026-12-02T23:18-05:00).
- `Type=url-tar` takes a `.tar` archive over HTTP or HTTPS and unpacks it into a directory
  (`sysupdate.d(5)`,
  "Resource Types",
  which lists `directory` as the compatible target).
- `Path=` is the URL the version list comes from.
  `systemd-sysupdate` suffixes it with `/SHA256SUMS`
  for the manifest,
  `/SHA256SUMS.gpg` for the signature,
  and with each file name the manifest lists
  (`sysupdate.d(5)`,
  `[Source] Path=`).
  So the published manifest must name `aquati.cat_<version>.tar` exactly,
  and the signature must sit beside it.
- `MatchPattern=aquati.cat_@v.tar` selects candidates out of that manifest
  and extracts the version (`@v` is mandatory).
- `Path=/srv/aquati.cat/releases` is the directory the versions are found in and placed under.
- `MatchPattern=aquati.cat_@v` names an installed version's directory,
  and is the name a new one gets.
- `CurrentSymlink=current` creates or updates `/srv/aquati.cat/releases/current`,
  pointing at the completed update,
  as the last step of an update (`sysupdate.d(5)`,
  `[Target] CurrentSymlink=`).
  That is the point Caddy's `root` follows,
  and it is also why a manual re-point survives:
  the symlink is written only when an update completes.
- `InstancesMax=3` keeps at most three concurrent versions:
  the current one and two for rollback.
  The setting's floor is 2,
  and a smaller value is bumped to 2 with a warning
  (`src/sysupdate/sysupdate-transfer.c:239`),
  so it cannot express "keep none".
  Three builds cost about 60 MB on the server,
  which is why three is affordable.

Two ownership facts follow from this file,
and both are set up once by the runbook:

- `systemd-sysupdate` runs as root and unpacks as root,
  so every file under `/srv/aquati.cat/releases` is root's.
  Caddy reads it as its own user,
  so `/srv/aquati.cat` and its `releases` directory are `0755`,
  and the archive is built with mode 0644 for files and 0755 for directories,
  which the runner's umask gives.
- `ReadOnly=` is deliberately not set.
  For a directory target it sets the immutable file attribute
  (`sysupdate.d(5)`,
  `[Target] ReadOnly=`),
  and this design needs `InstancesMax=` to be able to remove an old version.
  That an immutable directory would refuse that removal is an inference from the attribute
  and not a measurement;
  leaving the setting out avoids needing to know.

**On the brief's reading of this file.**
The brief's reading was that `Path=` points at
`/releases/latest/download` and that each release's `SHA256SUMS` lists only that build,
which sysupdate handles because it keeps older versions locally.
Checked against `sysupdate.d(5)`,
that is right,
with two qualifications:

- the manifest is the *source*'s version list,
  and the installed versions come from the target directory's listing,
  so a manifest naming one build does not hide the version already installed;
- the rollback target therefore exists only from the second publish on,
  and only while `InstancesMax` has not pruned it.
  A rollback never downloads anything,
  and the next timer tick leaves it alone because
  "an update operation is done whenever the newest of the source versions is newer than the newest of the
  target versions" (`sysupdate.d(5)`,
  "Match Patterns"),
  which it is not.

### The timer

```ini
# /etc/systemd/system/aquati.cat-sysupdate.service
[Unit]
Description=Install the newest aquati.cat site build
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/lib/systemd/systemd-sysupdate update
```

`ExecStart` names the binary's full path,
which runbook step 4 finds:
on some distributions `systemd-sysupdate` sits at `/usr/lib/systemd/systemd-sysupdate` and not in `/usr/bin`
(second gate read,
B4,
measured on this machine's systemd 262,
where `/usr/bin/systemd-sysupdate` does not exist
and the shipped unit runs the `/usr/lib` path).
Any unit of ours writes the path that step reported,
and the runbook runs the same path.

```ini
# /etc/systemd/system/aquati.cat-sysupdate.timer
[Unit]
Description=Check for a new aquati.cat site build every five minutes

[Timer]
OnBootSec=2min
OnUnitActiveSec=5min
RandomizedDelaySec=30s
Unit=aquati.cat-sysupdate.service

[Install]
WantedBy=timers.target
```

- Five minutes is `D6`'s interval,
  adopted without a question and open to veto (second gate read,
  A3:
  the decisions file calls it adopted,
  not answered).
  The reason recorded for it,
  an unauthenticated GitHub API limit,
  does not apply as stated:
  `/releases/latest/download/...` is a `github.com` web path that redirects,
  not an `api.github.com` call
  (see "Where this design disagrees",
  item 2,
  which the decisions file has since corrected).
  What the interval actually costs is two small fetches a tick (`SHA256SUMS`,
  `SHA256SUMS.gpg`) and,
  on a new build,
  the tar.
- The verb `update` and the unit's own file names are taken from `systemd-sysupdate(8)`,
  which this run did not re-read;
  the runbook's first check is `systemd-sysupdate --help` and `systemd-sysupdate list`,
  which also proves the transfer file parses (Part 5).
- `RandomizedDelaySec` keeps many servers on one address from ticking together,
  and matters here only if the owner runs a second host later.

The timer is installed by runbook step 5 and enabled by runbook step 15,
during the first publish,
once the `release` job has finished and its release answers (second gate read,
B5).
Before a release exists that address answers 404,
so a timer enabled earlier would log a failed fetch every five
minutes and its journal would make Part 5 item 8's "no failed fetch" check unreadable.
Nothing else starts the origin's update,
so **without** the timer enabled no release reaches the origin
(consolidated-design read,
H1:
the runbook started the service by hand and said "Do not enable the timer yet",
and no later step enabled it,
so `current` never moved and `wait-origin` polled a build id that could not change).
The enabling comes after the seed and the block because the seed is what `current` points at until the first real
build,
and after the release because a timer with nothing to fetch only records failures.
Its own checks are `systemctl --no-ask-password is-enabled aquati.cat-sysupdate.timer` answering `enabled`
and `systemctl --no-ask-password list-timers aquati.cat-sysupdate.timer` naming the next activation.

### The order of a publish, and what makes each step visible

Amended 2026-12-05T04:30-05:00,
unapproved and non-final:
the owner chose "Drop the wait",
so since `4cdf229d2c` the mirrors are written right after the release while `wait-origin` polls the origin beside them,
and `verify` waits for both.
Step 5 below and its closing of finding M6 describe the order before that.
The owner also chose a GitHub release webhook that starts the origin's update at once,
with the timer kept as the backstop (`HANDOVER.origin-webhook-setup.md`);
until the owner installs it,
step 2 below still holds.

Amended 2026-12-06T05:58:51-05:00,
unapproved and non-final:
the owner installed the webhook on 2026-12-06
(GitHub's ping reached it at 10:42:12Z).
At publish run 47640041787 the `published` delivery answered `200` at 10:50:49Z,
and `wait-origin`'s wait step took one second,
because the origin already answered the new build on its first poll;
the timer of step 2 is now the backstop.

Amended 2026-12-06T06:28:07-05:00,
unapproved and non-final:
of three publishes on 2026-12-06,
two found the origin on the new build within seconds of the `published` delivery,
and one (run 47641525550) waited for the timer although its delivery answered `200`;
GitHub's `releases/latest`,
which the server reads,
was seen to move 17 s after a publish from the workstation and sooner from the server,
so the miss is inferred to be the server reading it before it moved.
Since `af223dd344` the Fastly job runs beside the AWS job,
both after the release,
so an AWS failure no longer holds the Fastly name back.

Amended 2026-12-06T06:54:19-05:00,
unapproved and non-final:
the owner chose that the webhook retry until the release lands
("Retry until it lands (Recommended)").
It now starts `aquati.cat-sysupdate-release@<build>.service`,
which starts the update and succeeds only once that build is installed,
running again every 15 seconds,
eight runs at most;
the owner installs it with `HANDOVER.origin-webhook-setup.md`,
section "The update that retries until the release lands".

Amended 2026-12-06T08:15:58-05:00,
unapproved and non-final:
the owner installed it on 2026-12-06.
In publish run 47653454693 the `published` delivery answered `200` at 13:13:56Z
and the origin served the new build about 31 s later;
whether the retry ran more than once is read on the server,
from `NRestarts` of that build's instance.

1.  The release appears in the builds repository.
    This is the origin's only commit point,
    and what makes it one is that a draft is not what `releases/latest` names:
    `gh release create` creates a draft,
    uploads each asset,
    then publishes the release
    (`gh release create --help`,
    run by the cross-vendor read:
    "When you attach assets,
    `gh release create` creates a draft release,
    uploads each asset,
    and then publishes the release"),
    so a half-uploaded release is invisible rather than half-visible.
    The same help text says the steps "do not form a single atomic operation",
    so the argument is the invisibility of the draft and never atomicity (consolidated-design read,
    L4).
2.  The server's timer may pick it up at any tick (the timer is enabled by runbook step 15,
    once this first release exists and answers).
    Nothing else starts the origin's update.
3.  `systemd-sysupdate` verifies,
    unpacks,
    then moves `current`.
    So the origin's old build serves until the whole new tree is on disk and complete,
    and a failed download leaves the old tree serving.
4.  `wait-origin` sees the new build id,
    which is the proof the origin is ready.
5.  Only then are the mirrors written,
    which is the order the adopted fixes chose and left open to veto
    ("the build release is created first,
    all assets at once;
    the origin is checked to serve the new build;
    only then are the mirrors written").
    This is the reverse of the proposal's order and closes the cross-vendor read's finding M6:
    a failed first publish leaves the mirrors serving whatever they served before,
    not a build the origin lacks.
6.  `verify` asks all four names,
    so "the same build in four places" is a measurement and not an intention.
    The first publish is the one exception:
    its `verify` fails on the two AWS names and the Fastly name,
    because their live pointers move in runbook steps 17 and 18,
    and step 19's manual `publish:verify` is what then shows one build in four places.

### The hand-kept Caddy block, and what the owner does with it

The server's Caddyfile holds private global options and other hosts' blocks,
so this repository never holds the whole file (`D5`,
the owner's answer:
"Some parts of the caddyfile should not be exposed").
The repository holds the site block alone (Part 2,
step 8),
and the owner pastes it when it changes (`D6`).

What the paste replaces,
in the owner's recovered words (`D7`),
is `aquati.cat { log; import tls13; root * /srv/ssg-test; try_files ...; file_server { precompressed } }`.
Two deltas are silent and both are fixed by the new block:
`root` moves to the symlink,
and the header rule stops depending on the request path's suffix.
A third delta is not silent:
the block gains `handle_errors`.

The block's drift guard is the repository's own test,
not the owner's memory:
`test:caddy-block` runs the checked-in file.
What it cannot guard is the server's file,
which nobody can read from here.
So the runbook's paste step ends with the four `curl` checks of step 6
(clean URL,
fingerprinted asset,
missing path,
zstd),
and the publish's `verify` job fails if the paste was not made.

### The CloudFront side

Today both AWS names are a distribution whose origin is `https://aquati.cat`
with a viewer-request function that overrides the origin's `Host` and SNI
(`package/ssg/aquati.cat/cloudfront/README.md`),
so both go dark when the server does.

The new shape,
which `D6` adopted without a question:

- a private S3 bucket as the only origin,
  read through Origin Access Control,
  which the Free plan includes (proposal,
  question 2,
  from the plan's feature matrix);
- the bucket policy grants `s3:GetObject` and `s3:ListBucket`,
  so a missing key answers 404 rather than 403,
  and only 404 maps to `/404.html` (adopted fixes;
  and the cross-vendor read's finding L4,
  which is why 403 stays 403);
- one viewer-request function rewrites the request path so the flat file layout resolves
  (`en` to `en/index.html`,
  `en/about` to `en/about.html`,
  a trailing slash to `index.html`).
  Its source,
  `package/ssg/aquati.cat/cloudfront/clean-url-rewrite.js`:

```js
// package/ssg/aquati.cat/cloudfront/clean-url-rewrite.js
// Rendered by publish:cloudfront-function from the template and the build's
// language list; edit the template beside it, never this file.
// The build writes flat files: <lang>/index.html for each language index,
// <lang>/<name>.html and <lang>/tag/<tag>.html for pages, <name>.html at the root.
// So only a directory index needs "/index.html"; every other clean URL needs ".html".
var DIRECTORY_INDEXES = ['/en', '/ca', '/zh', '/'];

function handler(event) {
  var request = event.request;
  var uri = request.uri;
  if (uri.endsWith('/')) {
    request.uri = uri + 'index.html';
    return request;
  }
  if (DIRECTORY_INDEXES.indexOf(uri) !== -1) {
    request.uri = uri + '/index.html';
    return request;
  }
  if (uri.lastIndexOf('.') <= uri.lastIndexOf('/')) {
    request.uri = uri + '.html';
  }
  return request;
}
```

- compression on for both gzip and Brotli (the plan includes it;
  the origin's `zstd` cannot be reproduced);
- no cache policy change:
  the managed `UseOriginCacheControlHeaders` policy the distribution already uses honours
  the origin's `Cache-Control` with a zero minimum TTL,
  which is what makes `no-cache` mean something here
  (proposal,
  question 2,
  quoting the managed policy's own description);
- object metadata carries `Cache-Control` and `Content-Type` per file,
  from `site-build.json`,
  which is why the manifest is a publish-time artifact and not a debugging aid.

The language list inside that function is generated,
never typed by hand
(consolidated-design read,
L5;
`AGENTS.md` rule `MGN`).
The build already derives the languages it wrote as `validLangs` (`src/build.ts:333`,
the keys of `byLang`),
`publish:manifest` writes them into `site-build.json` as `languages`,
and `publish:cloudfront-function` renders the checked-in file from
`cloudfront/clean-url-rewrite.template.js` plus that list,
so adding a language to the content changes the function in the same publish.
`test:cloudfront-function` renders the template with the languages the content holds
(the keys of `byLang` for a build of `src/content/`) and asserts the checked-in file is that render,
so a language added to the content and not deployed reddens the test
(`AGENTS.md` rule `GFP`).

The origin request policy is the open risk.
The live one forwards all viewer headers including `Host`
(the managed `AllViewer` policy),
and the repository's record shows a 502 without the override function
(`cloudfront/README.md:75-76`,
`:116-119`).
Whether an S3 REST origin refuses a forwarded viewer `Host` is **not checked**.
The throwaway distribution of Part 4 step 9 answers it,
and the exit is recorded in Part 5.

### The Fastly side

Today `fastly.aquati.cat` is a VCL service whose backend is `Hetzner` at `aquati.cat:443`
(`doc/troubleshooting/fastly-api-reads-report-live-resources-absent.md`,
which read that backend from the version).

The new shape is the one `D6` adopted,
at the three versions the vetting approved,
which are `@fastly/compute-js-static-publish` 8.1.1,
`@fastly/js-compute` 4.4.2,
and `@fastly/cli` 17.2.0.

- one Compute service running Fastly's static publisher over a KV Store holding the build's files,
  and those three dependencies pinned exactly in the app's `package.json`;
- the app's `publish-content.config.js` holds the publish settings and the server settings,
  so `rootDir` is `dist/`,
  `server.autoIndex` is `['index.html']` and `server.autoExt` is `['.html']`,
  `server.notFoundPageFile` is `'/404.html'`,
  and `server.staticItems` names the fingerprinted files by pattern rather than by directory,
  because this build puts them at the root beside the HTML (the vetting's source audit of `item-patterns.ts`,
  which corrected the gate read's reading of that field as a list of directories);
- `assetInclusionTest` returns false for a key that ends in `.zst`,
  which the vetting measured as the difference between 432 indexed files and 246,
  and which stops the mirror serving a double-compressed copy at a public URL that the origin never serves;
- the app sets all three cache classes itself,
  because the publisher can express none (Part 1),
  and the rule it applies is the manifest's rule,
  written a second time in the app because no build module reaches the Wasm bundle,
  with `test:fastly-serve` comparing the two (Part 2 step 8);
- each publish writes the `live` collection,
  which is the one visitors get,
  and writes that collection's index and settings last,
  in the order the tool prints:
  entries first,
  then the index,
  then the settings.
  So a publish that stops early leaves the previous index serving,
  a publish killed in the middle of a write is not tested,
  and the throwaway publish of Part 2 step 12 is where it would be;
- the service domain and its certificate move from the VCL service to the Compute one,
  which is the risky step and is tried on the service's own default domain first.

#### The app's header code

The three classes are one function in `fastly-serve/src/index.js`,
of the shape the plain template's scaffold writes (the vetting's source audit of
`src/cli/commands/scaffold/app-template.ts`),
applied to whichever response the app returns:

```js
// package/ssg/aquati.cat/fastly-serve/src/index.js
const FINGERPRINT = /\.[0-9a-f]{10}\./;
const IMMUTABLE = 'public, max-age=31536000, immutable';
const REVALIDATE = 'no-cache';
const ERROR = 'no-store';

// The manifest writer's three rules, applied to the path the visitor asked for.
function cacheClass(pathname) {
  return FINGERPRINT.test(pathname) ? IMMUTABLE : REVALIDATE;
}

function stamp(response, value) {
  response.headers.set('Cache-Control', value);
  return response;
}
```

`serveRequestStreaming()` returns the response the publisher made,
and the app stamps it with its class before returning it,
with `ERROR` stamped on the fallback that `serveFallbackStreaming()` answers.
The publisher's own `staticItems` TTL and its `no-store` on the 404 page are then overwritten rather than relied on,
so the class a visitor gets is the app's and never the configuration's.
The publisher's response cache is off unless an app turns it on,
and this app leaves it off because nothing here needs it.
Whether a cache hit would still carry the app's stamp is unmeasured,
since the stamp runs on the response the app returns and a hit is one of those responses,
so the check below is what settles it if a later builder turns that cache on.
Neither the vetting nor this run wrote or ran that code,
so the assumption list at the end of this document carries it.

- Control:
  `mise run //package/ssg/aquati.cat:test:fastly-serve` publishes a build into the local KV Store simulation,
  serves it under `fastly compute serve` on a loopback address under a deadline,
  and asserts for every file the manifest names that the response's `Cache-Control` is the value the manifest gives
  that file.
  It also asserts `no-store` on a 404 from a missing path and on one carrying a fingerprint,
  and that a request for `index.html.zst` answers 404 rather than the excluded companion.
  It is shown red on the app without the stamp first,
  which is the proof that the assertion reads the app's header and not the publisher's (`AGENTS.md` rule `GFP`).

### Rollback, name by name

The rule behind all four:
**the release in the builds repository is never altered**
(it cannot be;
immutable releases),
so every rollback moves a pointer that a later publish overwrites,
or republishes an earlier commit.
There is no separate rollback task (consolidated-design read,
L2):
`publish:aws` and `publish:fastly` with an older build id are the two mirror rollbacks,
and the origin's is the symlink rename below,
run by the owner on the server.
Every mirror rollback needs the older build's files,
and there are two places they always exist:
`s3://aquaticats-aquati-cat-site/builds/<older-version>/`,
written by `publish:aws` and kept by the prune's `builds/` exclusion,
and the builds repository's own release of that version,
which the origin already re-reads every five minutes.

- **`aquati.cat` (the origin).**
  Point `current` at a version still on disk:

  ```sh
  ln --symbolic --no-dereference --force aquati.cat_<older-version> \
    /srv/aquati.cat/releases/.current.new
  mv --force --no-target-directory /srv/aquati.cat/releases/.current.new \
    /srv/aquati.cat/releases/current
  ```

  The temporary name plus `mv` makes the swap one rename,
  so no request sees a missing `current`
  (gate read finding L3:
  `ln --force` on the final name may unlink before it links).
  The timer leaves the older tree alone until a newer release exists.
  To hold the rollback through a later publish,
  stop the timer:
  `systemctl --no-ask-password disable --now aquati.cat-sysupdate.timer` (owner's command,
  root).
  Roll back to the newest installed version that is not the oldest kept one:
  when a newer release installs,
  the target's own vacuum removes the oldest directory,
  so a `current` pointing there would dangle until the timer is stopped (second gate read,
  B11;
  the documentation's limit is "no more than max minus one exist" during an update,
  which no run has tested from this side).
- **`amazon.aquati.cat` and `mirror.amazon.aquati.cat`.**
  They share one distribution,
  so they roll back together.
  `mise run //package/ssg/aquati.cat:publish:aws -- --build <older>` re-uploads the older build's manifest
  from `s3://aquaticats-aquati-cat-site/builds/<older-version>/` over the path keys and prunes what the older
  manifest does not name.
  If that copy is gone,
  the task takes `--from-release`,
  which reads the older release's three assets instead:
  `gh release download <older-version> --repo Aquaticats/aquati.cat-builds --pattern 'aquati.cat_*.tar'`
  and unpacks it into a throwaway `dist/` before uploading.
  No invalidation is needed for HTML,
  because the manifest sets `no-cache` and the policy revalidates;
  if a stale page is seen anyway,
  `aws cloudfront create-invalidation --distribution-id <id> --paths '/*'`.
- `fastly.aquati.cat` rolls back by republishing the older build into `live`,
  with `mise run //package/ssg/aquati.cat:publish:fastly -- --build <older>` writing that build's files
  into the `live` collection again.
  It is a republish and not `collections promote`,
  because that command copies one named collection to another name,
  and this design never makes a second collection,
  since every publish writes `live` itself (the vetting's disagreement 5).
  Content only.
  The service and the domain do not move again.
  The older files come from the builds repository,
  because the Fastly job holds no S3 credential:
  `gh release download <older-version> --repo Aquaticats/aquati.cat-builds --pattern 'aquati.cat_*.tar'`,
  unpacked into a throwaway `dist/` and published from there.
  The cleanup of a later publish may already have removed blobs the older build needs,
  which costs nothing here,
  because this republish writes them again from the release's tar.
- **The whole set,
  on a bad build.**
  Re-dispatch `site-publish` for the previous commit.
  That is a fresh publish and converges all four names on one build,
  which is the only way back to a consistent four-name state after a partial publish.
- **If the Fastly service move itself goes wrong** (certificate,
  domain),
  the previous VCL service version
  is still there and its domain binding is restored by pointing `fastly.aquati.cat` back at it,
  from the saved copy of the domain's configuration (Part 4 step 18).

## Part 4: the owner's runbook

Every live step here needs a credential no agent holds (`D5`,
`D6`),
so the owner runs it;
the access that agents do get is short-lived and limited to throwaway resources,
and steps 8,
9,
10 and 12 are where the owner issues and revokes it (decisions file,
seventh round;
second gate read,
A1,
which found the earlier sentence wrong).
Each step names what it needs,
the exact command or console step where it can be known,
and how to check that it worked.
Steps marked **once** happen during setup;
steps marked **each publish** happen at every publish.
The throwaway tests come before every live switch,
as the owner decided,
and both live switches now come after the first publish,
so neither mirror name answers an empty bucket (second gate read,
B8).

### Once

1.  **Create the builds repository,
    with an initial commit.**
    Needs:
    the owner's GitHub session.
    Do:
    `gh repo create Aquaticats/aquati.cat-builds --public --add-readme` (the README is the one initial commit),
    then Settings,
    Releases,
    enable "Immutable releases".
    Check:
    `gh api repos/Aquaticats/aquati.cat-builds --jq .default_branch` answers a branch name,
    and `gh api repos/Aquaticats/aquati.cat-builds/immutable-releases` answers `{"enabled":true}`.
    The initial commit is not decoration:
    a repository with no commit has no default branch,
    and a tag cannot name a commit that does not exist,
    so the first release is refused without it
    (consolidated-design read,
    H3).
    Exit if the setting is unavailable:
    stop,
    because a release whose assets can be replaced is not a commit point for the origin.

2.  **Create the publishing token.**
    Needs:
    the owner's GitHub session.
    Do:
    a fine-grained personal access token,
    resource owner `Aquaticats`,
    repository access only `aquati.cat-builds`,
    permission "Contents:
    Read and write",
    nothing else.
    Check:
    `gh auth status` with that token shows one repository;
    a call against another repository answers 404.
    Store it as the repository secret `SITE_BUILDS_TOKEN` in `Aquaticats/Monochromatic` (Settings,
    Secrets,
    Actions).
    Check:
    `gh secret list --repo Aquaticats/Monochromatic` names it.

3.  **Create the signing key and put its public half on the server.**
    Needs:
    the owner's workstation and the server's SSH.
    Do:
    make the key in a `GNUPGHOME` of its own,
    so the owner's other keys are neither exported nor trusted,
    and read the fingerprint back (`second gate read, B3`):

    ```sh
    export GNUPGHOME="$(mktemp --directory)"
    gpg --quick-generate-key "aquati.cat builds <an@aquati.cat>" ed25519 sign 2y
    FINGERPRINT="$(gpg --list-keys --with-colons | awk -F: '/^fpr/ {print $10; exit}')"
    gpg --armor --export-secret-keys "$FINGERPRINT" > site-builds-secret.asc
    gpg --export "$FINGERPRINT" > site-builds-public.pgp
    ```

    Store `site-builds-secret.asc` as the secret `SITE_BUILDS_GPG_KEY` and its passphrase as
    `SITE_BUILDS_GPG_PASSPHRASE`,
    and keep one copy of `site-builds-secret.asc` somewhere you can reach in two years,
    as an age-encrypted file or in the password manager:
    a GitHub secret cannot be read back,
    and step 21 re-imports this file to extend the same fingerprint (second gate read,
    B3).
    Then delete the `GNUPGHOME` and the public file from the workstation.
    Copy `site-builds-public.pgp` to the server and write it under **both** names systemd reads,
    as the export produced it:
    `cp site-builds-public.pgp /etc/systemd/import-pubring.pgp` and
    `cp site-builds-public.pgp /etc/systemd/import-pubring.gpg`,
    each file owned by root with mode 0644.
    The export is binary,
    never `--armor`:
    systemd copies the keyring and passes it to `gpg --keyring=`
    (`src/import/pull-common.c`,
    `verify_gpg`),
    and measured on 2026-12-03,
    `--keyring` over an armored export
    answers `Can't check signature: No public key` while the binary export answers `Good signature`.
    The check below is what proves gpg reads that form from both files.
    Both names are written because systemd before 258 reads only `.gpg` and 258 and later read `.pgp` first
    (second gate read,
    B2,
    from systemd's `meson.build` and NEWS);
    one file under two names is the one state that verifies on every version `D8` accepts,
    and it also holds the key the server trusts to the one this step made.
    Check:
    sign one file on the workstation with the new key (`sha256sum` of it into `SHA256SUMS`,
    then `gpg --detach-sign` with `--local-user "$FINGERPRINT"`),
    copy both to the server,
    and run,
    on the server,
    `gpg --no-default-keyring --keyring /etc/systemd/import-pubring.pgp --verify SHA256SUMS.gpg SHA256SUMS`
    and the same line with `/etc/systemd/import-pubring.gpg`:
    both answer "Good signature",
    and `gpg --no-default-keyring --keyring /etc/systemd/import-pubring.pgp --list-keys` names one key and no more.
    `gpg`,
    not `gpgv`,
    is the check because systemd runs `gpg2` or `gpg` and never `gpgv`
    (second gate read,
    B2,
    from `src/shared/pull-common.c`;
    this machine's systemd 262 and the v255 source agree).
    A second check happens at the first publish,
    where `systemd-sysupdate`'s own run names no signature failure in the origin's journal (runbook step 16).
    **Renewal.**
    The key expires two years from this step,
    and every download then fails verification with no build installing.
    Runbook step 21 is the renewal,
    and it repeats the checks above.
    A GitHub issue titled for the expiry date is opened when this step runs,
    so the date is not a thing anyone has to remember (`D8`'s two-year expiry;
    second gate read,
    B3).

4.  **Check the server's tool,
    its signing programs and its reach.**
    **once**,
    and again after any OS upgrade.
    Needs:
    the server's SSH.
    Do,
    on the server:
    find the binary,
    read its version and its verbs,
    check the signing programs systemd needs,
    and measure the reach to a release asset that already exists.

    ```sh
    command -v systemd-sysupdate || ls --long /usr/lib/systemd/systemd-sysupdate
    $(command -v systemd-sysupdate || echo /usr/lib/systemd/systemd-sysupdate) --version
    command -v gpg
    ls --long /usr/lib/systemd/systemd-pull
    curl --location --max-time 20 --output /dev/null \
      --write-out '%{http_code} %{remote_ip}\n' \
      '<the asset URL you filled in above>'
    ```

    The test address is the URL of any public release asset of any repository,
    because the builds repository has no release until the first publish (second gate read,
    B5:
    a check against `aquati.cat-builds`'s `latest` would
    answer 404 and its exit would send the owner to widen the production firewall for no reason).
    Fill it in on the workstation from a release that exists:
    `gh release view --repo systemd/systemd --json tagName --jq .tagName` prints the tag and
    `gh release view --repo systemd/systemd --json assets --jq '.assets[].name'` prints the asset names,
    so the URL is `https://github.com/systemd/systemd/releases/download/<tag>/<name>`.
    A name that does not exist answers 404 and proves nothing.
    Check:
    a version at or above 251,
    a `gpg` path,
    a `systemd-pull` file,
    a `200`,
    and a `remote_ip` inside `185.199.108.0/22`.
    Note the binary's full path,
    because the unit and every later step use it (second gate read,
    B4).
    The firewall already allows that range:
    `package/config/tofu/hetzner.tf:360-367` builds `github_ips_unsanitized` from GitHub's published `hooks`,
    `web`,
    `api`,
    `git`,
    `packages`,
    `importer` and `actions` lists,
    and `:588-590` widens each entry to a `/12`.
    Exit if the code is not 200:
    an agent widens `hetzner.tf` in a commit and the owner applies it
    (`D7`),
    and the step is repeated.
    Exit if `gpg` or `systemd-pull` is missing:
    install the systemd package its version needs,
    then repeat.

5.  **Install the transfer file,
    the service and the timer.**
    **once**.
    Needs:
    the server's SSH,
    root.
    Do:
    write the three files of Part 3 verbatim,
    with `ExecStart` naming the path step 4 printed,
    then `systemctl --no-ask-password daemon-reload`.
    Check:
    `<that path> --definitions=/etc/sysupdate.d list` names no candidate yet,
    because no release exists.
    A start before the first release is expected to leave the unit's status nonzero with a journal line naming a
    failed manifest fetch,
    which is what an address with no release answers;
    nothing installs and the seed keeps serving.
    That expectation is an inference from the fetch order and is checked by this step's own run.
    Do not enable the timer in this step:
    step 15 enables it at the first publish,
    once a release exists,
    and a timer enabled here would log a failed fetch every five minutes until then (second gate read,
    B5).

6.  **Seed the releases directory and paste the block.**
    **once**.
    Needs:
    the server's SSH,
    root,
    and the site block from the repository.
    Do,
    in this order,
    because the site must never answer empty (cross-vendor read,
    finding M5):
    `mkdir --parents /srv/aquati.cat/releases`,
    `cp --archive /srv/ssg-test /srv/aquati.cat/releases/aquati.cat_0.0.0-seed`,
    `ln --symbolic aquati.cat_0.0.0-seed /srv/aquati.cat/releases/current`,
    then paste the block and `systemctl --no-ask-password reload caddy`.
    Check:
    `curl --include https://aquati.cat/` answers the old homepage **with** `Cache-Control: no-cache`,
    `curl --include https://aquati.cat/styles.ff45fb5dc8.css` answers `immutable`,
    `curl --include https://aquati.cat/en/no-such-page` answers 404 with the not-found body and `no-store`,
    and `curl --include --header 'Accept-Encoding: zstd' https://aquati.cat/en/about` answers
    `Content-Encoding: zstd` (the companions are served,
    not only present).
    The seed's name must satisfy the target pattern `aquati.cat_@v` and sort older than the first real build,
    which `0.0.0-seed` does under `strverscmp_improved`;
    step 5's `list` proves the pattern matches.
    Keep `/srv/ssg-test` until one publish has gone through,
    then remove it (step 20).
    The timer stays disabled here:
    step 15 enables it at the first publish,
    once a release exists (second gate read,
    B5),
    so nothing fetches an address that answers 404 yet.

7.  **AWS:
    the live bucket,
    its OAC and the OIDC provider.**
    Needs:
    the AWS console.
    Do:
    one private bucket in a region the owner names,
    named `aquaticats-aquati-cat-site` (the value the workflow reads from `vars.AWS_SITE_BUCKET`),
    with the region recorded in the repository variable `AWS_SITE_REGION`.
    A region is required and CloudFront's own scope is not one:
    `configure-aws-credentials` needs a region and every S3 call names one,
    so the value is a variable rather than a constant in the workflow (second gate read,
    B7).
    Then:
    an Origin Access Control;
    an IAM OIDC provider for `token.actions.githubusercontent.com`;
    a role whose trust policy names the **branch** and the workflow,
    not the environment,
    because the `aws` job
    carries no environment and therefore presents `repo:Aquaticats/Monochromatic:ref:refs/heads/main`
    (second gate read,
    B1,
    from GitHub's OIDC reference):
    `"token.actions.githubusercontent.com:sub": "repo:Aquaticats/Monochromatic:ref:refs/heads/main"` together with
    `"token.actions.githubusercontent.com:job_workflow_ref":
    "Aquaticats/Monochromatic/.github/workflows/site-publish.yml@refs/heads/main"`.
    Corrected 2026-12-04:
    the subject is `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main`
    (section "Corrections from the first publish's `aws` job").
    The live role itself is created in step 8,
    after an agent has proven the same trust shape on a throwaway role,
    so the ordering is the second gate read's B1 as written:
    proven on a throwaway role before the live one exists.
    Check:
    `aws s3api head-bucket --bucket aquaticats-aquati-cat-site` answers with no error,
    and `aws iam list-open-id-connect-providers` names `token.actions.githubusercontent.com`.

8.  **Roles,
    and the throwaway access.**
    **once**,
    before the first live publish.
    Needs:
    the AWS console and the Fastly panel.
    Do,
    in this order,
    because the live role's trust shape is proven on throwaway resources first
    (second gate read,
    B1):

    1.  a throwaway bucket,
        a throwaway distribution and a throwaway Compute service,
        a role that reaches only the two AWS ones,
        with the same trust policy shape step 7 describes,
        and a Fastly token for that throwaway service only:
        the seventh round's answer is "an AWS role for one test bucket and one test distribution,
        and a Fastly token for one test service".
        The throwaway Compute service is deployed in this step too,
        with the app and the KV Store bound,
        because a content publish cannot create that binding (the vetting's condition 5).
    2.  let the agent assume that throwaway role and run the throwaway publishes of steps 9 and 10,
        which is what proves the subject and the `job_workflow_ref` of step 7 name what GitHub actually presents;
    3.  then create the live role with that proven trust and a policy limited to `s3:PutObject`,
        `s3:DeleteObject`,
        `s3:GetObject`,
        `s3:ListBucket` and `s3:AbortMultipartUpload` on the live bucket,
        because the publish reads
        objects back after the prune and rollback reads the `builds/` copies (second gate read,
        B7),
        and record its ARN in `vars.AWS_SITE_ROLE_ARN`;
    4.  the environment `site-publish` with the owner as required reviewer and "Prevent self-review" left off,
        because the owner is the only approver.

    Check:
    the agent's assume succeeds on the throwaway role and `aws s3 ls` lists the throwaway bucket and nothing else;
    a call against the live bucket from that role is refused;
    `aws iam get-role-policy` names the five live actions;
    and the throwaway Fastly token reaches the throwaway service and no other.
    The throwaway service itself answers its default domain with the publisher's own `Settings not found` error,
    which its source returns with status 500,
    and which is what a deployed service with a bound store answers before any content is published.
    The throwaway publish of step 10 turns that into a build id.
    The exact status and body a deployed Compute service returns for that error are unmeasured,
    which is what this check reads.
    The live role's own first assume is the first publish's `aws` job,
    because no dry run reaches it and the agent holds no live credentials (second gate read,
    B1).
    Then step 12 revokes the throwaway access and deletes the throwaway AWS resources.

9.  **CloudFront,
    throwaway distribution with the live policies.**
    Needs:
    the AWS console,
    and the test bucket and distribution of step 8.
    Do:
    duplicate the live distribution's settings into the throwaway one,
    swap its origin to the test bucket through OAC,
    attach the rewrite function,
    map only 404 to `/404.html`,
    turn compression on,
    and record the origin request policy it keeps.
    Then the agent runs
    `mise run //package/ssg/aquati.cat:publish:aws -- --build <id> --bucket <test bucket> --region <test region>`
    and `mise run //package/ssg/aquati.cat:publish:verify -- --base https://<test-domain> --build <id>`.
    The two overrides are load bearing:
    without them the task reads `vars.AWS_SITE_BUCKET` and writes the live bucket (Part 2 step 12).
    Check:
    every assertion passes,
    including the clean URL `/en/about`,
    the immutable header on the fingerprinted asset,
    `no-cache` on HTML,
    the 404 body,
    and the error header the mirror actually sends,
    which is measured here rather than assumed (second gate read,
    B9).
    Exit if the S3 origin refuses a forwarded `Host`:
    change the origin request policy to a managed one that
    withholds `Host` (`AllViewerExceptHostHeader` is the candidate),
    re-run the check,
    and if that still fails,
    stop and return to the owner,
    because a custom policy is not in the Free plan.

10. **Fastly:
    the live Compute service,
    and the agent's throwaway publish.**
    Needs:
    the Fastly control panel,
    and the throwaway service and token of step 8.
    Do:
    create the Compute service that will serve `fastly.aquati.cat`,
    a different service from the throwaway one of step 8,
    and let it keep its `*.edgecompute.app` default domain;
    record its name in the repository variable `vars.FASTLY_SERVICE`,
    because the `fastly` job reads it and step 18 makes this same service the live one;
    then the agent runs
    `mise run //package/ssg/aquati.cat:publish:fastly -- --build <id> --service <throwaway service>` with the
    throwaway token of step 8,
    and `mise run //package/ssg/aquati.cat:publish:verify -- --base https://<throwaway-service domain> --build <id>`.
    The `--service` override is load bearing:
    without it the task points the live service's collection,
    which holds nothing yet (Part 2 step 12).
    The live service is deployed in step 11 and not here,
    because the deploy needs the token step 11 makes,
    and because the first content publish may not run before that deploy (the vetting's condition 5).
    The check is one build id on the default domain,
    both content header classes,
    and `no-store` on a missing path,
    beside the error header that name sends,
    which `verify` reads on the origin alone (the second gate read's B9;
    Part 5 item 6 names what it sends for a request that does not accept HTML).
    The three classes are the app's own here for the first time on a real service,
    as Part 3 "The Fastly side" says.
    The live domain does not move in this step:
    step 18 moves it,
    after the first publish has written a collection a visitor can be served (second gate read,
    B8).

11. **The Fastly token and the app's deploy.**
    Needs:
    the Fastly panel,
    and a superuser account (only those create automation tokens,
    per Fastly's account-token page quoted in the proposal).
    The order is this:
    make an automation token limited to the one service,
    with `global` for publishing content and for activating a service version,
    and with `purge_select` for the purge;
    store it as `FASTLY_API_TOKEN`;
    then write the live service's id into the app's `fastly.toml` as `service_id`,
    and deploy the app once with that token.
    That is one deploy of the Wasm module and not one per publish,
    and it creates and binds the KV Store the app's `static-publish.rc.js` names,
    through the `[setup.kv_stores]` section the publisher's scaffolder writes into `fastly.toml`.
    A content publish cannot create that binding,
    and a content publish against a service without it writes a store no request reads (the vetting's condition 5
    and its disagreement 6).
    The checks are three:
    `gh secret list` names the token,
    the service's default domain answers the publisher's `Settings not found` error,
    and the first publish's `fastly` job then succeeds with that error replaced by a build id.
    That error is a deployed app with a bound store and nothing published yet,
    and the status and body the deployed service returns for it are what this step reads,
    because no run has seen them.

12. **Revoke the throwaway access.**
    **once**,
    as soon as the agent's throwaway runs of steps 9 and 10 pass.
    Needs:
    the AWS console and the Fastly panel.
    Do:
    delete the assume role and its credentials from step 8,
    and the test Fastly token from step 8;
    then delete the test bucket and the test distribution once their evidence is recorded.
    Keep the Compute service:
    it is the service step 18 moves `fastly.aquati.cat` onto,
    so it is the live one and not a throwaway,
    and its name is what `vars.FASTLY_SERVICE` holds.
    Check:
    the agent's old credentials answer `AccessDenied`,
    and `fastly` refuses the old test token.
    Nothing else of the throwaway set survives a successful first publish,
    so a later agent cannot publish to a live bucket or distribution by accident.

### Each publish

13. **Confirm the inputs.**
    Needs:
    nothing but a terminal.
    Do:
    confirm both PDFs landed (the resume over `public/resume-no-pii.pdf` and the CV at `public/cv-no-pii.pdf`,
    both after 2026-12-01),
    the content pass is merged,
    and `main` is pushed.
    The publish no longer waits for a resume:
    the final round of the decisions file drops that gate,
    and both files were supplied (`D7`,
    "The resume and CV the owner supplied").
    Check:
    `git rev-parse main` is the hash to publish,
    and `git log --format=%cI -- public/resume-no-pii.pdf public/cv-no-pii.pdf | head -2` names dates after 2026-12-01
    (`git log --oneline` prints no date,
    so it cannot make this check;
    second gate read,
    A4).

14. **Dispatch the publish.**
    Needs:
    the owner's GitHub session.
    Do:
    Actions,
    `site-publish`,
    Run workflow,
    `commit` = the hash,
    `dry-run` = false.
    One approval prompt appears,
    on the `release` job,
    and it is the only one:
    `build` and `sweep` write nothing,
    and `wait-origin`,
    `aws`,
    `fastly` and `verify` sit downstream of the approved job and need no approval of their own.
    Check:
    the `version` and `build` jobs print one build id,
    and `sweep` passes.

15. **Enable the origin's timer.**
    **the first publish only**,
    once the `release` job has finished and its release answers.
    Needs:
    the server's SSH and root,
    and the owner's GitHub session for the release check.
    Do:
    confirm the release exists before enabling anything:
    `gh release view --repo Aquaticats/aquati.cat-builds --json tagName --jq .tagName` names the build id.
    Then `systemctl --no-ask-password enable --now aquati.cat-sysupdate.timer`.
    The timer is enabled here and not in step 6 because a timer with no release fetches a 404 every five minutes,
    which is the state that made the earlier order's journal unreadable (second gate read,
    B5);
    waiting for the release job rather than approving it is what keeps that state from existing for even one tick.
    Check:
    `systemctl --no-ask-password is-enabled aquati.cat-sysupdate.timer` answers `enabled`,
    and `systemctl --no-ask-password list-timers aquati.cat-sysupdate.timer` names its next activation.
    If `wait-origin` gave up before this step ran,
    its 20 minutes are gone and no tick can rescue that run:
    start the unit by hand with `systemctl --no-ask-password start aquati.cat-sysupdate.service`,
    then re-dispatch the publish
    for the same commit,
    whose `wait-origin` then finds the build already installed and whose `aws` and `fastly` jobs
    write the mirrors steps 17 and 18 have been waiting for.
    Re-dispatching is a fresh run and writes the same build a second time,
    which is harmless:
    every key it writes already holds that build's bytes.

16. **Watch the origin.**
    Needs:
    nothing while the job passes,
    and the server's SSH for the two commands below,
    which only a failure needs.
    Do:
    nothing;
    `wait-origin` polls.
    Check:
    the job succeeds within 20 minutes,
    and `curl --silent https://aquati.cat/site-build.json | jq --raw-output .build` names the new version.
    The journal is also where a signature failure would show,
    which is step 3's second check.
    If it fails:
    the timer may be between ticks;
    check `systemctl --no-ask-password status aquati.cat-sysupdate.timer` and
    `journalctl --unit aquati.cat-sysupdate.service --since=-1h --lines=80`,
    and see Part 5 for the exits.
    If step 15 started the unit by hand,
    this step's journal read is where the version it wrote is named.

### After the first publish only

Steps 17 to 19 close the first publish:
17 and 18 point the two mirrors at the copies the first publish wrote,
and 19's manual four-name check is what then proves all four agree.
A later publish rewrites those copies through the
`aws` and `fastly` jobs and its `verify` job asserts all four names by itself,
so none of these steps runs again.

17. **CloudFront,
    live switch,
    with the old configuration saved.**
    Needs:
    the AWS console.
    Do:
    wait until the publish run's `aws` job has finished;
    the run's `verify` job then fails on this name,
    which is the expected failure of a first publish.
    Then `aws cloudfront get-distribution-config --id <id> > distribution-before.json` (keep the file and its `ETag`),
    then make the same four edits on the live distribution,
    then wait for the deployment to reach `Deployed`.
    The bucket holds a build by now:
    the `aws` job of the publish that just finished wrote it,
    so the two AWS names never answer an empty bucket (second gate read,
    B8).
    On later publishes the distribution is already this shape and this step does not run again.
    Check:
    `mise run //package/ssg/aquati.cat:publish:verify -- --build <id>
    --base https://amazon.aquati.cat --base https://mirror.amazon.aquati.cat` passes,
    and `dig +short amazon.aquati.cat` still answers CloudFront's addresses.
    Rollback:
    `aws cloudfront update-distribution --id <id> --if-match "<saved ETag>"
    --distribution-config file://distribution-before.json`,
    then wait for `Deployed`.
    Both AWS names answer from the old origin until this step,
    so a failure here costs those two names only.

18. **Fastly:
    move `fastly.aquati.cat` to the Compute service.**
    Needs:
    the Fastly control panel.
    Do,
    in this order:
    wait until the publish run's `fastly` job has finished,
    so the service holds this build's collection;
    save the current VCL service's active version number and the domain's configuration;
    then move `fastly.aquati.cat` to the Compute service of step 10 and confirm the certificate covers it.
    The service already holds a collection the publish wrote,
    so the name never answers empty
    (second gate read,
    B8),
    and it is no longer called throwaway once this step points the live name at it.
    On later publishes the name already points here and this step does not run again.
    Check:
    `curl --include https://fastly.aquati.cat/en/about` answers the page with `no-cache`,
    `curl --include https://fastly.aquati.cat/styles.ff45fb5dc8.css` answers `immutable`,
    `curl --include https://fastly.aquati.cat/en/no-such-page` answers 404 with the not-found body,
    and `mise run //package/ssg/aquati.cat:publish:verify -- --build <id> --base https://fastly.aquati.cat` passes.
    Rollback:
    point the domain back at the saved VCL service version.
    Whether the certificate carries over is **not checked** (Part 5).

19. **Read the check.**
    Needs:
    nothing.
    Do:
    read the `verify` job's output,
    one line per assertion,
    and then run `mise run //package/ssg/aquati.cat:publish:verify -- --build <id> --base https://aquati.cat
    --base https://amazon.aquati.cat --base https://mirror.amazon.aquati.cat --base https://fastly.aquati.cat`
    once steps 17 and 18 have moved both mirrors.
    That second run is the first publish's real four-name check:
    the job of step 14 ran while the two mirrors still answered from their old origins,
    so it failed on those names by design (second gate read,
    B8).
    Check:
    four names,
    one build id,
    six routes,
    the two content header classes,
    one 404,
    and `no-store` on the origin alone.
    If one name differs:
    roll it back by Part 3's rollback for that name,
    then re-dispatch for the previous commit.

20. **After the first publish only:
    retire the seed and the old tree.**
    Needs:
    the server's SSH,
    root.
    Do,
    once `current` has served a real build for a week:
    `readlink /srv/aquati.cat/releases/current` names a real build (not the seed),
    then `rm --recursive --force /srv/aquati.cat/releases/aquati.cat_0.0.0-seed`,
    then `rm --recursive --force /srv/ssg-test`.
    The seed goes because it holds an `InstancesMax` slot until it is pruned as the oldest version,
    so leaving it costs one of the three versions a rollback can reach,
    and the title of this step names both things it retires (consolidated-design read,
    L8).
    Check:
    `ls /srv/aquati.cat/releases` lists only real `aquati.cat_*` version directories and `current`,
    and `<the path step 4 printed> --definitions=/etc/sysupdate.d list` no longer names the seed.

21. **Renew the signing key.**
    **every two years.**
    Needs:
    the owner's workstation and the server's SSH.
    Do:
    re-import the secret key from the copy step 3 kept,
    into a fresh `GNUPGHOME`
    (`gpg --batch --import` on that file),
    then `gpg --quick-set-expire "$FINGERPRINT" 2y` and re-export the public key over both files on the server,
    as step 3 does.
    The secret key is not regenerated:
    a new key would need every file of the builds repository signed again,
    which immutable releases forbid (second gate read,
    B3).
    Check:
    both `gpg --no-default-keyring --keyring <file> --verify` lines answer "Good signature" again,
    and the first publish after the renewal installs with no signature failure in its journal.
    The issue opened in step 3 names this date,
    so the step is found before the key expires rather than after
    (second gate read,
    B3:
    an expired key stops every install with no build arriving).

## Part 5: what is not known yet, and who finds it out

Each item states the question,
who answers it,
the check that answers it,
and the exit if the answer is no.
One item of the original list is gone because a source answered it:
the design asked whether the owner may approve a run they dispatched,
and GitHub's "Deployments and
environments" page answers that an environment permits self-approval unless it enables "Prevent self-review"
(consolidated-design read,
L10).
The environment therefore leaves that rule off,
and the workflow section states it as fact rather than a question.
A second item is answered and stays in the list under its own number,
because the vetting of the Fastly publisher cites it by that number (item 6 below).

1.  **Does the server have `systemd-sysupdate` at 251 or later,
    and does our transfer file parse?**
    Owner,
    runbook steps 4 and 5.
    Check:
    the binary's full path,
    its `--version`,
    and its `list` naming no candidate
    before the first release exists.
    Exit if the version is older:
    the distro's systemd is upgraded,
    and if it cannot be,
    the design stops and returns to the owner,
    because the alternative is a program of ours on the server,
    which `D8` rules out.
    Answered 2026-12-04:
    Ubuntu 24.04,
    whose systemd is 255,
    with the binary at `/usr/lib/systemd/systemd-sysupdate`;
    the file parses there only under a `.conf` name
    (section "Corrections from the owner's Ubuntu 24.04 server").

2.  **Does the server reach GitHub's release downloads,
    redirect included?**
    Owner,
    runbook step 4.
    Check:
    the `curl --location` line and its `remote_ip`.
    Exit if not:
    an agent widens `hetzner.tf` in a commit and the owner applies it (`D7`);
    if the range cannot be expressed there,
    the design stops.

3.  **Does the CloudFront distribution,
    on the Free plan,
    accept a private S3 origin while its origin request policy forwards the viewer's `Host`?**
    Owner and agent,
    runbook step 9,
    on a throwaway distribution.
    Check:
    the check passes on the test domain.
    Exit if not:
    switch the origin request policy to the managed `AllViewerExceptHostHeader` and repeat;
    if that fails too,
    stop and return to the owner,
    because a custom policy is outside the Free plan.

4.  **Does `fastly.aquati.cat`'s certificate carry over to a Compute service?**
    Owner,
    runbook step 18.
    Check:
    `curl` against the moved name validates the chain
    (`curl --verbose https://fastly.aquati.cat/ 2>&1 | grep -E 'subject|issuer|SSL certificate verify'`).
    Exit if not:
    issue a new certificate for the name through the same authority,
    or keep the VCL service and serve its own copy from Object Storage instead,
    which returns to the owner for the add-on's price.

5.  **Does the Fastly static publisher pass the repository's technology vetting and does the owner adopt it?**
    The record exists and recommends it at three pinned versions with seven conditions (Part 2 step 11).
    The pass is that record's verdict and not this design's,
    so what is open is the owner's adoption of it.
    Exit if it is not adopted:
    the VCL plus Object Storage route and its price return to the owner as a question.

6.  **Closed by the vetting on the not-found page and on `autoIndex` for `/en`.**
    The publisher does serve the not-found page to a request that accepts HTML and does not to one that sends
    `Accept: image/*`,
    and `autoIndex` does resolve `/en` to `en/index.html`.
    The vetting measured both under Fastly's local Compute server on this build's layout:
    `/en` and `/en/` answer the index file,
    `/missing-page` answers 404 with the not-found page,
    and a request for a missing image answers 404 with nine bytes of plain text,
    as that record's serving section says.
    The number stays 6 because the vetting cites this item by it.
    One difference from the origin stays open for the owner,
    because the origin's `handle_errors` answers the site's not-found page for an error of any kind,
    whereas the Fastly service answers nine bytes of plain text to a request that does not accept HTML.
    The owner accepts that difference or asks for app code that closes it,
    which is a new code path and returns to the owner as a design change.
    The confirmation on a real service is the throwaway domain of runbook step 10:
    `curl --include https://<test-domain>/en`,
    and the same request for a missing image at that domain.

7.  **Does Caddy 2.11 follow a symlinked document root?**
    Whoever runs runbook step 6.
    Check:
    the `curl` for `/` answers the seed's homepage.
    Exit if not:
    point `root` at the version directory named by `systemd-sysupdate`'s newest version through a small path,
    which is a change to the block and returns to the owner.

8.  **Does GitHub throttle a `releases/latest/download` fetch repeated every five minutes?**
    Owner,
    in the first week,
    from the server's journal.
    Check:
    `journalctl --unit aquati.cat-sysupdate.service --since=-7d --lines=200` shows no HTTP 429 and no failed fetch.
    Exit if it does:
    lengthen `OnUnitActiveSec` to 15 minutes,
    which is a one-line change to the timer,
    and the check's deadline grows with it.

9.  **Does the privacy line mention the one storage key the theme toggle writes?**
    The owner,
    as a content question.
    `D6` decided the toggle remembers its choice in `localStorage`,
    so the choice is not open;
    what is open is the privacy note,
    which mentions no storage while the site sets no cookie
    (second gate read,
    A3:
    the earlier item re-asked a settled decision).
    Check:
    the owner's answer.
    Exit if the note must not name it:
    the key stays and the sentence is left out,
    since the value is the reader's own choice and holds nothing about them.

10. **Does the version string our release uses count as a valid version for `@v`?**
    Owner,
    runbook step 5's `list` once a release exists,
    and step 16's journal.
    Exit if not:
    a plain numeric version (`<yyyymmddHHMMSS>`) with the commit hash in the release notes instead of the file name,
    which needs no change to the transfer file.

## What this design could not check

- **The Caddy block in a response.**
  This was the design's largest hole and it is closed by a measurement,
  not by an argument.
  The design was written without one because its own probe never returned.
  The consolidated-design read served the block from a throwaway `dist/` on loopback with Caddy 2.11.9
  and read back every class Part 1 promises,
  in `keep/caddy-response-probe-new-block.txt` of
  `~/temp/agent/ssg-aquati-cat-site-update-consolidated-design-cross-vendor-review-2026-12-03-scratch/`,
  beside `caddy-response-probe-without-route.txt` (what `route` buys) and
  `caddy-response-probe-todays-block.txt` (today's file reproduced).
  Those files expire a day after their last change,
  so what lasts is `test:caddy-block`,
  which must be shown red on the old block first.
  The mending run's own contribution is the stand-in's shape:
  `caddy adapt` of the block with a file named exactly `tls13` holding a multi-line `tls { protocols tls1.3 }` exits 0,
  and the one-line form exits 1
  (Part 2 step 8).
- **The Caddy block against the server's own file.**
  Still unchecked,
  and uncheckable from here:
  nobody can read the server's Caddyfile.
  The runbook's paste step ends with the four `curl` checks of step 6,
  and the publish's `verify` job fails if the paste was not made.
- **Anything on AWS,
  Fastly,
  the Hetzner server or DNS.**
  No call was made.
  Every statement about them rests on the repository's records and the providers' documentation,
  and the runbook's checks are what turn them into facts.
- The Fastly static publisher on a deployed service stays unchecked.
  The vetting read the package's source at 8.1.1,
  served this build's layout under Fastly's local Compute server,
  and called no Fastly account,
  so its measurements answer every serving question this design asks and none about a deployed service.
  The deploy of the Wasm module,
  the KV Store binding,
  the purge,
  the request-time read count and the response cache on a real POP are unmeasured.
  The throwaway service of Part 2 step 12 and runbook step 10 is where they become measurements.
- How the app's header stamp reaches a real response is unchecked.
  Neither the vetting nor this run set `Cache-Control` on the response the publisher returns and read it back,
  because neither wrote that code,
  so how the header reaches a real response is the producer's source and an inference from it.
  `test:fastly-serve` is the control that settles it,
  and it must be shown red on an app without the stamp first.
- The publisher's configuration keys against this app are unexercised.
  They are taken from the vetting's source audit of 8.1.1 and from that package's `README.md` at the same tag,
  which is the installed producer's own text,
  and no run has loaded them into an app of ours.
- **The `systemd-sysupdate` verb and unit file names.**
  From `systemd-sysupdate(8)`,
  which this run did not read;
  `sysupdate.d(5)` was read whole.
- **`tar`'s determinism flags on the runner.**
  `--sort=name`,
  `--owner`,
  `--group`,
  `--numeric-owner` are GNU tar's own options;
  the build job prints `tar --version` so the first publish records which tar produced the archive.
- **The survey's own limits**,
  which carry into this design's defect list:
  no Firefox,
  no keyboard or focus pass,
  no widths between 320 and 1280,
  no print layout,
  and 42 external links listed but never fetched
  (survey,
  "What I could not do").
  A fresh count of this worktree's `dist/` finds 40 distinct off-site links (Part 2 step 13's control),
  so the survey's 42 counts a different set,
  and the sweep fetches what `dist/` holds rather than either number.

## Where this design disagrees

Each item is reported,
never silently changed.

1.  **The decisions file names the wrong commit for the line wrapping.**
    `D7` says a checked-in skip list names "the bulk rename `ece5b7553f` and the line-wrapping commit `72c435aedf`",
    and the adopted fixes say "The line-wrapping tool behind `72c435aedf` is named and fixed".
    Measured:
    `72c435aedf` changed one file,
    `package/ssg/aquati.cat/README.md`
    (`git show --stat 72c435aedf`),
    and the broken content lines come from `f096c5f4a9` and `503a2ce20e`
    (`git blame` on `magicbread.mdx:70-71` and `link-vs-button-quiz.mdx:16-17`).
    The tool is real and is the lint rule (`markdown/semantic-line-breaks`,
    break points at `package/linter/monochromatic-lint/src/markdown_break_points.rs:75-77`);
    the commit hash in the decision is not the one that did the damage.
    This design names the rule and lists the two commits,
    and keeps `72c435aedf` in the list only because a README rewrap in a listed commit costs nothing.
    The decision as written would have sent the fix to the wrong file.
    The decisions file recorded the same correction on 2026-12-03T01:27-05:00,
    so this item is closed and the code shaped by the measurement above is unchanged by it.

2.  **The five-minute interval's stated reason does not hold as stated.**
    The decisions file justified five minutes by keeping unauthenticated GitHub API reads inside the hourly
    limit for one address.
    `systemd-sysupdate` fetches `https://github.com/.../releases/latest/download/SHA256SUMS`
    and its neighbours,
    which are `github.com` web paths,
    not `api.github.com` calls,
    so the 60-an-hour API limit does not apply to them (`sysupdate.d(5)`,
    `[Source] Path=`).
    The decisions file corrected that reason on 2026-12-03T01:27-05:00 and kept the interval as adopted without a
    question,
    open to veto,
    so this item is closed and what remains to watch is download throttling,
    which Part 5 item 8 measures.

3.  **`InstancesMax=` cannot express "keep no old copies".**
    `D8` lists `InstancesMax=` "for old copies" without a value.
    The setting's floor is 2 and a smaller value is bumped with a warning (`src/sysupdate/sysupdate-transfer.c:239`),
    so the smallest possible number of concurrent versions is two,
    and a rollback target always costs disk.
    This design picks 3 and says why.

4.  **The riskiest step is not the one the brief named.**
    The brief's reading put the CloudFront origin swap and the `fastly.aquati.cat` move first.
    This design keeps both behind a throwaway test and a saved configuration,
    and adds a third:
    the first publish is also the first exercise of five one-time steps at once
    (builds repository,
    signing key,
    transfer file,
    timer,
    Caddy block),
    and its failure mode is a live site
    that is down or split rather than a publish that waits.
    That is why the origin is seeded before the block is pasted (runbook step 6) and why the mirrors are written
    only after the origin answers (Part 3).

5.  **The brief's reading of the `.transfer` file is right,
    with two qualifications**,
    recorded under "The server's `.transfer` file" above:
    the signature file must sit beside the manifest for `Verify=yes`,
    and the rollback target only exists from the second publish on.

6.  **`D9`'s wording about the redirect is incomplete.**
    It records that GitHub's release downloads resolved into `185.199.108.0/22`,
    which is the redirect's target.
    The first hop is `github.com` itself,
    which resolves elsewhere:
    this run did not refetch GitHub's published address list,
    so the claim that its range is inside one of the lists `hetzner.tf:360-367` reads is not checked here.
    Both hops must be reachable,
    which is why the runbook's `curl` uses `--location` and prints the
    `remote_ip` it ended at rather than testing one address.

7.  **The resume gate is gone,
    and the decision that dropped it is the owner's.**
    `D4` said the publish at the end waits for the new resume PDF,
    and this design implemented that wait as a `resume-pdf-sha256` input and a failing step,
    which the second gate read named as a veto-open choice.
    The final round of the decisions file drops the gate on 2026-12-03,
    and both PDFs were supplied the day before,
    so the input is removed from the workflow,
    the runbook and every reference to it,
    and no later text waits for a document that already exists.

## Facts, assumptions and limits

Facts,
read or measured:

- `main` and the live site differ:
  the live homepage answered `Last-Modified: Tue, 12 May 2026 18:15:37 GMT`
  (decisions file,
  measured).
- The live origin sends no `Cache-Control` on `/`,
  `/en/about`,
  `/en/about.html` or a fingerprinted asset,
  and answers a missing page with an empty 404 (proposal,
  measured).
- The repository's own `Caddyfile:9-10` cannot send `no-cache` on a clean URL,
  because its header route runs
  before the `try_files` rewrite (caddy v2.11.9;
  the consolidated-design read's `keep/caddy-response-probe-todays-block.txt`,
  and this run's `caddy adapt`).
- A missing fingerprinted asset answers 404 **with** the one-year immutable header,
  from the same file
  (same file).
- `handle_errors { rewrite * /404.html; file_server }` answers 404 with that body,
  and the new block answers `no-cache`,
  `immutable` and `no-store` in the classes Part 1 names
  (the consolidated-design read's `keep/caddy-response-probe-new-block.txt`).
- A zstd request against that block answers `Content-Encoding: zstd` with `Content-Type: text/html; charset=utf-8`
  (the consolidated-design read's `keep/caddy-response-probe-zstd-encoding-header.txt`).
- The build's `dist/` holds 161 distinct hrefs,
  40 of them off-site
  (the consolidated-design read's `keep/external-links-in-dist-2026-12-03.txt`,
  counted again by this run:
  the site's four hostnames removed,
  `sort --unique`,
  40).
- The build is 432 files,
  245 without a `.zst` companion,
  about 9.3 MB compressed (proposal,
  measured).
- `dist/404.html` does not exist in this worktree (`ls package/ssg/aquati.cat/dist/404.html`:
  no such file),
  and the build writes it only after Part 2 step 4.
- The release workflow in this repository states immutable releases and one-shot creation
  (`.github/workflows/ide-release.yml:15`,
  `:614-616`,
  `:745-755`),
  and `gh release create --help` states that
  assets are uploaded while the release is still a draft and published at the end.
- The server's firewall builds its allowlist from GitHub's `hooks`,
  `web`,
  `api`,
  `git`,
  `packages`,
  `importer` and `actions` lists and widens them to a `/12` (`package/config/tofu/hetzner.tf:360-367`,
  `:588-590`).
- `systemd-sysupdate` reads the version list from `Path=` + `/SHA256SUMS`,
  verifies `SHA256SUMS.gpg` against the system keyring,
  which is `/etc/systemd/import-pubring.gpg` before systemd 258 and
  `/etc/systemd/import-pubring.pgp` first from 258 on (second gate read,
  B2,
  from the root `meson.build` and NEWS),
  requires `@v` in both match patterns,
  keeps `InstancesMax` versions,
  and writes `CurrentSymlink=` last (`sysupdate.d(5)`,
  read whole this run).
- Versions are ordered with `strverscmp_improved` (`src/sysupdate/sysupdate-resource.c:1067`).
- The publisher at 8.1.1 sends no `Cache-Control` on the HTML,
  on the feeds,
  on the search index or on the manifest,
  it sends `max-age=31536000` without `public` or `immutable` on a file its `server.staticItems` matches,
  and it sends `no-store` on its not-found response,
  measured under Fastly's local Compute server on this build's `dist/` (the vetting record,
  which kept every response header it read in files that expire a day after their last change).
- The same publisher indexes 432 files and 706 variants of this build with no filter,
  and 246 files and 519 variants with `.zst` excluded.
  The 432 are the build's 245 files without a companion plus its 187 `.zst` companions,
  and the 246 are those 245 plus the stand-in `/404.html` the probe wrote,
  because the build has no not-found page until Part 2 step 4 adds one (same record).
- The same publisher's `clean` help says it must not run while a publish can run for the same storage,
  because it can delete files a publish uses before that publish writes its index (its `clean.ts` at 8.1.1).
- The same publisher's default collection never expires,
  and a `publish-content` run prints
  "Expiration time not enforced for default collection" (its `README.md` and `publish-content.ts` at 8.1.1).

Assumptions,
not verified by a run:

- That an S3 REST origin behind OAC accepts the live origin request policy's forwarded `Host`.
- That `fastly.aquati.cat`'s certificate carries to a Compute service.
- That the static publisher's `notFoundPageFile` and `autoIndex` behave for this layout as its README describes,
  which the vetting measured on this build under Fastly's local Compute server (Part 5 item 6).
- That a `Cache-Control` value set on the response the publisher returns is the header the service sends,
  and that leaving the publisher's response cache off keeps it so,
  which no run has checked and which `test:fastly-serve` settles.
- That the first deploy creates and binds the KV Store the app's `[setup.kv_stores]` section names,
  which is what the publisher's scaffolder writes into `fastly.toml`,
  and which no run has done.
  Runbook step 11's 500 check is what proves it.
- That Caddy 2.11 follows a symlinked `root`.
- That `systemd-sysupdate`'s `update` verb and our unit names are what `systemd-sysupdate(8)` says.
- That the runner has `podman`,
  which Part 2 step 8's `test:caddy-block` needs to serve the block at its own root
  path with the shipped lines unchanged.
- That the seed directory name `aquati.cat_0.0.0-seed` satisfies the `@v` wildcard and sorts oldest.

Limits:

- The cost statements are the providers' published free allowances,
  not an invoice.
- Nothing here was applied to any live resource,
  and no credential was used.
- The two mirrors' upload paths are specified to the level a builder needs,
  which is `aws s3 cp` with per-file metadata for CloudFront,
  and the `live` collection a Fastly publish writes.
  They are not specified to the level of a written program,
  because the uploader is Part 2 step 10's work.

## References

- The owner's decisions:
  `package/ssg/aquati.cat/TODO.site-update-decisions-and-open-questions.md`.
- The superseded research:
  `package/ssg/aquati.cat/PROPOSAL.deploy-to-the-origin-and-both-mirrors.md` at `e7ba82900d`.
- The defect survey:
  `package/ssg/aquati.cat/SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`.
- The two design reviews:
  `package/ssg/aquati.cat/REVIEW.site-update-design-gate-read-on-sonnet-2026-12-02.md`
  and `package/ssg/aquati.cat/REVIEW.site-update-design-cross-vendor-read-on-deepseek-2026-12-02.md`.
- The read this document is mended for:
  `package/ssg/aquati.cat/REVIEW.site-update-consolidated-design-cross-vendor-read-on-deepseek-2026-12-03.md`.
- The second gate read whose corrections are folded in:
  `package/ssg/aquati.cat/REVIEW.site-update-mended-design-gate-read-on-sonnet-2026-12-03.md`.
- The vetting of the Fastly static publisher whose findings are folded in:
  `package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`,
  which is unapproved.
- `systemd-sysupdate` transfer files:
  [sysupdate.d(5)](https://www.freedesktop.org/software/systemd/man/latest/sysupdate.d.html).
- GitHub release download URLs:
  [Linking to releases](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases).
- GitHub release asset limit:
  [About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).
- AWS federation through OIDC:
  [Configuring OpenID Connect in Amazon Web Services][oidc-aws].
- The package's own records:
  `package/ssg/aquati.cat/README.md`,
  `package/ssg/aquati.cat/Caddyfile`,
  `package/ssg/aquati.cat/mise.toml`,
  `package/ssg/aquati.cat/cloudfront/README.md`,
  `package/config/tofu/hetzner.tf`,
  `.github/workflows/ide-release.yml`,
  `doc/troubleshooting/fastly-api-reads-report-live-resources-absent.md`.
- The lint rule:
  `package/linter/monochromatic-lint/src/markdown_break_points.rs`,
  `package/linter/monochromatic-lint/src/markdown_semantic_breaks.rs`,
  `monochromatic-lint.config.jsonc:258-266`.

[oidc-aws]: https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws
[decision-ninth]:
  TODO.site-update-decisions-and-open-questions.md#decisions-of-the-ninth-round-on-where-the-server-reads-builds
