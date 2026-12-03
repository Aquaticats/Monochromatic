# A person-started publish for aquati.cat and two mirrors that hold their own copies

Status: unapproved and non-final.
Written 2026-12-02T22:00:00-05:00 by a research run, for the owner to accept, amend or reject.
Nothing here is built, and no live resource was changed.
What was done: read the repository's records, read the providers' current documentation,
and measured the three live hostnames with read-only requests.
What is open: the owner's choice among the ranked options, the account and host steps in
"What the owner sets up once", and every item under "Assumptions" that a real run has not met.

This document answers five questions the owner asked on 2026-12-02
(`TODO.site-update-decisions-and-open-questions.md`):
a repeatable deploy, a check that the mirrors serve the same build,
and, in the owner's words, "And make CloudFront and Fastly serve their own static copies."

One owner decision arrived after the first draft and is treated as binding here:
the mirrors' own copies exist so each name stays up while the Hetzner server is down.
`amazon.aquati.cat`, `mirror.amazon.aquati.cat` and `fastly.aquati.cat` keep serving the last
published build through an origin outage; `aquati.cat` itself still points only at the server,
with no DNS failover.

## How to read this document

Every option below states how it works, what it stores or changes for good, what it gives up,
its pros and cons, and one concrete thing a visitor or the owner sees.
Options are ranked per question, with the reason for every adjacent pair.
Claims about a provider carry the page and the sentence they rest on, as a link whose text
fragment is the sentence itself.
Claims about this repository carry a path and a line.
Claims about today's live behaviour are measurements this run made on 2026-12-02 and 2026-12-03,
by plain read-only `curl` against `https://aquati.cat/`, `https://amazon.aquati.cat/` and
`https://fastly.aquati.cat/`.

## What exists today, measured

### One origin, three names, no copies

`amazon.aquati.cat` and `mirror.amazon.aquati.cat` are a CloudFront distribution whose origin is
`https://aquati.cat`, with a viewer-request function that overrides origin Host and SNI
(`package/ssg/aquati.cat/cloudfront/README.md`).
`fastly.aquati.cat` is a Fastly VCL service whose backend is named `Hetzner` at `aquati.cat:443`
(`doc/troubleshooting/fastly-api-reads-report-live-resources-absent.md`, which read
`[{"name":"Hetzner","address":"aquati.cat","port":443, ...}]` from the version).
So today all three names are views of one machine, and a request that CloudFront and Fastly
do not already hold in cache goes back to Hetzner.
That is exactly what the owner's decision removes.

The same three requests also show the mirrors are not byte-identical copies today, because
each cache decides its own encoding:

- `GET https://aquati.cat/styles.e19e90530e.css` returned `Content-Encoding: zstd`, 2,844 bytes.
- `GET https://amazon.aquati.cat/styles.e19e90530e.css` returned 11,662 bytes with no
  `Content-Encoding`, for a request that advertised gzip and Brotli.
- `GET https://fastly.aquati.cat/styles.e19e90530e.css` returned `Content-Encoding: br`,
  2,466 bytes.

The decoded bytes were the same asset on all three.
Any "same build" check therefore compares decoded digests and the policy headers, never the
transferred byte count.

### The cache headers the README promises do not reach a visitor

`package/ssg/aquati.cat/README.md` states the cache contract:
fingerprinted assets get `Cache-Control: public, max-age=31536000, immutable`,
HTML gets `Cache-Control: no-cache`.
`package/ssg/aquati.cat/Caddyfile` implements that with two matchers on the request path.

Measured, no response carried a `Cache-Control` header at all:

- `GET https://aquati.cat/` (HTML), `GET https://aquati.cat/en/about` (clean URL to `en/about.html`)
  and `GET https://aquati.cat/en/about.html` (the literal file).
- `GET https://aquati.cat/styles.e19e90530e.css`, the fingerprinted asset.
- The same two paths on `amazon.aquati.cat` and `fastly.aquati.cat`, which pass the origin's
  headers through.

So the deployed Caddy is not running the repository's site block.
The live origin does serve the build's `.zst` companions (`GET /index.html.zst` answered 200 with
`Content-Type: application/zstd`), while the repository's `Caddyfile` enables no
`precompressed` directive, which is a second sign that the host's configuration is its own file.
This is a defect of ours, not a provider's: the header the README promises a visitor does not exist.

### A missing page answers an empty 404

`GET https://aquati.cat/en/no-such-page` answered `404` with no body and no `Cache-Control`.
The owner has since decided that a removed page answers the site's own not-found page, and the
build writes no `404.html` today (`find dist -type f -name '404.html'` printed nothing).
Both mirrors copy the empty 404.

### The build output, measured

`mise run build` writes `dist/`, which is ignored (`.gitignore:111` holds `dist/`):
432 files, 245 of them without a `.zst` companion, 120 HTML, 29 fingerprinted assets,
4 `index.html` files (root, `en/`, `ca/`, `zh/`), and 36 published `.mdx` sources.
`du` reports 18,781,223 bytes, and the 245 served files tar and gzip to 9,349,719 bytes.
So one build is a single small artifact: a mirror copy costs about 10 MB.
There are no directory index pages other than those four, because every post and tag page is a
flat `foo.html` file.

### The host's firewall decides most of what follows

Two measured properties of the Hetzner host constrain every option:

- Inbound SSH on port 22 is open only to the home ISP ranges and Coolify's ranges
  (`ssh_source_ips_chunks` in `package/config/tofu/hetzner.tf`), not to the internet.
- Outbound is an allowlist on port 443. `cdn_ips` already holds CloudFront's, Fastly's and
  GitHub's published ranges (`local.cdn_ips` in the same file), and it holds no npm registry.
  `doc/troubleshooting/hetzner-firewall.md` states the posture:
  "the firewall only allows outbound HTTPS (port 443) to whitelisted CDN IPs".

The second property means the host can already reach GitHub, CloudFront and Fastly, and cannot
reach `registry.npmjs.org` unless somebody widens the allowlist.

## Constraints that bind every option

- Agents hold no host SSH, no Coolify API token and no Njalla token
  (`doc/runbook/deploy-pnpr-registry.md`, "Why a person runs this").
  A design may ask the owner to set a credential up once.
- A publish is started by a person, once, at the end of an update; a push to `main` does not
  publish.
- The mirrors keep their own copy, so an origin outage leaves them serving the last publish.
- Prefer no long-lived secret where the provider supports a federated identity.
  AWS does (OIDC); Fastly does not, as far as its documentation shows.
- The Free CloudFront flat-rate plan is live and must keep working, or the owner must accept a
  plan change in writing.

## Question 1: how a person-started publish puts a new build on the Hetzner host

Seven routes were weighed. Two of them swap a directory behind the Caddy that already serves
`aquati.cat`, three change what serves the apex, and two keep a credential on one side or the other.

### Option 1: the publish writes the artifact into the mirror's storage, and a timer on the host pulls it

How it works:
the publish workflow uploads the build to the S3 bucket under `builds/<build-id>/` and writes a
pointer object `builds/current.json` last, naming the build id and the artifact's SHA-256.
That bucket is reachable as `https://amazon.aquati.cat/builds/current.json` through the existing
distribution, which the host's allowlist already permits.
A `systemd` timer on the host runs a small receiver every few minutes: it fetches the pointer,
downloads the artifact, checks the SHA-256 and the manifest's file digests, unpacks into
`/srv/aquati.cat/releases/<build-id>/`, and swaps the `current` symlink in one `rename`.
Caddy's `root * /srv/aquati.cat/current` follows the symlink on each request, so no reload is
needed.

What it stores or changes for good:
a releases directory with the previous builds kept for rollback, a symlink, one receiver program
and one timer unit on the host, and the host's Caddyfile root moved to the symlink.
The build id becomes a durable name that both mirrors and the origin can be asked about.

What it gives up:
the origin's deploys depend on CloudFront and S3 being reachable at deploy time (not at serving
time), and on the pointer object being written last and correctly.

Pros:
no new credential is created anywhere: the host only reads a public object over an allowlisted
destination, and the workflow only writes with the identity it already has.
The pull works through the same firewall, the same DNS and the same objects the mirrors use.
Rollback is a symlink rename, and the previous build stays on disk.
Failure is safe: a broken artifact or an unreachable pointer leaves the previous build serving.

Cons:
one new program and one unit on the host, written and reviewed by us.
The receiver must be strict about paths, sizes and digests, because it runs as whatever user
Caddy reads as.
Deploys are pulled, so they land late by up to one timer interval, and the publish's own check
must wait for that.

What the owner sees:
after clicking "Run workflow", the run finishes with a report, and within the timer interval
`https://aquati.cat/site-build.json` names the new build id, with no shell on the host.

### Option 2: a GitHub Release asset that the timer pulls

How it works:
the same publish workflow attaches `site-<build-id>.tar.zst` and its manifest to a GitHub
Release, and the host pulls `https://github.com/<owner>/<repo>/releases/latest/download/site.tar.zst`
or a tag-named asset, verifies, unpacks and swaps exactly as option 1 does.

What it stores or changes for good:
a release per publish, the same releases directory and timer on the host, and GitHub becomes the
deploy channel for the origin.

What it gives up:
the artifact is stored twice (release and bucket), and the "latest" URL is decided by which
release is newest in the whole repository, not by the site.

Pros:
GitHub's documented stable download URL removes the need for a pointer object.
Release assets are public, so the host still needs no credential.

Cons:
this repository already publishes other releases (`crate-release.yml`, `npm-release.yml`), so
`releases/latest` can name something that is not a site build; a dedicated tag scheme or a
"latest" check is then needed.
GitHub's asset download host is not obviously inside `api.github.com/meta`'s published ranges, so
the allowlist question is open until measured on the host.
GitHub becomes a serving-path dependency for deploys.

What the owner sees:
the same result as option 1, with one more place a build is published and one more thing to
explain when a release list is read.

### Option 3: the workflow publishes a container image, and Coolify pulls it through its deploy webhook

How it works:
the workflow builds the site once, copies `dist/` into a small Caddy image, pushes it to
`ghcr.io`, then calls Coolify's deploy webhook for one resource.
Coolify pulls the image and recreates the container; the host's Caddy keeps the certificate and
proxies `aquati.cat` to the container, exactly as it already does for pnpr.
Coolify documents this shape: "GitHub Actions | Build and publish an image in GitHub before
Coolify deploys it."
`ghcr.io` is already allowlisted on the host, because the pnpr image comes from there
(`doc/runbook/deploy-pnpr-registry.md`, Setup).

What it stores or changes for good:
the apex is served by a container instead of a directory; Coolify owns the container's lifecycle,
health check and rollback to a previous image.

What it gives up:
the directory-and-symlink model, and one new long-lived secret: the deploy webhook URL, which is
a capability that triggers a deployment.

Pros:
no build on the host and no SSH; the host only pulls an image it already has a route for.
Coolify's own rollback and deployment log are free.

Cons:
the apex stops being a plain static directory, which is a bigger change than the owner asked for.
The webhook URL is a secret in GitHub that can trigger deploys; if stolen, an attacker can force a
redeploy of whatever image tag the resource points at.
A container adds a runtime (Caddy in the image) where the host already has Caddy.

What the owner sees:
Coolify's deployment page shows a new deployment per publish, and the site's `Server` header and
`Last-Modified` come from the image's files.

### Option 4: Coolify builds the site from the repository

How it works:
a Coolify application with the GitHub App source that pnpr already uses, automatic deployment
off, and a Dockerfile in the repository that clones with history, runs the mise build and copies
`dist/` into a Caddy image. The owner clicks Deploy; Coolify builds on the host.

What it stores or changes for good:
a Coolify application, a Dockerfile, and a build cache on the host.

What it gives up:
the build leaves a CI runner and happens on a small server behind an allowlist-only firewall.

Pros:
the pnpr precedent, including watch paths and Coolify's log, and no publish credential at all
beyond the GitHub App Coolify already holds.

Cons:
Coolify's "Static" build pack cannot do this at all: "The Static build pack packages files
already present in the Git repository into an Nginx image" and "It does not run a framework build
command", while `dist/` is ignored by Git.
A Dockerfile build needs `registry.npmjs.org`, the pnpm store, and the pagefind binary, none of
which the firewall allows today, so the allowlist grows for a build that runs once a month.
The build also needs git history for the post dates (`src/lib/git-dates.ts`), which is a clone
property Coolify controls, not us.

What the owner sees:
a Coolify deployment log with a multi-minute image build, and a failure whose cause is a
package-fetch timeout whenever the allowlist drifts.

### Option 5: a runbook the owner runs from this machine

How it works:
`mise run build`, then the owner's existing habit of copying the result to the server over their
own SSH, written down as numbered steps with checks.

What it stores or changes for good:
nothing new, and a document.

What it gives up:
nothing changes, including the part where nobody remembers the steps: the owner answered
"I don't remember, you come up with your own ideas."

Pros:
zero new infrastructure, zero new credentials, immediate.

Cons:
not repeatable by anyone but the owner, not verifiable afterwards, and the reason this design
exists at all.

What the owner sees:
a terminal and a checklist.

### Option 6: a self-hosted GitHub Actions runner on the host

How it works:
the host runs a runner that connects outbound to GitHub; the publish workflow's final job runs
there, downloads the artifact from option 1 or 2, and swaps the directory locally.

What it stores or changes for good:
a runner service, a registration credential and a runner user on the host.

What it gives up:
inbound SSH (good) in exchange for letting repository-controlled workflow code execute on the
host.

Pros:
no puller program of our own, and the deployment log lives in the same workflow run.

Cons:
any workflow that can be dispatched to that runner runs on the host, so one bad commit is one
compromised machine, and pnpr's host holds a registry volume.
It is a service to patch and watch, for a job that copies ten megabytes a month.

What the owner sees:
a job that runs on `self-hosted` in the Actions UI, and a runner that must be re-registered when
it breaks.

### Option 7: the workflow pushes over SSH with a key limited to one command

How it works:
the workflow holds an ed25519 private key whose public half sits in `authorized_keys` with
`command="/usr/local/bin/aquati-cat-receive",restrict`; it pipes the artifact to that receiver,
which verifies, unpacks and swaps.

What it stores or changes for good:
a long-lived private key in GitHub, a forced-command receiver on the host, and an inbound SSH
rule for GitHub's ranges.

What it gives up:
the "no agent and no workflow holds SSH to the host" property, in the weakest possible form.

Pros:
push semantics are simple, the receiver is small, and success is known at the end of the run.

Cons:
inbound port 22 is closed to everything but home ISP and Coolify ranges today, so this route needs
a firewall change with GitHub's address ranges kept fresh.
If the key leaks, the attacker can replace the site; and a bug in the receiver turns that into
code execution.

What the owner sees:
a firewall change, a key in a settings page, and a deploy that works until the runner's address
range moves.

### Ranking: 1 > 2 > 3 > 4 > 5 > 6 > 7

- 1 before 2: both create no host credential, but option 1 reads the artifact through a destination
  the host's allowlist already names (CloudFront's ranges), while option 2 adds GitHub as the deploy
  channel and leaves the release-asset host's allowlist membership unmeasured, and this repository
  already publishes releases that are not site builds.
- 2 before 3: option 2 adds no long-lived secret and keeps the apex served by a plain directory,
  while option 3 adds a deploy webhook that is a secret capable of triggering deployments and
  replaces the apex's static directory with a container.
- 3 before 4: option 3 builds once on a runner and lets the host only pull an image over an
  allowlisted registry, while option 4 builds behind the allowlist-only firewall, which then needs
  npm and pagefind destinations kept fresh for a monthly job.
- 4 before 5: option 4 is repeatable and logged by a machine, while option 5 is the manual habit
  whose steps the owner has recorded as forgotten.
- 5 before 6: option 5 executes on the owner's terms with no standing code-execution foothold,
  while option 6 lets any merged workflow run code on the host that also holds the pnpr volume.
- 6 before 7: option 6 needs no inbound firewall opening and connects outbound, while option 7
  needs port 22 opened to GitHub's address ranges and keeps a private key that can replace the site.

## Question 2: how CloudFront serves its own copy

### What the Free flat-rate plan permits, with the sentences

The plan in force is Free, and its published feature matrix is decisive:

- One distribution, one apex domain: "Each pricing plan covers one CloudFront distribution with up
  to one apex (root) domain that combines essential features and services into one monthly price."
- Custom cache policies are not in Free: the "Custom caching rules" row is empty in the Free and
  Pro columns and marked Yes in Business and Premium.
  That matches what this account already measured: an update was refused with
  "Distributions with the Free pricing plan can't have the following features: Custom cache policy"
  (`doc/troubleshooting/aws-cloudfront-mirror.md`).
- An S3 origin with OAC is in Free: the "Origin Access Control (OAC)" row is Yes in every column.
- CloudFront Functions are in Free: the "Serverless edge compute" row is Yes in every column.
- An edge key-value store is not in Free: the "Edge key-value store" row is empty in Free and Yes
  from Pro up.
- Automatic origin failover is Premium only, so one distribution cannot fail over to the
  server when the S3 copy is unavailable.
- Free covers 5 cache behaviors, 1 M requests and 100 GB of transfer a month, and 5 GB of S3
  Standard storage credits.

Two further facts constrain the design:

- The managed cache policy this distribution already uses honours the origin's `Cache-Control` and
  adds no minimum TTL: "This policy is designed for use with an origin that returns Cache-Control
  HTTP response headers and does not serve different content based on values present in the query
  string." It keys on `Host`, all cookies, and all query strings.
  `CachingOptimized`, by contrast, has a one-second minimum and a one-day default TTL, so it would
  ignore the `no-cache` the site needs on HTML.
- A function cannot be shared with another distribution on a pricing plan:
  "You can't subscribe a distribution to a pricing plan if the distribution is already associated
  with any of the following resources that are already associated with other distributions", and
  the list names CloudFront Functions.
  This is why the existing origin-override function had to be detached from the fixture.

### Option 1: an S3 bucket with OAC, one viewer-request function, and headers in object metadata

How it works:
the publish uploads the 245 served files to a private bucket, each with `Cache-Control` and
`Content-Type` metadata copied from the publish's own table (fingerprinted assets immutable for a
year, HTML `no-cache`, `site-build.json` `no-cache`).
The distribution's origin becomes that bucket with OAC; the object keys are the paths the site
uses, plus one alias per directory index (`en.html` beside `en/index.html`, and the same for `ca`
and `zh`).
One CloudFront Function on viewer-request rewrites a trailing slash to `index.html` and an
extensionless path to `.html`. CloudFront's own example rewrites to `<path>/index.html` instead,
which suits a directory-per-page layout, and this build writes flat files, so the extension is
what gets appended.
Custom error responses map both `403` and `404` to `/404.html` with status 404, because a private
bucket answers a missing key with `403` when the distribution may read objects but not list the
bucket.
Object compression is set to on, "set the Compress, EnableAcceptEncodingGzip, and
EnableAcceptEncodingBrotli parameters to true", and no cache behavior's policy changes.

What it stores or changes for good:
a bucket that is the canonical copy for two hostnames, a function, a set of custom error responses,
and a publish step that computes metadata per file.
The distribution's origin stops being the server.

What it gives up:
the origin-override function (no longer needed), the assumption that Caddy's `try_files` decides
clean URLs, and 5 GB of the plan's S3 credit per ten thousand builds at this size.

Pros:
the smallest diff to the live distribution: same aliases, same certificate, same cache policy,
same pricing plan, one behavior, and a function that only rewrites.
It keeps serving through an origin outage by construction, which is the owner's decision.
Failures are visible: a missing object is a 404 with the site's own page.

Cons:
the clean-URL rule now lives in two places that must agree (the function's rewrite and the alias
keys the publish writes), so the publish must assert them together.
`zstd` is not served: CloudFront's own compression is gzip and Brotli, so this copy transfers more
bytes than the origin's `zstd` pass-through.
The managed policy keys on all cookies and query strings, which splits the cache for a visitor who
carries a cookie; the site sets none today.

What a visitor sees:
`https://amazon.aquati.cat/en/about` answers 200 with the page, the fingerprinted CSS carries
`Cache-Control: public, max-age=31536000, immutable`, and `/en/no-such-page` answers 404 with the
site's not-found page instead of an empty body.

### Option 2: the same, with the route table inside the function

How it works:
the function carries a list of directory paths in its source and rewrites only those, so no alias
keys are published. The 10 KB function limit is not adjustable, and the route table has to be
republished with the code on every publish that adds or removes a page.

What it stores or changes for good:
a function that changes with content, and a second publish step that uploads and publishes it.

What it gives up:
the separation between content and code, and the bucket's keys stop describing the site exactly.

Pros:
no duplicate objects, and the function needs no convention about aliases.

Cons:
every content publish touches a function, which is the object type a pricing plan forbids sharing
and which the existing record already shows is fiddly to move between distributions.

What a visitor sees:
the same pages as option 1.

### Option 3: the same, with the route table in a KeyValueStore

How it works:
the route table lives in a CloudFront KeyValueStore that the function reads; the publish updates
the store instead of the function.

What it stores or changes for good:
a key-value store and its association, which the Free plan does not include.

What it gives up:
the Free plan, for one row of the matrix.

Pros:
content and code stay separate, and the function never changes.

Cons:
the plan change is a billing decision, and the key-value store is exactly the feature the matrix
withholds from Free.

What a visitor sees:
the same pages, at a higher monthly price.

### Option 4: keep fetching the origin

How it works:
nothing changes.

What it stores or changes for good:
nothing.

What it gives up:
the owner's decision: both AWS hostnames go dark when the server does.

Pros:
zero risk, zero work, and it is what runs today.

Cons:
it does not do what was asked, and the mirror check would have nothing distinct to compare.

What a visitor sees:
today's behaviour, including `x-cache: Miss from cloudfront` and a 502 when the server is down.

### Option 5: the S3 website endpoint as the origin

Excluded by two documented facts rather than ranked:
the website endpoint does not support origin HTTPS and does not support OAC, which
`doc/troubleshooting/aws-cloudfront-mirror.md` already records under "Publish a separate
static-artifact replica".
A private bucket with OAC and the REST endpoint is the supported shape.

### Ranking: 1 > 2 > 3 > 4, with 5 excluded

- 1 before 2: option 1 changes content only when content changes and keeps the function stable,
  while option 2 republishes a function on every page addition and removal and so couples content
  to the object a pricing plan will not let two distributions share.
- 2 before 3: option 2 stays inside the Free plan, while option 3 needs a plan the owner has not
  agreed to buy.
- 3 before 4: option 3 meets the owner's decision at a price, while option 4 does not meet it at
  any price.

## Question 3: how Fastly serves its own copy

### What Fastly permits and charges, with the sentences

- Full-Site Delivery includes 100 GB of bandwidth and 1 M requests a month free.
- Compute includes 10 M compute requests a month free.
- Key Value Store includes 1 GB of storage, 100,000 Class A operations and 1 M Class B operations a
  month free.
- Object Storage includes 5 GB of storage, 1,000 Class A operations and 10,000 Class B operations a
  month free, and "Fastly Object Storage is an add-on and is priced in addition to Fastly services."
- Object Storage cannot be public: "Public access (i.e., unauthenticated access to buckets or
  objects) is not supported." Serving from it therefore needs a signed request per fetch, either
  from VCL or from Compute.
- Fastly ignores the directives that make HTML uncacheable at the origin: "Directives ignored by
  Fastly include, but are not limited to, `Cache-Control: no-cache`, `Cache-Control: no-store`, and
  `Cache-Control: must-revalidate`." Its edge cache therefore has to be told, in configuration,
  which responses may not be cached.
- There is no federated identity for automation in Fastly's documentation: the credential
  families are user tokens, whose scopes are `global`, `purge_all`, `purge_select` and
  `global:read`, and account-level automation tokens, which "Only users assigned the superuser role
  can create".

### Option 1: a Compute service running the static publisher over KV Store

How it works:
the repository gains a small Compute app generated from `@fastly/compute-js-static-publish`
(a "Fastly Labs product"), configured with `rootDir` pointing at `dist/`, `server.autoIndex:
['index.html']`, `server.autoExt: ['.html']`, `server.notFoundPageFile: '/404.html'`, and
`server.staticItems` naming the fingerprinted directories.
The publish runs the publisher's `publish-content` against a KV Store, which stores the files under
hashed keys and writes the collection's settings; the service domain stays `fastly.aquati.cat` and
the certificate stays with the name.
Clean URLs, the not-found page and the long TTL on static items come from that server
configuration, not from code we write.

What it stores or changes for good:
a Compute service (a Wasm app) in place of the VCL service, a KV Store holding the content, and a
publish step that writes about 250 assets and their Brotli and gzip variants.
The publisher keeps named collections, so `live` is what visitors get and the previous collection
is what rollback promotes.

What it gives up:
the VCL service and its `Hetzner` backend, and the current cache semantics, because Compute sets
its own cache overrides.

Pros:
the clean-URL, 404 and compression behaviour is existing, tested code rather than VCL we write and
re-verify on every layout change.
Collections give an atomic switch and a one-command rollback, which no other route here offers.
The free read allowance (1 M Class B operations a month) is a hundred times the Object Storage one.

Cons:
it is a new service type: the domain moves from the VCL service to the Compute one, the first
deploy creates the service, and the TLS subscription must be checked against the new binding.
The app is a Node project in the repository with its own build (`js-compute-runtime`), and the
package is a Labs product, not a generally available one.
A purge after each publish needs an API token with `global` scope, "publish-content and
collections with the KV Store (writes) | global".

What a visitor sees:
`https://fastly.aquati.cat/en/about` answers 200 from the Wasm app with no backend fetch, and
`https://fastly.aquati.cat/en/no-such-page` answers the site's not-found page.

### Option 2: the existing VCL service over Fastly Object Storage

How it works:
the service keeps its type, its domain and its certificate; only the backend changes.
The origin becomes `us-east-1.object.fastlystorage.app` with the bucket prefixed to the path, and a
`vcl_miss` snippet signs the request the way Fastly documents:
`set bereq.http.host`, `set bereq.url = "/" var.fosBucket bereq.url`, then
`bereq.awsv4_sign_with_keys(...)`.
Three more pieces of VCL carry the rest: a rewrite of extensionless paths to `.html` and trailing
slashes to `index.html`, the same alias keys option 1 of the previous question uses, and a
`beresp.ttl` of zero for HTML so a publish is visible at once.
`vcl_error` maps a 404 to the site's page.

What it stores or changes for good:
a bucket that is Fastly's own copy, an access key in the service configuration or a secret store,
and VCL that we own, review and test.

What it gives up:
the simplicity of "the origin sends the headers and Varnish caches what it is told", because
Fastly ignores `no-cache`, so the TTL policy becomes ours to state and to verify.

Pros:
the smallest change: no service move, no domain move, no certificate work, no new app.
Everything it needs is documented by Fastly for exactly this bucket.

Cons:
we write and own the clean-URL rewrite, the not-found mapping and the TTL rules, which is the
part the other options get from configuration.
Object Storage's 10,000 free Class B operations a month make edge caching of HTML mandatory, so a
publish has to purge or wait, and the purge needs a `purge_select` token.
The signing snippet only signs `GET` in Fastly's own example, so `HEAD` needs its own branch.

What a visitor sees:
the same pages, with `Cache-Control` now coming from object metadata rather than a missing Caddy
matcher.

### Option 3: a Compute service running the static publisher over Object Storage

How it works:
option 1 with `storageMode: 's3'` and the bucket's endpoint, credentials in a Secret Store linked
to the service as `S3_CREDENTIALS`.

What it stores or changes for good:
everything option 1 stores, plus the bucket and the Secret Store.

What it gives up:
the same as option 1, plus Fastly's larger free read allowance, because reads now count against
Object Storage.

Pros:
the content is in a store an S3 client can inspect and copy, which makes the AWS and Fastly copies
more alike.

Cons:
two credential systems for one copy, and the publisher requires a purge after each publish in this
mode, "The purge after publish-content (S3 storage) | purge_select".

What a visitor sees:
the same pages as option 1.

### Option 4: keep fetching the origin

How it works:
nothing changes.

What it stores or changes for good:
nothing.

What it gives up:
the owner's decision, for the Fastly name too.

Pros and cons:
as in the CloudFront question: zero work, and it does not do the task.

What a visitor sees:
today's behaviour, `x-cache: MISS` and whatever the server answers.

### Option 5: a public Object Storage bucket

Excluded rather than ranked, on Fastly's own sentence: "Public access (i.e., unauthenticated access
to buckets or objects) is not supported."

### Ranking: 1 > 2 > 3 > 4, with 5 excluded

- 1 before 2: both deliver the same visitor experience, but option 1 gets clean URLs, the 404 page
  and the long TTL from configuration that already exists, while option 2 makes us own VCL that
  must be re-verified whenever the page layout changes, and option 1 also keeps a rollback that
  option 2 does not have.
- 2 before 3: option 2 keeps the service, domain and certificate untouched, while option 3 makes
  the same service move as option 1 and then adds a second credential system and a smaller free
  read allowance.
- 3 before 4: option 3 meets the owner's decision with more moving parts, while option 4 does not
  meet it at all.

The margin between 1 and 2 is small and the deciding cost is not effort but risk:
option 1 moves `fastly.aquati.cat` to a new service once, and option 2 leaves a hand-written
rewrite in the serving path forever. If the owner will not move the domain, option 2 is the right
fallback and should be built with the same check.

## Question 4: one build, three places, and the check

### Where the build runs

Three shapes were weighed: build on a GitHub runner, build on this machine, or build twice.

Runner:
one `workflow_dispatch` job on `ubuntu-latest` checks out with full history (the post dates come
from `git log`), sets up the task CLI the way `pnpr-publish.yml` does, runs the build, computes the
artifact and the manifest once, then publishes to each target from those same bytes.
The job holds `id-token: write` for AWS and one Fastly token from the environment.

This machine:
`mise run build` and a publish task that uploads with the owner's credentials.
The build is identical and the upload can be identical, but the credentials would live on the
machine agents work on, and the recorded decision withholds host and provider tokens from agents,
so the owner would have to run it by hand every time.

Twice:
each target builds from the same commit. Never: two builds of the same commit can differ (the
fingerprints are content hashes, so they should not, but the manifest would then have to be
reconciled by hand) and the cost is three builds for one site.

Ranking: runner > this machine > twice.
Runner before this machine because the credential stays in GitHub where the owner can scope,
expire and revoke it, and the run is logged; this machine before twice because one build is the
whole point of publishing once.

### The artifact and the manifest

One tarball and one JSON file, both computed from the same `dist/` walk:

- `site-<build-id>.tar.gz`, where the build id is a second-precise UTC timestamp plus the commit's
  first twelve characters, holding the served files only (`.zst` companions stay on the origin).
- `site-build.json` with `schemaVersion`, `build`, `commit`, `builtAt`, and for every served path
  its `sha256`, byte count, `contentType` and `cacheControl`.
  Every target serves this file at `/site-build.json`, and the origin put it in the tarball as well.

The publish writes, in this order, on each target:

1. fingerprinted assets, because new HTML may name them and the names are new;
2. `site-build.json`, because it names the file set;
3. the pointer for the origin's timer, `builds/current.json`, on the S3 copy last of all, because
   that write is what starts the origin's swap;
4. stale keys are pruned after the pointer is live, keeping the artifact directory.

That order makes the pointer the single commit point for the origin, and the manifest the single
commit point for the check.

### The mirror check

One implementation, two entry points: the publish workflow's last job, and a task the owner can run
any time (`mise run //package/ssg/aquati.cat:publish:verify`).
It takes the expected manifest and four base URLs (`aquati.cat`, `amazon.aquati.cat`,
`mirror.amazon.aquati.cat`, `fastly.aquati.cat`) and asserts, printing one line per assertion:

- every base serves `/site-build.json` with the same `build` and the same file digests;
- for a fixed route sample (`/`, `/en`, `/en/about`, one tag page, `/ca`), the status code and the
  decoded body's SHA-256 equal the manifest's;
- one fingerprinted asset named by `/` answers `Content-Type` and a decoded digest equal on all
  four, and `Cache-Control: public, max-age=31536000, immutable`;
- HTML answers `Cache-Control: no-cache` on all four, which today it does not anywhere;
- a missing path answers 404 with the not-found page's digest on all four;
- the origin's build matches only after its timer has run, so the job polls with a deadline and
  fails loudly instead of passing early.

Options for the check's shape, ranked:
the workflow job (recommended) before a hosted monitor because the check runs at the moment a
publish is in doubt and needs no new service or credential; a hosted monitor before "no check"
because the owner asked for a check after each publish.

The check cannot compare transferred bytes, because the three names legitimately encode differently
(measured above: `zstd`, identity, `br` for one stylesheet).
It compares decoded bodies and the policy headers, which is what a visitor and a cache actually see.

## Question 5: credentials, route by route

AWS, one role and no key: an IAM OIDC provider for `token.actions.githubusercontent.com`, and a role
whose trust policy names the repository and the environment, since "If you use a workflow with an
environment, the `sub` field must reference the environment name".
The workflow assumes it through `aws-actions/configure-aws-credentials`, so
"OpenID Connect (OIDC) allows your GitHub Actions workflows to access resources in Amazon Web
Services (AWS), without needing to store the AWS credentials as long-lived GitHub secrets."
The role's policy is limited to `s3:PutObject`, `s3:DeleteObject` and `s3:ListBucket` on the site
bucket's prefix.
If stolen: whoever can run a workflow on the trusted ref can replace the site's objects in that
bucket, and nothing else in the account.
Set up by: the owner, once, in the IAM console, and the provider is per account, so only once ever.

Fastly, one token and no federation: an automation token, or a user token, scoped to the one
service, with `global` for publishing content to KV Store or Object Storage and `purge_select` for
the purge, stored as the `FASTLY_API_TOKEN` secret in GitHub.
The pnpr credential decides why this is not shared with agents: the same reason the owner withheld
the Coolify and Njalla tokens.
If stolen: it can write the service's content and purge its cache, so it can replace what
`fastly.aquati.cat` serves, and it cannot touch another service if it was limited to one.
Set up by: the owner, once, in the Fastly control panel, because "Only users assigned the superuser
role can create automation tokens."

The origin, no credential: the timer reads one public object over a destination the firewall
already allows, and holds nothing that a provider issued.
If stolen: nothing to steal.
Set up by: the owner, once, over SSH, which is the one place the owner's own access is used.

GitHub, the workflow's own token: `GITHUB_TOKEN` with `contents: read`, and `id-token: write` for
the AWS federation; no stored secret exists for either.
If stolen: it expires with the job.

The owner-held credentials stay where they are: host SSH, the Coolify API token and the Njalla
token are used once during setup and never by an agent or a workflow.

Least privilege, ranked by what a leak buys an attacker:
the origin's timer (nothing) before the AWS role (one bucket) before the Fastly token (one
service's content) before the Coolify deploy webhook (triggering deploys) before a host SSH key
(replacing the site, and possibly the host).

## The design end to end

What the owner sets up once, and what each step needs:

1. In AWS, a private S3 bucket for the site, an OAC, and the OIDC provider and role above.
2. On the existing CloudFront distribution: the origin becomes the bucket, the origin-override
   function is detached, one rewrite function is attached, both `403` and `404` map to
   `/404.html`, and compression is switched on.
3. In Fastly, one service decision: keep the VCL service and point it at Object Storage (option 2
   of question 3), or create a Compute service and move `fastly.aquati.cat` to it (option 1).
4. On the host, over SSH: a releases directory, the receiver, one `systemd` timer, and the Caddy
   site block's root pointed at the `current` symlink.
   The receiver verifies the artifact's SHA-256 and every file digest in the manifest before the
   swap, refuses any path that escapes the release directory, and writes nothing outside it.
5. In GitHub, a `production` environment with required reviewers, so a publish is a person's click,
   and the `FASTLY_API_TOKEN` secret.

What a publish does, and what a person sees:

1. A person runs the `site-publish` workflow for the commit they choose, and approves the
   environment.
2. One job builds, computes the artifact and the manifest, uploads to the bucket and to Fastly, and
   writes the pointer last, printing each target's result and the build id.
3. A second job runs the mirror check with a deadline long enough for the host's timer, and prints
   one line per assertion.
4. The owner reads the run's summary: build id, commit, the four URLs' `site-build.json` digests,
   and any assertion that failed.

What a rollback does:

- Origin: `ln --symbolic --no-dereference --force` to the previous release directory, which is on
  disk, or re-run the publish for the previous commit.
- CloudFront: re-run the publish for the previous commit, because the objects are keyed by path;
  the previous artifact stays in `builds/`.
- Fastly, Compute route: promote the previous collection, which is one command.
- Fastly, VCL route: re-run the publish for the previous commit, then purge.

What is left open by this design:

- The site publishes no `404.html` today, and both mirror routes need one, so the build must gain
  it before any of this lands.
- The origin's Caddyfile is not in this repository in its deployed form, so the site block change
  is the owner's, and the `Cache-Control` defect measured above may disappear or persist with it.
- `zstd` is served by the origin only; the mirrors send gzip and Brotli. The check treats that as
  expected, and the README should say so.

## Facts, assumptions, limits

Facts, measured by this run or read from this repository:

- The three names answer from one origin today, with identical decoded homepage bytes and different
  encodings for one stylesheet.
- No `Cache-Control` header reaches a visitor from any of the three names, against the README's
  promise and the repository's `Caddyfile`.
- A missing page answers an empty 404.
- The build is 432 files, 245 served, about 9.3 MB compressed.
- Inbound 22 is limited to home ISP and Coolify ranges; outbound 443 is an allowlist that already
  names GitHub, CloudFront and Fastly.
- The Free CloudFront plan has no custom cache policy, no key-value store and no origin failover,
  and does have OAC and CloudFront Functions.
- Fastly ignores `Cache-Control: no-cache` for its own caching, and Object Storage cannot be public.

Assumptions, unverified by a real run:

- That the host can reach CloudFront on 443 for the artifact and the pointer; `cdn_ips` includes
  CloudFront's published ranges, but no request from the host was made.
- That the host can resolve and fetch `release-assets.githubusercontent.com` if option 2 of
  question 1 is chosen; `api.github.com/meta` does not obviously list it, so this needs one `curl`
  from the host before that route is picked.
- That moving `fastly.aquati.cat` from the VCL service to a Compute service keeps the existing
  Certainly subscription and certificate; the record shows the subscription is per name, and no
  move was tried.
- That `s3:GetObject` alone makes a missing key answer 403 from a private bucket behind OAC, which
  is why both `403` and `404` are mapped to the not-found page rather than only `404`.
- That CloudFront's managed `UseOriginCacheControlHeaders` policy honours `no-cache` by
  revalidating rather than by caching for a floor; it has a zero minimum TTL, and the revalidation
  itself was not measured.
- That the static publisher's Wasm app builds from this repository's Node version and that its
  `js-compute-runtime` step needs nothing the toolchain lock does not already hold.

Limits:

- No AWS, Fastly, Coolify, Hetzner or GitHub call was made beyond public documentation reads and
  read-only requests to the three public hostnames.
- The CloudFront and Fastly behaviour described here rests on their documentation and on this
  repository's own record of that account, not on a configuration change made now.
- The option cost estimates name published free allowances, not an invoice.

## Where I disagree with the brief's reading

The brief's reading was: a workflow started by hand builds once, uploads to S3 and Fastly with OIDC
or a scoped token, and publishes a release asset that the host pulls, so no agent and no workflow
holds SSH to the host.

I agree with the shape and disagree with two details.

- The pull source should be the mirror's own object store, not a GitHub Release.
  This repository publishes releases for other things, so `releases/latest` is not a site
  pointer, and the release-asset download host is not obviously inside the firewall's GitHub
  ranges. A pointer object written last in the same bucket gives one commit point, one allowlisted
  destination, and the same object the check already reads.
- The three targets should not each be given "the build" by a different mechanism.
  One artifact, one manifest and one order of writes is what makes "the same build in three places"
  checkable at all; a release asset for the origin and separate uploads for the mirrors would leave
  three provenance stories.

I also disagree with one thing the brief did not say, and the measurements did:
the design cannot stop at "put copies in place", because the origin today sends none of the cache
headers the README promises. A copy that reproduces the origin's current headers would reproduce
the defect, so the manifest carries the header policy per file and the check asserts it.

## Open questions for the owner

1. Fastly: move `fastly.aquati.cat` to a Compute service (question 3, option 1), or keep the VCL
   service and point it at Object Storage (option 2)?
   This is the only choice here that changes which kind of service serves a live name.
2. CloudFront: keep the Free plan as it is, with one rewrite function and alias keys, or accept the
   Pro plan for a key-value store route table (question 2, option 3)?
3. The origin's timer interval: a short one makes a publish visible sooner and spends more requests
   against the free allowances; a long one makes the publish's own check wait.
4. The not-found page: the owner decided a removed page answers the site's own not-found page, and
   the build writes none today, so this document assumes the build gains one in the same update.
5. Whether the built `.zst` companions should keep being served by the origin only, or stop being
   built, since no mirror can serve `zstd` and the Caddyfile in this repository enables no
   `precompressed` directive while the host serves them anyway.

## References

Every provider claim above rests on the page linked here, at the text fragment given.

- CloudFront flat-rate plans, features, quotas and unsupported features, at
  "Each pricing plan covers one CloudFront distribution with up to one apex":
  [plan](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/flat-rate-pricing-plan.html#:~:text=Each%20pricing%20plan%20covers%20one%20CloudFront%20distribution) ,
  and at "Edge key-value store":
  [plan-key-value](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/flat-rate-pricing-plan.html#:~:text=Edge%20key%2Dvalue%20store) ,
  and at "You can't subscribe a distribution to a pricing plan if the distribution is already
  associated":
  [plan-associations](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/flat-rate-pricing-plan.html#:~:text=You%20can't%20subscribe%20a%20distribution%20to%20a%20pricing%20plan) ,
  and at "For hobbyists, learners, and developers getting started":
  [plan-tiers](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/flat-rate-pricing-plan.html#:~:text=For%20hobbyists%2C%20learners%2C%20and%20developers) .
- CloudFront quotas, including the 10 KB function size, at "This quota isn't adjustable":
  [quotas](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/cloudfront-limits.html#:~:text=This%20quota%20isn't%20adjustable)
- CloudFront managed cache policies, at "This policy is designed for use with an origin that
  returns Cache-Control HTTP response headers":
  [policies](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/using-managed-cache-policies.html#:~:text=This%20policy%20is%20designed%20for%20use%20with%20an%20origin%20that%20returns%20Cache%2DControl)
- CloudFront compressed files, at "enable both Gzip and Brotli compression formats":
  [compression](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/ServingCompressedFiles.html#:~:text=enable%20both%20Gzip%20and%20Brotli%20compression%20formats)
- CloudFront custom error responses, at "create a custom one that CloudFront returns to the
  viewer":
  [errors](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/GeneratingCustomErrorResponses.html#:~:text=create%20a%20custom%20one%20that%20CloudFront%20returns)
- CloudFront function example that rewrites request URLs, at "Check whether the URI is missing a
  file extension":
  [rewrite](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/example_cloudfront_functions_url_rewrite_single_page_apps_section.html#:~:text=Check%20whether%20the%20URI%20is%20missing%20a%20file%20extension)
- CloudFront with a private S3 origin and OAC, at "OAC helps you secure your origins, such as
  Amazon S3":
  [oac](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/private-content-restricting-access-to-s3.html#:~:text=OAC%20helps%20you%20secure%20your%20origins)
- GitHub OIDC in AWS, at "without needing to store the AWS credentials as long-lived GitHub
  secrets":
  [oidc](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws#:~:text=without%20needing%20to%20store%20the%20AWS%20credentials)
- GitHub release asset download URLs, at "the suffix is /releases/latest/download/asset-name.zip":
  [releases](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases#:~:text=the%20suffix%20is)
- GitHub release asset size limit, at "Each file included in a release must be under 2 GiB":
  [assets](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases#:~:text=under%202%20GiB)
- Fastly pricing and free allowances, at "Class B Operations 10,000 operations free":
  [pricing](https://www.fastly.com/pricing#:~:text=Class%20B%20Operations%2010%2C000%20operations%20free)
- Fastly Object Storage product page, at "Fastly Object Storage is an add-on and is priced in
  addition to Fastly services":
  [object-storage](https://docs.fastly.com/products/object-storage#:~:text=is%20an%20add%2Don%20and%20is%20priced%20in%20addition%20to%20Fastly%20services) ,
  and at "Public access (i.e., unauthenticated access to buckets or objects) is not supported":
  [object-storage-public](https://docs.fastly.com/products/object-storage#:~:text=Public%20access%20(i.e.%2C%20unauthenticated%20access%20to%20buckets%20or%20objects)%20is%20not%20supported) .
- Fastly Object Storage with a VCL service and the SigV4 snippet, at "bereq.awsv4_sign_with_keys":
  [vcl-object-storage](https://www.fastly.com/documentation/guides/platform/object-storage/working-with-object-storage#:~:text=awsv4_sign_with_keys)
- Fastly Compute product page, at "Compute requests":
  [compute](https://docs.fastly.com/products/compute#:~:text=Compute%20Requests)
- Fastly's static publisher for Compute, at "is provided as a Fastly Labs product":
  [static-publisher](https://github.com/fastly/compute-js-static-publish#:~:text=is%20provided%20as%20a%20Fastly%20Labs%20product) ,
  at "notFoundPageFile":
  [static-publisher-404](https://github.com/fastly/compute-js-static-publish#:~:text=notFoundPageFile) ,
  at "List of extensions to automatically apply to a path":
  [static-publisher-ext](https://github.com/fastly/compute-js-static-publish#:~:text=List%20of%20extensions%20to%20automatically%20apply%20to%20a%20path) ,
  and at "storageMode: 'kv-store'":
  [static-publisher-rc](https://github.com/fastly/compute-js-static-publish#:~:text=storageMode%3A%20'kv%2Dstore') .
- Fastly cache control headers, at "Directives ignored by Fastly include, but are not limited
  to":
  [cache-control](https://www.fastly.com/documentation/guides/full-site-delivery/caching/about-cache-control-headers#:~:text=Directives%20ignored%20by%20Fastly%20include)
- Fastly caching best practices, at "Fastly checks headers in this priority order":
  [caching](https://www.fastly.com/documentation/guides/full-site-delivery/caching/caching-best-practices#:~:text=Fastly%20checks%20headers%20in%20this%20priority%20order)
- Fastly personal API tokens and scopes, at "Global API access":
  [tokens](https://www.fastly.com/documentation/guides/organizations-and-accounts/personal-user-profiles/managing-your-personal-api-tokens#:~:text=Global%20API%20access)
- Fastly account-level automation tokens, at "Only users assigned the superuser role can create
  automation tokens":
  [automation](https://www.fastly.com/documentation/guides/organizations-and-accounts/account-members-and-permissions/managing-account-level-api-tokens#:~:text=Only%20users%20assigned%20the%20superuser%20role)
- Coolify build packs, at "The Static build pack packages files already present in the Git
  repository into an Nginx image":
  [coolify-static](https://coolify.io/docs/applications/build-packs/static#:~:text=The%20Static%20build%20pack%20packages%20files%20already%20present)
- Coolify source overview, at "Build and publish an image in GitHub before Coolify deploys it":
  [coolify-github](https://coolify.io/docs/applications/ci-cd/github/overview#:~:text=Build%20and%20publish%20an%20image%20in%20GitHub)
- Coolify API bearer tokens, at "Coolify authenticates protected API requests with Bearer
  tokens":
  [coolify-api](https://coolify.io/docs/api-reference/authorization#:~:text=Coolify%20authenticates%20protected%20API%20requests)
- This repository's own records, cited inline:
  `package/ssg/aquati.cat/README.md`,
  `package/ssg/aquati.cat/Caddyfile`,
  `package/ssg/aquati.cat/cloudfront/README.md`,
  `doc/runbook/deploy-pnpr-registry.md`,
  `doc/troubleshooting/aws-cloudfront-mirror.md`,
  `doc/troubleshooting/fastly-api-reads-report-live-resources-absent.md`,
  `doc/troubleshooting/hetzner-firewall.md`,
  `doc/handover/acm-caa-renewal-blocked.md`,
  `package/config/tofu/hetzner.tf`,
  `.github/workflows/pnpr-publish.yml`.
