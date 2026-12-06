# The publish tasks

**Unapproved and non-final.**
The site-update design it implements
(`../DESIGN.site-update-of-2026-12.md`,
Part 2 step 8 and Part 3) is itself unapproved,
and no task here has been run against a live resource.

Five `mise` tasks write and check one build of the site.
They are TypeScript run through `mise` (`AGENTS.md` rule `CM3`),
and every one of them is driven by the tests beside them:
no test reaches AWS,
Fastly,
CloudFront or the network beyond a server the test itself starts on loopback.

## `publish:manifest -- --build <id>`

Walks `dist/` once and writes `dist/site-build.json`:
one entry per file a visitor is served,
with its SHA-256,
its size,
its content type and its cache class.

- `--build` is the one string the release,
  the manifest and every check carry.
  The stamp step of the workflow's `build` job writes it,
  and nothing here derives a version from a second clock.
- `--commit` overrides the commit recorded;
  the default is `git rev-parse HEAD` in this package.
- `--dist` and `--content` name another tree,
  for a build made somewhere else.

What the manifest leaves out,
and why,
is stated in `../src/build/publish-manifest.ts`:
a `.zst` companion (the origin's `precompressed` picks it for a request that accepts `zstd`,
and no visitor asks for one by name),
`site-build.json` itself (it lists every file but not itself),
and the package's own built artifact under `final/`.

## `publish:verify -- --build <id> --base <url> [--base <url> ...]`

Asks every named base for its build manifest,
for the routes the design names plus two tag pages taken from the manifest,
for one fingerprinted asset the root page names,
and for a missing path,
and then for the two answers only the origin can give:
the error page's `no-store` class,
and one request that accepts `zstd` coming back compressed.
It prints one line per assertion and fails only after every assertion has been reported.

- `--origin` names the base whose error response and compressed answer are asserted.
  It defaults to the first `--base`,
  because the mirrors set headers per object and compress on their own,
  so what each of them sends is measured on the throwaway copies instead.
- `--mirrors-only` says no base is the origin,
  for a run whose bases are mirrors alone:
  every assertion a mirror can pass is made,
  and neither origin-only line is.
  The first `--base` is then the base every other base's build id and per-file digests are compared with,
  which an origin run reads from `--origin`.
  It cannot be given beside `--origin`,
  which names one base as the origin:
  the two say opposite things,
  and that refusal is what keeps a typo in `--origin` loud.
- `--timeout` sets the deadline for one request,
  in milliseconds.
  The default is `REMOTE_REQUEST_TIMEOUT_MS`,
  taken from the runbook's own `curl --max-time 20`.
- Bodies are compared **decoded**:
  every content request asks for `Accept-Encoding: identity` and is compared against the file's own digest,
  because the three edges encode differently.

## `publish:verify -- --only-content`

No request at all:
it asserts the content tree alone,
which is the rule an update of the pages must keep,
that every English post has a Catalan sibling with the same slug.
One page is exempt by name,
with its reason beside it in `verify-content.ts`,
because the owner's decisions file keeps `guess-the-tagline` English-only.
The exemption is itself checked,
so a list entry whose page is gone fails the run.

## `publish:aws -- --build <id> --bucket <bucket> --release-assets <dir> [--rewrite-all]`

Writes one build to the S3 bucket CloudFront reads,
in this order:

1.  list the bucket's keys,
    and read the bucket's own `site-build.json` when it holds one and `--rewrite-all` is absent;
2.  upload every file the manifest names whose digest,
    content type or cache class differs from that manifest's entry
    (every file with `--rewrite-all` or when the bucket has no manifest),
    with `--cache-control` and `--content-type` from its own entry,
    as many at once as the runner has processors;
3.  copy the release's three assets (`aquati.cat_<build>.tar`,
    `SHA256SUMS`,
    `SHA256SUMS.gpg`) and the dist manifest into `builds/<build>/`,
    which is the rollback copy;
4.  prune every key under the bucket's root that the new manifest does not name,
    skipping `site-build.json` and the `builds/` prefix;
5.  write `site-build.json` **last**,
    because the manifest has no entry for itself
    and a prune after the write would delete the file it was read from;
6.  read `builds/<build>/SHA256SUMS` and `site-build.json` back with `head-object`,
    and fail if either is gone.

Skipping unchanged files is the owner's choice of 2026-12-06
("Skip unchanged,
rewrite on request (Recommended)"):
two publishes with no content change had all 237 files identical.
The bucket's manifest is the last complete publish's,
so an object changed in the bucket outside a publish,
or by a publish that failed before writing its manifest and then reverted by the next build,
stays until its file changes;
the workflow's `rewrite-all` input passes `--rewrite-all` and sends every file.
A bucket manifest this code cannot read stops the publish before any upload,
naming `--rewrite-all`.

**`--release-assets` is required,
and that is a seam the design left open.**
Step 6 names `builds/<build>/SHA256SUMS`,
which only the release's own assets provide,
so the caller places those three files in a directory before this task runs.
The workflow's `release` job uploads them as the `site-release-assets` workflow artifact,
and its `aws` job downloads that artifact to `release-assets/` under the workspace root and passes that absolute path,
because a relative one is resolved against this package.
A person running the task by hand fills the directory the same way.
Nothing here reaches GitHub itself.

The bucket comes from the caller too:
the workflow passes `vars.AWS_SITE_BUCKET` as `--bucket` and sets `AWS_REGION` for the CLI,
and both overrides Part 2 step 12 needs are those same options pointed at a throwaway bucket.
`--region` is accepted
and validated,
but every `aws` call reads its region from the environment the caller set up.

## `publish:cloudfront-function`

Renders `../cloudfront/clean-url-rewrite.js` from
`../cloudfront/clean-url-rewrite.template.js` and the languages the content tree holds.
The rendered file is what a person pastes into the distribution,
so it is a build output and never edited by hand:
`test:cloudfront-function` fails when the two disagree,
which is what makes a language added to the content reach the distribution in the same publish.

## `publish:fastly -- --build <id> [--service <id>] [--local]`

Publishes `dist/` into the Fastly KV Store as a collection named for the build,
promotes that collection to `live`,
then deletes the collections that expired.
The three steps run inside one program,
`fastly-task.ts`,
because the publisher's own `clean` must never run beside a publish.
`--service` names the Fastly service to purge and defaults to the repository variable `FASTLY_SERVICE`;
`--local` rehearses against the simulated store instead of the KV Store.
The app and its tests are `../fastly-serve/`,
whose README holds the detail.

## What these tasks do not do

- The Fastly Compute app itself is `../fastly-serve/`,
  and the local serve that reads the three cache classes back is that app's own suite.
- Nothing here rolls a name back.
  Part 3's rollback is `publish:aws -- --build
  <older>` against the rollback copy this task writes,
  plus a symlink move on the server for the origin;
  the older build's files have to be fetched into a `dist/` first,
  which no task here does.
- No task makes a live call in a test,
  and no task was run against a live resource in this round.
