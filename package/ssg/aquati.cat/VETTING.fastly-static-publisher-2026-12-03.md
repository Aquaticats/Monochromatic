# Technology vetting: Fastly's static publisher for `fastly.aquati.cat`, 2026-12-03

Not final and not approved.
Started 2026-12-03T04:30:00-05:00,
last updated 2026-12-03T05:05:00-05:00,
by the Pi run `ssg-aquati-cat-fastly-static-publisher-vetting-2026-12-03`,
on its own branch.
Done here:
discovery,
the hard gates,
the source audit,
the managed-service domains,
a real local publish of this site's `dist/`,
a real serving run under Fastly's local Compute server,
the publisher's own unit suite,
the score and the ranking.
Not done:
any call to a live Fastly account or API (the run was told to make none and holds no token),
so nothing in this record is measured on a deployed Compute service.
Open:
the owner's answers under "Questions for the owner",
and the two items the design defers to its runbook step 10.

## Report metadata

- **Status**:
  recommendation written,
  lifecycle phase "Scored";
  not adopted.
  Adoption is a separate action,
  and the design's Part 4 runbook owns the live steps.
- **Subject**:
  `@fastly/compute-js-static-publish` (the package the design calls the "static publisher")
  and the Compute JavaScript runtime it needs,
  `@fastly/js-compute`.
- **Scope**:
  serving this site's build output on a Fastly Compute service whose content lives in a KV Store,
  at `fastly.aquati.cat`,
  replacing the VCL service whose backend is `aquati.cat:443`
  (design,
  "The Fastly side";
  decisions file,
  fifth round).
- **Governing skill**:
  `.agents/skills/choosing-technology/SKILL.md`,
  commit `64138ba3ba91c8ee5d924a185c7bd0714aa98a61`,
  SHA-256 `dc75776ad89fc29bbd4308115eeba7f570276fb64e912d8da8d837eabc79960e`.
- **Compatibility fingerprint**:
  `ccf293f4391e70fdab6273905b7565fcea96acd67dfa4eafa75a1b147470567b`.
  Input and the script that computes it:
  `keep/compute-the-vet-report-fingerprint.ts` in the run's scratch folder,
  which expires a day after its last change;
  the input is reproduced under "The frozen basis".
- **Report path**:
  this file,
  named by the design's Part 2 step 11 control.
  The skill's own path convention is `doc/audit/tech-<subject>-vet-<date>.md`;
  this package already keeps its design companions as `DESIGN.`,
  `REVIEW.` and `SURVEY.` files
  (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`,
  `DESIGN.site-update-of-2026-12.md`),
  so the design's name is kept and the deviation is stated here rather than silently taken.
- **Active audit owner**:
  the coordinating session that briefed this run;
  this run did the work and signs nothing as final.
- **Prior compatible report**:
  none.
  No file under `doc/audit/` or in this package names the publisher or a Compute service
  (`rg --files -g '*vet-20*' doc/audit` and the package's own file list).
- **Lock**:
  `/home/user/temp/agent/technology-vet-locks/lock-fastly-static-publisher-vet-2026-12-03.lock`,
  taken before the first write,
  released by the run ending.

## How to read the evidence marks

Each claim carries what it rests on,
in the skill's own three classes:

- **measured**:
  a command this run executed,
  with the file under "Kept evidence" that holds its output.
- **source**:
  a line of the publisher's or the runtime's source or documentation,
  cited by path and line,
  read in the clone named under "Clone".
- **documentation**:
  a page of the producer's or the platform's own docs,
  cited by URL and section.
- **stand-in**:
  a value or file made for the probe,
  and said so where it is defined.

## Kept evidence

The run's scratch folder is `~/temp/agent/ssg-aquati-cat-fastly-static-publisher-vetting-2026-12-03-scratch`,
and every file below is in its `keep/` subfolder,
which expires a day after its last change
(`AGENTS.md` rule `SXD`);
nothing here cites a scratch path as evidence for a lasting claim.

- `npm-registry-metadata-compute-js-static-publish.json`,
  `npm-search-static-publisher.json`,
  `npm-registry-metadata-js-compute.json`:
  the registry answers quoted below.
- `github-repo-metadata.json`,
  `github-releases.json`,
  `github-issues-since-2025-12-03.json`,
  `github-pulls-recent.json`,
  `github-contributors.json`:
  the maintenance audit's raw answers.
- `npm-attestation-compute-js-static-publish-8.1.1.json`,
  `npm-attestation-js-compute-4.4.2.json`:
  the SLSA provenance bundles.
- `fastly-compute-resource-limits.md`,
  `fastly-pricing-page.txt`,
  `fastly-terms-of-service.txt`,
  `fastly-documentation-llms.txt`:
  the platform facts,
  as fetched 2026-12-03.
- `try-the-publisher-2026-12-03/`:
  the scaffolded app,
  the copy of `dist/` it published,
  the simulated KV Store and the built `bin/main.wasm`.
- `serving-probe-baseline-default-config-2026-12-03.txt` and `serving-probe-design-config-2026-12-03.txt`:
  every response header the probe read,
  both configurations.
- `publisher-clone-npm-ci.log`,
  `publisher-clone-npm-test.log`:
  the publisher's own unit suite on its clone,
  with the one failing test.
- `npm-ls-tree.json`,
  `npm-audit.json`,
  `npm-audit-signatures.txt`:
  the dependency surface.
- `compute-the-vet-report-fingerprint.ts`:
  the fingerprint input and hash.

## Clone

- Publisher:
  `fastly-compute-js-static-publish-clone-2026-12-03` in the same scratch folder,
  `git clone --depth 1 https://github.com/fastly/compute-js-static-publish.git`,
  `HEAD` `c96eddc6c873b7c46a4d7919662a2af4fc91606f` (2026-11-28).
  The published 8.1.1 was built from tag `v8.1.1`,
  which `git ls-remote --tags` resolves to `92f44360743d27bed95c64d0a13ae3de9e46e05e`,
  the commit the npm attestation names.
- Runtime:
  `.../fastly-js-compute-runtime-clone-2026-12-03`,
  `HEAD` `e3c82c1c4b074eddd5ce1bab50a27b27cc03d199` (2026-12-02,
  release 4.4.2),
  the same commit the `@fastly/js-compute@4.4.2` attestation names.

## The thing being vetted, and where its name comes from

The name this vetting was given,
`@fastly/compute-js-static-publisher`,
does not exist:

- `https://registry.npmjs.org/@fastly%2Fcompute-js-static-publisher` answers `{"error":"Not found"}`
  (measured,
  `npm-registry-metadata-compute-js-static-publisher.json`).
- `https://api.github.com/repos/fastly/compute-js-static-publisher` answers 404 (measured).

The design never writes the package's name:
it says "Fastly's static publisher" and names the app folder `package/ssg/aquati.cat/fastly-serve/` (design,
"The Fastly side",
and Part 2 step 10,
which lists `fastly-serve/package.json`).
`rg 'compute-js' package/ssg/aquati.cat/` finds the string in exactly one file,
this one.
So the wrong name is not the design's:
it arrives with the briefing,
and the same wrong form stands in the package's own `MIGRATING.md` ("If you're using
`compute-js-static-publisher` out-of-the-box"),
which is the likeliest seed of it.
The name that exists is `@fastly/compute-js-static-publish` 8.1.1,
MIT,
published 2026-11-27,
repository `fastly/compute-js-static-publish` (measured,
registry metadata).
Because the design names no dependency,
its step 11 control ("the pinned dependency in
`package/ssg/aquati.cat/fastly-serve/package.json` matches it") has nothing to compare until the name below is
written into the design.

The second component is the runtime the app is compiled with:
`@fastly/js-compute` 4.4.2,
Apache-2.0,
from `fastly/js-compute-runtime`,
whose `postinstall` downloads a wasmtime binary for local testing
(source:
`node_modules/@fastly/js-compute/scripts/install-wasmtime.js`).
The shipped runtime itself is a Wasm module inside that package,
not a local native binary
(measured:
`fastly.wasm` 10,245,663 bytes,
`fastly.debug.wasm` 34,390,663 bytes,
`fastly-weval.wasm` 10,529,326 bytes).

Versions this record approves,
for the design's control
("the pinned dependency in `package/ssg/aquati.cat/fastly-serve/package.json` matches it"):

- `@fastly/compute-js-static-publish`:
  `8.1.1` tarball `https://registry.npmjs.org/@fastly/compute-js-static-publish/-/compute-js-static-publish-8.1.1.tgz`,
  integrity `sha512-HDCJaxKGrWSwZFmDEkD27BfyKEu3OSex7hDqDXh8HpyUNoaiWbI0kZ9Mqhojv3Ic+bdb0cQAOH5ODmotCkRj1w==`.
- `@fastly/js-compute`:
  `4.4.2`.
- `@fastly/cli`:
  `17.2.0`,
  the version the scaffold installs today (measured,
  `package-lock.json` of the scaffold).
  The app needs it only to deploy;
  the publish path does not use it.
  A pin of `17.2.0` rather than `^17.0.0` is what makes the design's control checkable.

## Measured facts about this site's build

`package/ssg/aquati.cat/dist/` in this worktree (measured,
`find`,
`du`):

- 432 files,
  18,781,223 bytes (17.9 MiB).
- Largest file `glass-house.c6fc35a8b1.jpg`,
  2,568,176 bytes (2.45 MiB).
- By extension:
  187 `.zst`,
  120 `.html`,
  36 `.mdx`,
  36 `.pf_fragment`,
  9 `.avif`,
  7 `.png`,
  7 `.js`,
  4 `.woff2`,
  4 `.jpg`,
  4 `.css`,
  3 `.xml`,
  3 `.pf_meta`,
  3 `.pf_index`,
  3 `.pagefind`,
  then one each of `.webmanifest`,
  `.txt`,
  `.svg`,
  `.pdf`,
  `.json`,
  `.ico`.
- No `404.html` yet;
  the design's Part 2 step 4 adds it.
- The root holds the page files beside their `.zst` companions,
  the build of `main` this run measured was made before the content pass,
  so its page count is a lower bound for the publish.

## Candidate ledger

### A. The publisher over a KV Store, on a Compute service

- Discovery source:
  the owner's decision (decisions file,
  fifth round) and the design's Part 3.
- Base categories:
  inspectable open-source local technology (the npm package and its source),
  plus managed service (Fastly Compute and KV Store).
- Overlays:
  incumbent dependency replacement;
  high-trust execution (CI holds a Fastly API token);
  native,
  Wasm and prebuilt binary boundary (the compiled app and the runtime).
- Screening:
  no hard-gate failure;
  see "Hard gates".

### B. The VCL service over Object Storage, kept

- Discovery source:
  this package's decisions file and design record it as the fallback if A is rejected
  ("the VCL plus Object Storage route and its price"),
  so it is a candidate named by the repository,
  not by memory.
- Base categories:
  managed service (a VCL service,
  Object Storage as the origin).
  No local component to inspect,
  so no open-source gates apply.
- Overlays:
  incumbent dependency replacement (the mirror stops proxying the origin).
- Screening:
  it is not a Compute-over-KV candidate,
  so it exits the scoring for this decision's scope
  and stays the recorded fallback.
  Its measured cost is stated under "The fallback,
  if this route is refused".

### C. A hand-written Compute app over a KV Store

- Discovery source:
  the repository's rule "existing tools before custom implementation",
  which makes the custom path a candidate only against the ones that exist.
- Base category:
  inspectable open-source local technology (ours).
- Overlays:
  high-trust execution;
  native and Wasm boundary.
- Screening:
  no hard-gate failure,
  but it fails the skill's precondition for a custom implementation:
  no existing tool was shown to fail a hard constraint,
  and A passed every gate.
  It is scored anyway,
  as the cheapest way to show what A is worth over doing it ourselves.

Discovery used only the three source classes that need no check-in with the owner
(the brief's decision,
repository precedent,
and the registries those name);
no broad candidate enumeration was run,
so the skill's check-in step does not apply.

## Hard constraints

Taken from the design and the measured build,
frozen before any rating:

1.  Serve the site's layout:
    `en/about.html` at `/en/about`,
    `en/index.html` at `/en` and `/en/`,
    `index.html` at `/`,
    `en/tag/<tag>.html` at `/en/tag/<tag>`.
2.  Answer a path with no file with status 404,
    and with the site's own not-found page when the request accepts HTML.
3.  Publish a new build without deploying a new Wasm binary,
    and keep the previous build usable as a rollback.
4.  Hold this build inside the platform's limits:
    432 files,
    17.9 MiB,
    largest file 2.45 MiB.
5.  Run inside the GitHub Actions publish job with no host credential and no interactive login.
6.  Carry a licence the repository can use:
    MIT or compatible.

The owner's decision that the mirror is a Compute service over a KV Store
(decisions file,
fifth round;
design,
"The Fastly side") is the **decision scope**,
not a scored criterion.
It is why B is not ranked here,
and it is what a future owner could change.

## Discovery records

The frozen query schedule,
the source it was sent to,
and whether it produced a survivor:

1.  `compute-js-static-publisher` (npm registry search API,
    `text=static-publisher`) → found `@fastly/compute-js-static-publish` 8.1.1,
    `@fastly/hono-compute-js-static-publish` 0.5.5,
    and a dozen unrelated packages;
    one screening survivor (A) and one abandoned copy
    (`consequunturquidem`,
    last publish 2024-04-03,
    "Static Publisher for Compute@Edge JavaScript").
2.  `fastly/compute-js-static-publisher` (GitHub repository API) → 404;
    `fastly/compute-js-static-publish` → live.
3.  The package's own dependency list read from the registry and the clone (`npm ls --all`):
    473 entries.
4.  The repository's own records,
    searched by `rg` over `doc/` and the package for `fastly`,
    `compute-js`,
    `Object Storage`,
    `KV Store` → the design,
    three reviews,
    one compilation report,
    `doc/troubleshooting/fastly-api-reads-report-live-resources-absent.md`,
    `doc/troubleshooting/fastly-cli-profile-list-prints-api-token.md`,
    `doc/troubleshooting/cloudflare-mirror-evaluation.md`.
    The last two are counterevidence on Fastly's own client tooling and are cited below.
5.  The platform:
    Fastly's own docs index (`https://www.fastly.com/documentation/llms.txt`),
    the Compute resource limits page (`https://docs.fastly.com/products/compute-resource-limits`),
    the pricing page (`https://www.fastly.com/pricing`),
    the Terms of Service
    (`https://www.fastly.com/terms`),
    and `https://www.fastlylabs.com/`,
    which now redirects to the documentation's Labs entry instead of a terms page.

**Saturation**:
source class 1 (the npm registry) was searched by its own search API over the term
`static-publisher` and its 92,038 results were read by rank;
the two entries that are this product or its predecessor are recorded above,
and nothing else in the top ranks is an edge static publisher.
Source class 2 (GitHub) resolved both repository names.
Source class 3 (repository precedent) is finite:
the files listed above,
all read.
Source class 4 (platform docs) is finite by index.
**Terminal discovery result**:
saturated with one survivor (A) and one self-build candidate (C);
B was named by the repository,
not discovered.

## Hard gates

### Licence and terms

- The publisher is MIT (source:
  `LICENSE`,
  `Copyright (c) 2025 Fastly, Inc.`;
  measured in the registry metadata).
  The runtime is Apache-2.0.
  Both are compatible with this repository's own licences.
  **Pass.**
- The publisher's first screen says it "is provided as a Fastly Labs product.
  Visit the Fastly Labs site for terms of use."
  (source:
  `README.md`,
  the note under the title).
  That site no longer serves a terms page:
  `https://www.fastlylabs.com/terms` redirects to
  `https://www.fastly.com/documentation/developers/labs/` and that page is a documentation landing page,
  not a terms document (measured:
  HTTP 200 after redirect,
  no terms text in the response).
  What a Labs product inherits from Fastly's contract is therefore not readable today;
  the closest first-party text is the Terms of Service,
  section 6,
  "Beta Services":
  services "identified as beta,
  pilot,
  developer preview,
  evaluation or by a description of similar import";
  "provided only for evaluation purposes";
  Fastly "may discontinue Beta Services at any time in its sole discretion";
  "ALL BETA SERVICES ARE PROVIDED AS IS ... WITHOUT ANY WARRANTY";
  "ANY CONFIGURATIONS OR SUBSCRIBER DATA ENTERED INTO BETA SERVICES ... MAY BE PERMANENTLY LOST" (documentation:
  `https://www.fastly.com/terms`,
  section 6).
  I cannot confirm that Fastly applies that section to this package,
  and I did not ask anyone.
  **Pass with a stated risk**,
  scored under C4.
- The service under it is not a Labs product:
  Compute and KV Store are priced,
  documented products
  (documentation:
  `https://www.fastly.com/pricing`).
  The content they hold is portable:
  the KV Store holds content-hashed files plus a small JSON index (measured below),
  so leaving the publisher does not strand the site.

### Provenance, native and Wasm boundary

- `@fastly/compute-js-static-publish@8.1.1` carries an npm provenance attestation of type
  `https://slsa.dev/provenance/v1` whose `externalParameters.workflow` names `.github/workflows/ci-release.yaml`,
  `refs/tags/v8.1.1`,
  repository `https://github.com/fastly/compute-js-static-publish`,
  and whose `resolvedDependencies` pin `gitCommit 92f44360743d27bed95c64d0a13ae3de9e46e05e`
  (measured,
  `npm-attestation-compute-js-static-publish-8.1.1.json`).
  The tarball's subject digest is the tarball's own integrity hash.
- `@fastly/js-compute@4.4.2` carries the same kind of attestation,
  naming `.github/workflows/release-please.yml` at `refs/heads/main` of `fastly/js-compute-runtime` and
  `gitCommit e3c82c1c4b074eddd5ce1bab50a27b27cc03d199`,
  which is the clone's `HEAD`.
- The runtime Wasm inside that package is built by that repository's own CMake recipe
  (`runtime/fastly/build-release.sh`:
  `cmake -DCMAKE_BUILD_TYPE=Release -DENABLE_BUILTIN_WEB_FETCH=0 ...`,
  then `mv build-release/starling-raw.wasm/starling-raw.wasm ../../fastly.wasm`),
  on a pinned toolchain (`rustup target add wasm32-wasip1 --toolchain 1.88.0`,
  `wasm-tools 1.216.0` in `.github/workflows/main.yml`),
  and published from the release workflow's
  `upload-artifact` / `download-artifact` steps (`release-please.yml`:124 and :170-185),
  so the Wasm in the tarball is a CI artifact of the attested commit,
  not a file committed to the repository
  (measured:
  `git ls-files` lists no `.wasm`).
- **Not proved**:
  that the Wasm bytes rebuild identically from that commit.
  No reproducibility check exists in either project's CI that I found,
  and this run did not attempt a bit-for-bit rebuild.
  The mapping from source to artifact is attested and single-sourced;
  byte-level reproduction is unproven.
  **Pass on source-to-artifact mapping;
  reproducibility unproven and stated.**
- Registry signatures and attestations over the install:
  `npm audit signatures` reports "audited 174 packages",
  "174 packages have verified registry signatures",
  "54 packages have verified attestations" (measured,
  `npm-audit-signatures.txt`).

### Build and execution inside a sandbox

The publisher runs in two places,
and both are inside this run's own bounds:

- **Publish time** (Node,
  on the CI runner or a workstation):
  the CLI reads `rootDir`,
  compresses text assets with Brotli and gzip,
  writes the KV Store through the Fastly API,
  and purges the service.
  Its subprocess surface is npm scripts (`npm run fastly:publish` calls `npx compute-js-static-publish
  publish-content`),
  the `esbuild` and `nunjucks` modules it imports,
  and no shell.
  Its only network endpoints are `https://api.fastly.com/` and the AWS S3 endpoint when the S3 storage mode is
  used (source:
  `src/cli/util/api-token.ts:83`,
  `src/cli/util/s3.ts`).
  Credentials:
  `FASTLY_API_TOKEN` in the environment or `--fastly-api-token`;
  `S3_ACCESS_KEY_ID` and `S3_SECRET_ACCESS_KEY` for S3 mode only.
- **Request time** (Wasm on Fastly or under the local server):
  reads the KV Store bound to the service,
  and the core cache when the response cache is on.
  No filesystem,
  no process,
  no outbound fetch in the paths this site touches (source:
  `src/server/publisher-server/index.ts`,
  whose imports are `fastly:kv-store`,
  `fastly:cache` and the package's own modules).

Execution manifest for what this run actually ran:

- Commands:
  `npm exec --package=@fastly/compute-js-static-publish@8.1.1 -- compute-js-static-publish
  --root-dir=./public --kv-store-name=site-content` (scaffold),
  `npm run build`,
  `compute-js-static-publish publish-content --local --non-interactive` twice,
  `fastly compute serve --addr 127.0.0.1:7676` twice,
  `curl` against that address,
  and in the clone `npm ci --ignore-scripts` then `npm test`.
- Bounds:
  each run in `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=400%`,
  `MemoryMax=6G`,
  `TasksMax=1024`,
  and an outer `timeout`.
  The serving process ran as a managed background process under `timeout 900` and was stopped by this run.
- Writes:
  the scratch folder only.
  No write to the worktree except this record,
  no write to another checkout,
  no write to a live account.
- Network:
  npm registry,
  `api.github.com`,
  `docs.fastly.com`,
  `www.fastly.com`,
  and the Viceroy release the Fastly CLI fetched (`Fetching Viceroy release: latest` then `Running local server`,
  measured in the first `fastly compute serve` log).
  Nothing else.
- Token:
  none present and none read.
  The two publishes ran `--local`,
  which writes a simulated KV Store under `compute-js/static-publisher/` and skips the purge ("Local mode:
  will skip the purge",
  measured in the publish output).

### Service limits against the measured build

Platform facts (documentation:
`https://docs.fastly.com/products/compute-resource-limits`,
last updated 2026-06-16,
and `https://www.fastly.com/pricing`,
fetched 2026-12-03):

- Compute:
  compiled package 100 MB;
  128 MB heap,
  1 MB stack;
  50 ms CPU per request;
  2 minutes per request (60 s for trial accounts);
  10 million requests a month free,
  then $0.50 per million.
- KV Store:
  5 stores;
  25 MB per value (raisable to 100 MB on request);
  2000 bytes of metadata per item;
  250,000 Class A operations (writes) a month;
  5 million Class B operations (reads) a month;
  1,000 writes and 5,000 reads per second per store;
  1 write per second per item;
  eventual consistency.
  1 GB of storage free,
  then $0.50 per GB-month.
  100,000 Class A and 1 million Class B operations free inside the monthly allowance;
  beyond it,
  $0.65 per 100,000 Class A and $0.55 per million Class B.
- Keys:
  1 to 1024 bytes,
  and cannot start with `.`,
  `..` or `.well-known/acme-challenge/`.

Measured against this build:

- **Compiled package**:
  `bin/main.wasm` is 17,481,078 bytes (16.7 MiB) of a 100 MB limit (measured),
  roughly six times of headroom,
  and it does not change between publishes:
  content is not in the binary.
- **Largest value**:
  2,568,176 bytes,
  under a 25 MB limit by about ten times (measured,
  `static-publisher/storage-content/`).
- **Items per publish**:
  708 KV items for the whole `dist/` (706 file variants,
  one index,
  one settings document),
  and the index is one 88,780-byte JSON document,
  well under the 25 MB value limit
  (measured,
  `kvstore.json` and `storage-content/index_live.json`).
- **Writes per publish**:
  708 writes against 250,000 a month,
  so about 350 publishes a month would be the ceiling,
  against the design's one publish per release.
- **Reads per request**:
  a handful (settings,
  index,
  the asset's metadata and body) against 5 million a month;
  the response cache absorbs repeats.
  **Not measured**:
  the exact per-request read count on a deployed service;
  the design's `publish:verify` and the owner's step 10 would show it.
- **Storage**:
  about 21 MB after one publish of the 22 MB `dist/`,
  against 1 GB free (measured,
  `du`).
  Two collections plus orphaned blobs fit many times over,
  but see the cleanup gap under "What the publisher does not do that the design assumes".

**Pass**,
with the read-count limit left to the deployed probe.

## Source audit of the publisher

### How a request is served

The plain app the scaffolder writes calls `PublisherServer.serveRequestStreaming()` per request,
then `serveFallbackStreaming()` for anything no file matches
(source:
the scaffold's `src/index.js`,
written by `src/cli/commands/scaffold/app-template.ts`).
Inside the server:

1.  The collection is resolved (the default is `live`),
    its settings and index are read from the KV Store.
2.  The request path is looked up in the index,
    then `autoExt` suffixes are tried,
    then `autoIndex` files inside the path as a directory (source:
    `src/server/publisher-server/index.ts:660-720`).
3.  The asset's stored variants are tried in `Accept-Encoding` order,
    and the smallest suitable one is served with `Content-Encoding` (source:
    `src/server/publisher-server/index.ts:853-900`).
4.  `ETag` is the content hash,
    `Last-Modified` the publish time of the file,
    and `If-None-Match` and `If-Modified-Since` are evaluated (source:
    `src/server/publisher-server/index.ts:1004-1075`).
5.  `Cache-Control` is the one thing the caller's `cache` argument decides:
    `extended` becomes `max-age=31536000`,
    `never` becomes `no-store`,
    and `null` appends nothing
    (source:
    `src/server/publisher-server/index.ts:904-919`).
6.  The 404 page is served with status 404 and `cache: 'never'`
    (source:
    `src/server/publisher-server/index.ts:1439-1450`).

### What the configuration can and cannot express

Two classes exist,
and the design assumes three:

- **Fingerprinted files**:
  `staticItems` matches the request pathname,
  and a match is worth `max-age=31536000` only.
  It is not `public`,
  not `immutable`,
  and not configurable further.
- **Everything else**:
  no `Cache-Control` header at all.
  There is no setting that emits `no-cache`
  for HTML,
  feeds,
  the search index,
  the manifest or robots.
- **Errors**:
  `no-store`,
  which is what the design asks for.

`staticItems` does accept patterns.
The field's own comment says "Items that contain asterisks,
are interpreted as glob patterns ... Items that end with a trailing slash are interpreted as directory names" (source:
`src/models/config/publisher-server-config.ts:19-26`),
the loader turns a glob into a `re:`-prefixed regular expression with `globstar` on (source:
`src/cli/util/config.ts:372-395`),
and the matcher understands `re:/.../`,
a trailing slash,
and an exact path
(source:
`src/models/config/item-patterns.ts:5-10`).
The design's "named by pattern rather than directory" is therefore correct,
and the gate read's reading of the field as a list of directories came from the README's field text,
which is stale.
Both forms were exercised:
a `re:` pattern matched `/inter.9bd29393b1.woff2` and a `/**/*.pdf` glob matched `/resume-no-pii.1b9eea04ad.pdf`,
each answering `cache-control: max-age=31536000` (measured,
`serving-probe-design-config-2026-12-03.txt`).

### The publish path and the token

- Publishing writes content-hashed keys,
  so a republish of unchanged files writes nothing new ("Files with
  the same content will be re-used ... They are only stored once in the KV Store using their content hash as a key",
  source:
  `README.md`,
  "Cleaning Up").
- The API token is read from `--fastly-api-token` or `FASTLY_API_TOKEN` and never from the Fastly CLI's own
  profile (source:
  `src/cli/util/api-token.ts:26-51`;
  "The command does not read the token of your Fastly CLI profile",
  `README.md`,
  "Using the Fastly KV Store").
- Error messages carry the API's own `msg`/`detail` or up to 200 characters of the response body,
  never the token (source:
  `src/cli/util/api-token.ts:120-160`).
  The token does travel as a command-line argument if `--fastly-api-token` is used,
  which is visible to `ps`;
  the environment form does not have that problem.
- After a publish the CLI purges the surrogate key `<publishId>-<collection>`,
  and needs purge permission on the service for it.
  Without a service id it skips the purge with a warning
  (source:
  `README.md`,
  "Using the CLI in CI" and `collections promote`;
  the purge code is `src/cli/util/purge.ts`).
  A token that cannot purge therefore publishes correctly and leaves stale cached copies until they expire,
  which is a runbook requirement,
  not a code defect.
- This repository already records that version 16.1.0 of Fastly's own CLI prints every stored API token in
  `fastly profile list` (`doc/troubleshooting/fastly-cli-profile-list-prints-api-token.md`).
  The scaffold pins `@fastly/cli` 17,
  and I did not run that command:
  it would print the owner's live token into this transcript,
  which the run is forbidden to do.
  **Unverified**:
  whether 17.2.0 still prints it.
  The publish path does not need the CLI at all,
  so the risk sits only in the deploy step.

### Hidden files, `.zst`, and content types

- Hidden files (8.1 and later) are published but never served for a request,
  including through `autoExt` and `autoIndex`,
  and a hidden `notFoundPageFile` is still served as the fallback
  (source:
  `README.md`,
  "Hidden files").
  Measured:
  `/404.html` answers 404 with the page,
  not 200.
- Content types come from a fixed default list that covers `.html`,
  `.xml`,
  `.json`,
  `.js`,
  `.css`,
  `.svg`,
  images,
  fonts and `.pdf`,
  and stops there (source:
  `src/cli/util/content-types.ts:13-46`).
  There is no entry for `.webmanifest`,
  `.mdx` or `.zst`.
  Measured consequences with no override:
  `/manifest.webmanifest` and `/en/about.mdx` are served as `application/octet-stream`.
- `.zst` companions are ordinary files to the publisher.
  With the default configuration `/index.html.zst` answers 200 as `application/octet-stream` (measured,
  baseline probe),
  which both wastes the store and puts a double-compressed copy at a public URL that the origin never serves.
  An `assetInclusionTest` that returns false for `.zst` removes them:
  the second publish indexed 246 files
  (one hidden) and 519 variants instead of 432 and 706 (measured).

## Upstream tests and CI

- CI runs,
  on `pull_request` and on pushes to `main` and `v8`,
  a matrix of Node 22 and 24 that installs with `npm ci --ignore-scripts`,
  builds with `tsc`,
  then runs `node --test "test/unit/*.test.js"`
  (source:
  `.github/workflows/ci-test.yaml`),
  plus a job that fails if a template lockfile has drifted.
  A separate release workflow publishes with Fastly's own reusable npm workflow and `id-token: write`,
  which is where the provenance attestation comes from (source:
  `.github/workflows/ci-release.yaml`).
- `npm run test:e2e` exists and is not wired into CI.
  Its deployed tests skip unless `FASTLY_API_TOKEN`,
  `CJSP_TEST_KV_STORE_NAME`,
  `CJSP_TEST_DEPLOY_SERVICE_ID` and `CJSP_TEST_DEPLOY_URL` are set (source:
  `test/e2e/deployed.test.js:57-59`),
  so the deployed path is tested only by whoever holds a token.
- No fuzz or mutation harness exists in the repository (`rg -i 'fuzz|mutation'` over its source,
  docs and workflows finds none).
  Reported as absence,
  not as a defect.
- **My run of the unit suite** on the clone,
  `npm ci --ignore-scripts` then `npm test`:
  509 tests,
  114 suites,
  508 pass,
  **1 fail** (measured,
  `publisher-clone-npm-test.log`):

```text
test at test/unit/hono-build.test.js:243:3
✖ a new module, a changed helper, and a bundle error (5035.436413ms)
  AssertionError [ERR_ASSERTION]: a changed helper is bundled
      at waitFor (.../test/unit/hono-build.test.js:218:14)
```

  The failing step is a five-second file-watch deadline in the Hono template's plugin bundler.
  The site uses the `plain` template,
  whose watched inputs are not this one;
  the publisher's own CI is green on the same commit,
  and a watcher deadline is the classic shape of a load- or filesystem-dependent test.
  I did not re-run it:
  repeating a failing test to see whether it is rare is the load the brief forbids.
  **Reported,
  not dismissed**:
  a relevant suite that fails needs a diagnosis,
  and this run has not produced one.

## Maintenance audit

Measured from `api.github.com` on 2026-12-03:

- Releases:
  `v8.1.1` and `v8.1.0` and `v8.0.3`,
  `v8.0.2`,
  `v8.0.1` all published 2026-11-27,
  `v8.0.0` on 2026-10-27.
  A major version four months old,
  on its fourth patch line.
- Issues and pull requests touched since 2025-12-03:
  100,
  of which 9 issues and 91 pull requests.
  Only 3 issues are open,
  all about behaviour rather than breakage:
  `#162` ("clean can delete files of a publish that runs at the same time"),
  `#159` ("Purge more than one service after a change to a collection"),
  `#157` ("Windows:
  problems found in a test run").
- Pull requests:
  dependabot runs on two groups,
  and maintainer PRs are merged within days
  (`#205` 8.1.1,
  `#199` 8.1.0,
  `#197`,
  `#193`,
  `#189`,
  all 2026-11-24 to 2026-11-27).
- Contributors:
  9 accounts,
  `harmony7` with 745 commits,
  then dependabot 11,
  `kpfleming` 10,
  `Pomax` 5.
  **One maintainer is the project.**
  That is a bus factor of one for a package the mirror would depend on,
  mitigated only by it being Fastly's own product and by the content's portability.
- Security reporting is a first-party address and process (`SECURITY.md`),
  and dependabot covers actions
  and npm groups.

Reading:
active releases,
an attentive single maintainer,
a small and relevant backlog.
Not abandoned,
and not a project with a second maintainer to fall back on.

## Managed-service audit, Compute and KV Store

- **Retained historical domains**,
  inspected for relevance to a static mirror:
  a restructuring in August 2024 cut about 11% of global headcount (documentation:
  the SEC Form 8-K of 2024-08-07,
  `Item 2.05`);
  Fastly's 2025 filings report no further restructuring
  (documentation:
  the 10-Q quoted by publicnow,
  "There have been no restructuring activities in 2025").
  Relevance:
  the vendor is cutting cost while still shipping Compute and KV Store releases in 2026
  (the release notes above,
  and the resource-limits page updated 2026-06-16).
  Funding and business model:
  public company (`FSLY`),
  revenue from delivery and security.
  **No effect on the score beyond what C4 already holds.**
- **Outages**:
  `https://www.fastlystatus.com/history` answered 403 to this run's `curl`,
  so the status history was not inspected.
  That is a source class left unread,
  stated rather than papered over.
  Nothing in this decision rests on an outage claim.
- **Signup friction**:
  not applicable,
  the owner's account exists (the VCL service is live today).
- **Security and abuse history**:
  `https://www.fastly.com/security` and `https://www.fastly.com/trust`
  are reachable and describe the disclosure process;
  no breach affecting this use was found in them.
- **Direct operational domains that matter here**:
  pricing stability (the price list above,
  fetched today);
  account enforcement (nothing recorded against this account in the repository);
  data export (the KV Store is content-hashed files,
  re-publishable from `dist/` or from the builds repository,
  so exit cost is one publish);
  API deprecation (the API path the publisher uses is the KV Store
  and purge APIs,
  both documented);
  geography (no restriction recorded).
- **What would bite**:
  the publisher is a Labs product while Compute and KV Store are not.
  If Fastly drops the publisher,
  the service can keep serving the collection it already holds,
  since the server code is a Wasm binary built from an MIT package that the repository would hold in its own tree.

## Human-auditability overlay

Measured in the clone:

- Non-test source:
  16,273 lines of TypeScript across 105 files (measured,
  `wc --lines` over `src`),
  against 11,795 lines of its own tests in 104 files.
  The site's own path through it is a small fraction:
  `src/server/publisher-server/index.ts` (1,454 lines),
  `src/models/config/*`,
  and the two CLI commands `publish-content` and `clean`.
- Runtime dependencies:
  7 direct (`toml`,
  `nunjucks`,
  `glob-to-regexp`,
  `command-line-args`,
  `@aws-sdk/client-s3`,
  `@smithy/signature-v4`,
  `@aws-crypto/sha256-js`);
  473 packages installed in a scaffolded app,
  counting the CLI and the runtime (measured,
  `npm-ls-tree.json`).
  Most of that tree is the AWS SDK that only the S3 storage mode uses,
  and the compile pipeline
  (`@bytecodealliance/jco`,
  `weval`,
  `esbuild`).
- Credential,
  network,
  filesystem and process surface is concentrated in the CLI:
  the token loader,
  the purge call,
  the S3 client,
  and the KV writer.
  The server side has no filesystem or process use.
- Rendered and platform surface:
  no UI.
  The server renders no templates at request time;
  `nunjucks` is used only by the scaffolder for the Hono template.
- Tradeoff,
  named:
  a richer tool costs more to verify than a hand-written file server,
  and most of what it can do (previews by cookie or host,
  S3 storage,
  collections with expiry,
  Hono plugins) is unused here.
  Unused features get no positive weight,
  which is why C6 is low and why the score still favours the published tool:
  on the criteria that matter for this site it is measured,
  and a hand-written app is not.

## Validation runs

### A local publish of this site's `dist/`

Scaffolded with the package's own CLI into a scratch folder,
with `dist/` copied to `public/`.
First publish,
default configuration (measured):

```text
| 432 file(s) in the index, 0 of them hidden.
| 706 variant(s) to upload.
| Chunking large files...  Wrote KV Store entries for local server.
| Index has been saved.  Settings have been saved.
```

Resulting store:
708 items,
one index item of 88,780 bytes,
one settings item of 177 bytes,
about 21 MB of blobs (measured,
`kvstore.json`,
`storage-content/`).

Second publish,
the configuration the design describes:
`rootDir` `../public`,
`assetInclusionTest` excluding `.zst`,
`hiddenItems: ['/404.html']`,
`notFoundPageFile: '/404.html'`,
`autoExt: ['.html']`,
`autoIndex: ['index.html']`,
and `staticItems` holding the fingerprint regular expression plus a `/**/*.pdf` glob.
`public/404.html` is a **stand-in**:
a copy of `about.html`,
because the build has no not-found page yet
(design,
Part 2 step 4).

```text
| Hidden items: /404.html
| 246 file(s) in the index, 1 of them hidden.
| 519 variant(s) to upload.
| Application 'not found (404)' file '/404.html'.
```

### Building and serving under Fastly's local Compute server

`npm run build` (`js-compute-runtime ./src/index.js ./bin/main.wasm`) completed and wrote a 17,481,078-byte
module (measured).
`fastly compute serve --addr 127.0.0.1:7676` fetched Viceroy and served the app.
Every line below is a measurement (`serving-probe-*.txt`),
and the second column is what the design wants:

- `GET /`,
  `/en`,
  `/en/`,
  `/en/about`,
  `/en/about.html`,
  `/about`,
  `/ca/tag/design` → 200 `text/html`.
  `autoExt` and `autoIndex` do the clean-URL work the design expects.
- `GET /en/rss.xml` → 200 `application/xml`;
  `/pagefind/pagefind-entry.json` → 200 `application/json`.
- `GET /manifest.webmanifest` → 200 **`application/octet-stream`**.
  Not what a manifest needs.
- `GET /inter.9bd29393b1.woff2`,
  `/favicon.afd4366fab.svg`,
  `/glass-house.c6fc35a8b1.jpg`,
  `/resume-no-pii.1b9eea04ad.pdf` → 200 with `cache-control: max-age=31536000`
  and,
  for the PDF,
  `application/pdf`.
- `GET /en/about` → 200 `text/html` with **no `Cache-Control` header**.
  Same for `/en/rss.xml`,
  the search index and the manifest.
- `GET /missing-page` → 404 `text/html` with `cache-control: no-store`,
  body the stand-in 404 page.
- `GET /404.html` → 404 with the page,
  `no-store` (hidden file works).
- `GET /missing.aaaaaaaaaa.css` → 404 `text/html`,
  `no-store`:
  a missing fingerprinted asset cannot be pinned for a year.
- `GET /missing.png` with `Accept: image/*` → 404 `text/plain`,
  9 bytes of body:
  the page is not served to a request that does not accept HTML,
  which is the behaviour design Part 5 item 6 asks about.
- `POST /en/about` → 404 `text/plain`:
  only `GET` and `HEAD` reach the files.
- `HEAD /en/about` → 200 with the same headers.
- `If-None-Match` with the page's `ETag` → 304.
- `Accept-Encoding: br` → `content-encoding: br`;
  `gzip` → `content-encoding: gzip`;
  `zstd` → no encoding,
  200 with the identity body.
- `Range: bytes=0-99` on the PDF → **200 with the whole file**,
  no `206`,
  no `Content-Range`.

### What was not run

- No Fastly API call,
  no deploy,
  no KV Store write to a real store,
  no purge,
  no service,
  no domain,
  no certificate:
  the run holds no Fastly credential and was told to make no live call.
  So the following are unmeasured:
  the deploy of the Wasm module,
  the binding of the KV Store to the service,
  the purge,
  the certificate move,
  the request-time read count against the quota,
  and the response cache's behaviour on a real POP.
- The publisher's `test:e2e` suite was not run.
  It builds dozens of apps and starts servers per test,
  and the deployed half needs a token;
  the local serving path it would exercise is the one this run exercised directly.
- The runtime's Wasm was not rebuilt from source,
  so reproducibility is unproven (see the provenance gate).
- The publisher was not run under a Compute trial,
  so the 50 ms CPU budget per request is unmeasured for a cold request that reads settings,
  index and a 2.4 MiB image.

## The frozen basis

The fingerprint input,
in the skill's schema-1 shape,
is exactly the JSON the script prints:
`schema` 1,
the subject and scope above,
six hard constraints,
the deployment map,
the trust boundary,
the incumbent,
two base categories and three overlays.
Its RFC 8785 canonical form hashes to `ccf293f4391e70fdab6273905b7565fcea96acd67dfa4eafa75a1b147470567b`.

Criteria and weights,
frozen before any rating:

1.  Serves this site's layout and not-found behaviour,
    weight 5.
2.  Publishes a new build and rolls back without redeploying the app,
    weight 4.
3.  Externally verified artifact provenance,
    weight 4.
4.  Maintenance and longevity of the component,
    weight 3.
5.  Cache-header and content-type fidelity to what the origin promises,
    weight 3.
6.  Human-auditability of what runs at the edge,
    weight 2.

Weight 5 on criterion 1 because a mirror that does not serve the site is not a mirror;
weight 4 on 2 and 3 because the design's rollback and the CI token boundary both depend on them;
weight 2 on 6 because the code runs from a pinned,
attested package and does not touch visitor data.
No criterion has the default weight,
so the skill's "raise each equal-default weight" test does not apply;
the tests that do apply are under "Sensitivity".

## Score

Maximum points:
`(5 + 4 + 4 + 3 + 3 + 2) * 4 = 84`.

### A. The publisher over a KV Store

Ratings,
each with its evidence and confidence:

1.  4 (strong).
    Measured:
    clean URLs,
    index files,
    the 404 page for HTML,
    `no-store` on errors,
    304s,
    Brotli and gzip.
    Confidence high.
2.  4 (strong).
    Measured:
    a second publish changed content with no rebuild,
    and collections plus `publish-content --collection-name` give the rollback.
    Confidence high.
3.  3 (good).
    npm provenance at 8.1.1 and 4.4.2,
    registry signatures over 174 packages,
    single-source build recipe.
    Not reproducible byte for byte.
    Confidence medium.
4.  2 (acceptable).
    Fastly Labs product,
    one maintainer,
    major version four months old,
    three open issues.
    Confidence medium.
5.  1 (weak).
    Measured:
    no `no-cache` for HTML,
    `max-age=31536000` without `public` or `immutable`,
    `application/octet-stream` for the manifest.
    Confidence high.
6.  2 (acceptable).
    16,273 lines and 473 installed packages for a file server;
    unused features carry no weight
    but do carry audit surface.
    Confidence high.

Earned `5*4 + 4*4 + 4*3 + 3*2 + 3*1 + 2*2 = 20 + 16 + 12 + 6 + 3 + 4 = 61`.
Normalised `61 / 84 * 100 = 72.6`.

### C. A hand-written Compute app over a KV Store

Ratings are estimates:
nobody has built it,
so every one is low confidence and none rests on a run.

1.  3 (good).
    It would have to reimplement clean URLs,
    the not-found page,
    conditional requests and pre-compressed variants;
    all of that is known work,
    not unknown.
2.  3 (good).
    It would need its own collection pointer in KV;
    simpler than the publisher's,
    but new code.
3.  2 (acceptable).
    Ours to build in CI,
    with the same attestation route,
    and no third party in between.
4.  1 (weak).
    Ours to maintain forever,
    with no upstream.
5.  2 (acceptable).
    It could set exactly the headers the design asks for.
6.  3 (good).
    A few hundred lines is easier to read than 16,273 and 473 packages.

Earned `5*3 + 4*3 + 4*2 + 3*1 + 3*2 + 2*3 = 15 + 12 + 8 + 3 + 6 + 6 = 50`.
Normalised `50 / 84 * 100 = 59.5`.

### Sensitivity

Each test changes one input at a time,
with A's ratings fixed unless said:

- **Raise each criterion's weight in turn from its frozen value to 5**,
  C's ratings unchanged:
  A wins every time.
  The narrowest case is criterion 5 at weight 5,
  where A is 1 and C is 2:
  A `20+16+12+6+5+4 = 63`,
  C `15+12+8+3+10+6 = 54`.
- **Move A's medium-confidence ratings down one step** (criterion 3 from 3 to 2,
  criterion 4 from 2 to 1):
  A `20+16+8+3+3+4 = 54`,
  normalised 64.3,
  still above C's 50.
- **Move C's low-confidence estimates up one step** (1→4,
  2→4,
  3→3,
  4→2,
  5→3,
  6→4):
  C `20+16+12+6+9+8 = 71`,
  normalised 84.5,
  which **reverses the order**.
  So the ranking is stable against everything measured and unstable against a hypothetical hand-written app
  that matched the publisher's served behaviour on every criterion.
  The recommendation therefore rests on measurement,
  and C's ceiling is stated rather than hidden.
- **Drop the decision scope** and add the fallback B to the ranking:
  B is rated 3,
  4,
  4,
  4,
  4,
  4 on the same criteria,
  so B would score 79 (94.0) and outrank A.
  That is the honest consequence of the measurements:
  a VCL service over Object Storage would deliver the promised cache headers exactly and has no Labs tool in it.
  It is not ranked here because the owner decided the mirror moves to a Compute service over a KV Store,
  and that decision is the scope of this vetting,
  not a criterion inside it.
  If the cache-header promise is a hard requirement,
  this is the question to put back to the owner.

Simultaneous multi-input changes are outside these tests.

## Ranking, and the reason for each adjacent order

A > C.

- A beats C because A's serving contract,
  rollback and provenance are measured while C's are estimates,
  and because A needs no maintenance from this repository;
  C wins only on the two criteria that a file server of a few hundred lines would win (header control and audit size),
  which is not enough under the frozen weights.
- B is not ranked:
  it is not a Compute-over-KV candidate,
  and the decision scope excludes it.
  Its measured price and strengths are recorded so an owner who changes that scope can see what it costs.

## Pros and cons of every finalist

### A. The publisher, approved at 8.1.1

Pros:

- Does the whole serving job with configuration:
  clean URLs,
  index files,
  the not-found page,
  pre-compressed variants,
  conditional requests,
  a response cache,
  collections for rollback.
  Measured against this site's own build.
- Content lives outside the binary,
  so a publish redeploys nothing,
  and the previous collection stays available (measured:
  the second publish touched content only).
- Provenance is attested for both components,
  and the content is portable:
  content-hashed files plus a small JSON index,
  re-publishable from the builds repository.
- The KV quota is not close:
  708 items and 21 MB against 250,000 writes a month and 1 GB.
- Errors carry `no-store`,
  so a missing fingerprinted asset cannot be cached for a year.

Cons,
measured:

- Cannot emit `no-cache` at all,
  and cannot emit `public` or `immutable`;
  the two classes it offers are `max-age=31536000` and nothing.
- Serves `.webmanifest` and `.mdx` as `application/octet-stream`.
- Answers a `Range` request with the whole file.
- Ships `.zst` companions as public double-compressed files unless the configuration excludes them.
- A Labs product with one maintainer and no readable Labs terms page.
- Nobody's deployed test covers this site:
  the deployed e2e suite needs a token.

### C. A hand-written Compute app

Pros:
exact header control;
small enough to read in one sitting;
no upstream to wait for.
Cons:
it reimplements what A already does,
has to be built and tested by us,
has no upstream for the platform changes that A absorbs (a KV API change,
a compression negotiation bug),
and the repository's own rule prefers an existing tool when none fails a hard constraint.

### B. The VCL service over Object Storage (the recorded fallback)

Pros:
delivers the three cache-header classes exactly,
through object metadata;
GA products only;
nothing new to maintain beyond a VCL snippet and the upload task;
the origin's behaviour is the reference for this route.
Cons:
it is a different service type from the owner's decision;
the clean-URL mapping,
the not-found page and compression become VCL and bucket configuration to own;
it does not put the site's files behind a Compute service,
so any future edge logic starts from scratch.
Price,
measured today:
Object Storage 5 GB free,
then $0.02 per GB-month,
with no egress fee,
and Class A and Class B operations free up to 1,000 and 10,000 a month.
This site's 18 MB fits the free tier,
so the add-on cost at this size is $0 a month,
against KV Store's 1 GB free.

## Recommendation

**Recommend A,
approved at `@fastly/compute-js-static-publish` 8.1.1 with `@fastly/js-compute` 4.4.2 and `@fastly/cli` 17.2.0,
with the conditions below.**

Every hard gate passed:
licence,
terms (with the Labs risk stated),
source-to-artifact provenance on both components,
a sandbox whose surface I enumerated and only partly needed,
and service limits with an order of magnitude of headroom on the measured build.
The two criteria it loses on are real and measured:
it cannot express the cache policy the design promises,
and its content types need overriding for the manifest.

Conditions,
each of which the design or the Fastly publish task has to carry:

1.  Pin the three packages exactly,
    not with a caret,
    so the design's step 11 control can compare them.
2.  Configure `assetInclusionTest` to exclude `.zst`;
    otherwise the mirror serves double-compressed copies at public URLs (measured under the default configuration).
3.  Add `contentTypes` entries for `.webmanifest` (`application/manifest+json`) and decide the `.mdx` policy.
4.  Run `clean --delete-expired-collections` in the same concurrency group as the publish,
    and give each non-live collection an expiry;
    otherwise a publish leaves blobs behind and storage grows without bound
    (the tool's own warning and its open issue `#162` say why the two must not overlap).
5.  Deploy the app once before the first content publish,
    and bind the KV Store to the service in the same step;
    a content publish cannot create the service's binding.
6.  Keep the token as an environment variable,
    never `--fastly-api-token`,
    so it does not appear in `ps`.
7.  Record,
    in the runbook,
    that the publisher needs purge permission for the service,
    and that a purge that fails leaves stale cached copies with a warning and exit 0.

The design's Part 2 step 11 asks for a plain verdict.
The verdict is:
**it passes,
with the conditions above,
and the design's promise about cache headers is wrong about what the tool can do.**

## Disagreements with the design and the decisions file

Each is reported,
not changed here;
the design and the decisions file are not this run's to edit.

1.  **The dependency has no name in the design,
    and the name in circulation does not exist.**
    Design Part 3 and the decisions file's sixth round say "Fastly's static publisher";
    Part 2 step 10 names only the folder `package/ssg/aquati.cat/fastly-serve/`.
    The one name in circulation,
    `@fastly/compute-js-static-publisher`,
    answers 404 on npm and on GitHub,
    and the package's own `MIGRATING.md` repeats that wrong form.
    The dependency is `@fastly/compute-js-static-publish`,
    so the design needs the name before its control ("the pinned dependency in
    `package/ssg/aquati.cat/fastly-serve/package.json` matches it") can be checked by anyone.
2.  **The cache headers cannot come from the publisher's configuration.**
    The design says the mirrors carry their cache policy "in the publisher's configuration for Fastly" (design,
    "The cache headers the README promises").
    Measured:
    HTML and every non-static file get no `Cache-Control` at all,
    and static items get `max-age=31536000` with neither `public` nor `immutable`.
    Either the design accepts the difference,
    which means a visitor's browser may reuse an HTML page on its own heuristic,
    or the app needs a few lines of `src/index.js` that set the headers,
    which is a design change and returns to the owner.
    I did not test that patch;
    it is a new code path.
3.  **`.zst` companions have to be excluded on this mirror.**
    The design says the build release holds `dist/` with its `.zst` files and that "the mirrors compress on their own",
    and separately that the publisher's `rootDir` is `dist/`.
    Published as-is,
    the 187 `.zst` files become 187 public `application/octet-stream` URLs and 187 more KV items (measured).
4.  **No cleanup or retention step exists in the design's Fastly plan.**
    Each publish adds content-hashed blobs and a collection;
    `clean --delete-expired-collections` and an expiry rule are what bound that,
    and neither appears in the design's publish or rollback steps.
5.  **"Promote the previous collection" names a command the plan has nothing for.**
    `collections promote` copies a named collection to another name.
    The design publishes straight to `live`,
    so the rollback its
    own text describes is a republish of the older build to `live` (which `publish:fastly --build <older>` does),
    not a promote.
    The wording should say so.
6.  **A missing app deploy would make the first publish look broken.**
    The design's `fastly` job publishes content;
    the service and its KV binding come from a deploy step that the runbook has to do first,
    and a publish against an unbound store fails at request time,
    not at publish time.
7.  **`manifest.webmanifest` differs from the origin.**
    The origin (Caddy) sends a manifest content type;
    the mirror sends `application/octet-stream` unless the publish task adds a `contentTypes` entry.
    That is visitor-visible in a browser that refuses the manifest.
8.  **Byte ranges are not honoured.**
    A `Range` request gets the whole file with 200 (measured on the PDF).
    The origin honours ranges.
    This is a difference the design's sweep will not catch,
    because it fetches whole pages.
9.  **The design's Part 5 item 6 is already answered**:
    the publisher does serve the not-found page to a request that accepts HTML,
    and does not to one that sends `Accept: image/*`,
    and `autoIndex` resolves `/en` to `en/index.html` (measured).
    The item can close on this record,
    with the runbook check kept as a confirmation on the real service.

## Questions for the owner

None of these can be answered by measurement;
each is a choosable value.

1.  Are the cache headers a promise to visitors,
    or a preference?
    If a promise,
    either the design gains a small header shim in the app (a new code path to test) or the
    route returns to the VCL plus Object Storage fallback,
    which delivers them exactly.
    Measured context:
    the publisher cannot send `no-cache` for HTML at all.
2.  Should `/en/...mdx` sources be served on the mirror at all?
    The origin serves them with a default type;
    the mirror serves them as `application/octet-stream`,
    and they are 36 extra files and items.
    Excluding them is one `assetInclusionTest` line.
3.  The design's Part 5 items 4 and 6 (the certificate carry-over,
    the not-found behaviour on a real service) remain the owner's,
    on the throwaway service,
    as the design says.

## What would change this verdict

- A Fastly decision to retire the publisher,
  or a Labs terms page that forbids production use:
  reopens C4 and the fallback.
- The Hono watcher failure turning out to affect the `plain` template or the publish path:
  a failed relevant suite would fail the candidate rather than score it.
- A measured cold-request CPU time near the 50 ms budget on a real POP:
  2.45 MiB images are served from the KV Store,
  and the design's sweep does not measure edge CPU.
- A purge or binding behaviour that makes a publish visible only after a redeploy:
  that would break hard constraint 3.
- The owner deciding the cache-header promise is hard:
  the ranking flips to the fallback (see Sensitivity).

## Evidence limits

- No live Fastly call,
  so nothing here rests on a deployed service.
  Every serving claim is the local Compute server running the same Wasm module the service would run,
  which is the producer's own local environment,
  not the platform.
- The status history,
  the account's plan limits and the Fastly Labs terms could not be read (403 and a page
  that no longer exists).
  Each is named where it bears on a claim.
- The publisher's own deployed test suite,
  its e2e suite,
  and a Wasm rebuild were not run.
- One upstream unit test fails in this environment and is reported,
  not explained.
- The 404 page used in the probe is a stand-in for the page the build will write.
- This record is not approved and not final.
  Only the owner closes a vetting,
  and adoption is a separate action that also writes the decision record the skill's "Adoption boundary" names.
