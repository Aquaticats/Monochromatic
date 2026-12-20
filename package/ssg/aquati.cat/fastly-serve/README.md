# The Fastly mirror's Compute app

**Unapproved and non-final.**
Nothing here was deployed to a Fastly service,
and the workflow that publishes it was never dispatched.

This is the Compute app behind `fastly.aquati.cat`:
Fastly's static publisher serving this site's build out of a KV Store.
One publish writes a new named collection and promotes it to `live`,
so publishing content redeploys nothing and the previous collection is the rollback.
Design and decisions:
`package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md` ("The Fastly side",
Part 2 step 10,
Part 3) and `package/ssg/aquati.cat/TODO.site-update-decisions-and-open-questions.md` (fifth and sixth rounds).

## What is pinned, and why

Three packages,
pinned exactly rather than with a caret,
because the technology vetting approved these three versions and
the design's control compares them to what pnpm installs
(`package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`,
"Recommendation",
condition 1):

- `@fastly/compute-js-static-publish` 8.1.1,
  MIT,
  the server and its publish CLI;
- `@fastly/js-compute` 4.4.2,
  Apache-2.0,
  the runtime the app is compiled against;
- `@fastly/cli` 17.2.0,
  needed only to deploy the app,
  which is the owner's runbook step.

The versions themselves live in `pnpm-workspace.yaml`'s catalog,
which is the only place this repository writes a version;
`package.json` reads `catalog:`.
This app is a pnpm workspace member so that CI's one frozen install brings the publisher's CLI with it.

`@fastly/js-compute` 4.4.2 brings `@bytecodealliance/weval`,
which it asks for as `^0.5.1`.
The dependency update resolves weval 0.5.2,
published 2026-12-17T18:11:20.949Z.
weval 0.5.2 reads the tar.xz release asset through `@napi-rs/tar`
(`package/archive.js:4` and `:9`),
not node-tar,
so `pnpm-workspace.yaml` holds no node-tar override or patch for it.
The earlier node-tar 8 override and patch for weval 0.5.1,
and the build that measured them on 2026-12-03,
are recorded in
`doc/troubleshooting/node-tar-8-extract-is-async-and-weval-calls-it-as-a-stream.md`.

## The cache classes, which the publisher cannot send

Measured under Fastly's local Compute server on this site's own `dist/`,
the publisher sends no `Cache-Control` at all on HTML,
feeds,
the search index and the manifest,
`max-age=31536000` without `public` or `immutable` on a static item,
and `no-store` on an error (the vetting,
"What the configuration can and cannot express").
`src/cache-header-class.js` sets the three values the design promises ("The cache headers the README promises"),
and `src/index.js` puts them on every response:

- a request path matching `\.[0-9a-f]{10}\.` answers `public, max-age=31536000, immutable`;
- every other file answers `no-cache`;
- an error keeps the publisher's own `no-store`,
  so a missing fingerprinted asset is never pinnable for a year.

A 304 carries the class of the 200 it replaces,
because RFC 9110's section 15.4.5 lists `Cache-Control` among the headers a 304 must carry,
and the publisher drops every override it is given on a 304.

`src/cache-header-class.unit.test.ts` is the control,
run by `pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.unit`.

## What the publish excludes, and what it names

`publish-content.config.js` carries the vetting's other conditions:

- `.zst` companions are left out (condition 2).
  The origin's Caddy serves them through `precompressed`;
  a KV Store that held them would serve 187 public `application/octet-stream` URLs of double-compressed copies,
  and hold 187 more items.
  Measured on this site's `dist/`:
  246 files are indexed and no `.zst` key is written,
  where the default configuration indexes 432.
- `.webmanifest` answers `application/manifest+json` and `.mdx` answers `text/markdown; charset=utf-8` (condition 3),
  where the publisher's own table stops and answers `application/octet-stream` for both.
- `/404.html` is published as a hidden file and named as the not-found page,
  so no path answers it as a page of its own
  and every path no file matches answers it with status 404.

## A publish, and the cleanup

`pants --no-pantsd run //package/ssg/aquati.cat:publish.fastly -- --build <id>` runs three steps of the publisher's CLI,
one after another:

1. `publish-content --collection-name=<id with dashes> --expires-in=30d` writes a new collection named for the build.
   Visitors still get `live`,
   so the old build serves until step 2 lands.
2. `collections promote --collection-name=<that> --to=live --expires-never` copies it onto `live` and purges the service's
   cached responses for it.
3. `clean --delete-expired-collections` deletes the collections whose expiry passed and the stored files no kept
   collection references.
   The tool's own help says not to run it while a publish can run against the same storage,
   which
   is why it is this task's last step and why the workflow's `site-publish` concurrency group holds one publish at a time
   (condition 4).

The 30 days is the rollback window:
while a build's collection exists,
`publish:fastly -- --build <older>` promotes it again.
After that,
every build is still in the builds repository,
so a rollback republishes from that release instead.

`--local` writes the simulated store under `compute-js/static-publisher/` and skips the purge,
which rehearses the whole task with no token and no network.

## What was run, and what was not

Run on 2026-12-03,
in a copy of this folder outside the checkout,
with `npm install --ignore-scripts` so the install
matched what pnpm does here (`allowBuilds` does not name `@fastly/js-compute`,
whose postinstall only fetches a wasmtime binary for local testing):

- `npm run build` compiled `bin/main.wasm` (17,500,434 bytes) from `src/index.js` with no build script run.
- `publish-content --local`,
  then `collections promote --local`,
  then `clean --delete-expired-collections --local`,
  over this site's real `dist/`:
  246 files indexed,
  no `.zst` key,
  `application/manifest+json` for the manifest,
  and the not-found page named once `dist/404.html` existed.
- `fastly compute serve` on that store,
  asked with `curl`:
  `/`,
  `/en`,
  `/en/`,
  `/en/about`,
  `/en/about.html`,
  `/ca`,
  `/en/rss.xml`,
  `/pagefind/pagefind-entry.json`,
  `/manifest.webmanifest` and `/site-build.json` answered `no-cache`;
  `/styles.ff45fb5dc8.css` answered `public, max-age=31536000, immutable`;
  a revalidation of either answered 304 with
  that same class;
  `/missing-page`,
  `/404.html` and `/missing.aaaaaaaaaa.css` answered 404 with `no-store` and the not-found page's body.

Not run:
a deploy to any Fastly service,
a publish against a real KV Store,
a purge,
the certificate and domain move,
and the request-time reads a deployed service makes.
This app has never been compiled by the pinned runtime on the runner the workflow uses.

## Not proven here

- That a Compute service enforces the KV Store's expiry,
  which the local store only records:
  "Expiration time not enforced for default collection" is the publisher's own note for `live`.
- The 50 ms CPU budget per request against a cold request that reads settings,
  the index and a large image (the vetting's open item).
