# The Flatpak repository of our own for the desktop music player

Status:
planning page for the owner's choices,
written on 2026-12-26 UTC at worktree branch `feat/music-player-desktop-app-a-flatpak-repository-of-our-own`.
No workflow step was added,
no repository,
site,
account or key was created,
and no release was published.
The project's requirement is D153 in
[`package/music-player/design/decisions.md`](../../package/music-player/design/decisions.md):
"People get the Flatpak from a repository of our own,
so that updates come by themselves,
and also as a single file to download,
which brings none.
Not Flathub",
chosen by the owner on 2026-12-24.
Everything marked **Written by Claude** is judgement,
not an owner decision.
The owner's choices of host and key holder are still open.

## What was read and what was run

Sources read for the format and commands:
the Flatpak documentation repository at commit `5a6b0c1df0921e503b75b2f6e4bdf335404c0989`
([hosting a repository][flatpak-hosting],
[repositories][flatpak-repositories],
[single-file bundles][flatpak-bundles],
[builder signing][flatpak-builder-signing]),
the Flatpak source at commit `7f83d9ed987b3bc00aeff005cca4ff7df09f635a`
([import bundle manual][flatpak-import-manual],
[update repo manual][flatpak-update-manual],
[remote modify manual][flatpak-remote-modify]),
and the OSTree documents [formats][ostree-formats],
[repository][ostree-repo] and [repository management][ostree-repository-management].

The repository that already builds the desktop application is the [Flatpak build script][flatpak-build-script],
with its [Flatpak manifest][flatpak-manifest],
and the release job in
[`.github/workflows/music-player-release.yml`](../../.github/workflows/music-player-release.yml).
That job already builds one single file,
`dev.monochromatic.musicplayer.flatpak`,
published as the dry-run artifact `asset-linux-flatpak-x64`.
The trial used that artifact from run `51723983874`:
12,380,928 bytes,
version `0.1.21`.

The trial ran on one rented Google Cloud spot machine,
`c3-standard-4`,
4 vCPUs,
16 GiB,
in `us-south1-a`,
at 0.021408 USD per hour,
created at 2026-12-26T00:48:23Z and destroyed at 2026-12-26T01:06:54Z.
It ran Flatpak 1.14.6,
libostree 2024.5 and nginx 1.24.0.
The web server served a plain directory over loopback HTTP,
the same shape as a static host.
Two throwaway RSA signing keys were made inside the machine,
signing keys A and B,
and died with it.
No daemon was started on the owner's machine,
no synthetic load was run,
and the raw logs,
measurements and stage scripts are kept in [the evidence folder](music-player-desktop-the-flatpak-repository-of-our-own-evidence/).

## How a Flatpak repository is shaped and what its parts do

The format is documented as a static file tree for any static web server:
OSTree calls "Amazon S3 and CDNs a canonical target,
as well as a stock static nginx server" ([formats][ostree-formats]),
and the Flatpak hosting page recommends HTTP keep-alive
because the archive format pulls one file per file
([hosting][flatpak-hosting]).
The repository mode is still named `archive-z2` in its config,
though OSTree calls it the modern `archive` format:
each file content object is gzip-compressed as a `.filez` file under `objects/`,
while metadata objects are uncompressed
([formats][ostree-formats]).
A commit,
a tree object,
a metadata object and content objects form the history,
and refs under `refs/heads/` name the current commits
([repository][ostree-repo]).
This is a content-addressed tree,
not a web site of versioned download links.

The trial repository held:
`config`,
`refs/heads/app/dev.monochromatic.musicplayer/x86_64/stable`,
`objects/` with `.commit`,
`.commitmeta`,
`.dirtree`,
`.dirmeta` and `.filez` files,
`deltas/<prefix>/<from>-<to>/superblock` and numbered parts under `deltas/`,
`delta-indexes/<prefix>/<name>.index`,
legacy `summary` and `summary.sig`,
and the newer `summary.idx`,
`summary.idx.sig` and `summaries/<hash>.gz` or `.delta` with `.idx.sig`.
Flatpak 1.14.6 asked for `summary.idx` first,
then the signature,
then a summary file,
so the two summary generations belong to the same published tree.

`flatpak build-import-bundle` imports a bundle file into a repository
([import bundle manual][flatpak-import-manual]).
It updates the app ref,
adds the commit and its objects,
and signs the commit with `--gpg-sign=KEYID`,
which may be repeated for more keys.
`--no-update-summary` holds back the summary while more operations run;
until `build-update-repo` runs,
the repository is "not useful for serving over http" ([import bundle manual][flatpak-import-manual]).
The trial had to create the repository first with `ostree --repo=... init --mode=archive`:
the import failed before that.

`flatpak build-update-repo` writes the summary that lists the refs and static deltas
and makes the directory usable as a remote
([update repo manual][flatpak-update-manual]).
`--generate-static-deltas` creates a from-nothing delta and a delta from each retained commit,
both as single files that hold the difference
([update repo manual][flatpak-update-manual],
[formats][ostree-formats]).
A static delta is either one file with the tree data,
or a superblock and numbered parts,
and it may name "fallback objects" that are fetched separately as ordinary files
([formats][ostree-formats]).
`--gpg-sign=KEYID` signs the summary and may be repeated;
`--gpg-import=FILE` imports a public key into the summary metadata under the key `xa.gpg-keys`,
which Flatpak clients read and add to the remote's trusted keys
([update repo manual][flatpak-update-manual],
[Flatpak source `flatpak-repo-utils.c`][flatpak-repo-utils]).
The manual's `--prune` removes unreferenced objects,
and `--prune-depth` keeps at most that number of old versions,
with `-1` meaning infinite
([update repo manual][flatpak-update-manual]).

A `.flatpakrepo` file is a description that carries the repository's title,
URL,
and base64-encoded GPG key;
`flatpak remote-add --if-not-exists NAME URL` adds it,
and on a desktop it can be clicked
([hosting][flatpak-hosting]).
A `.flatpakref` file describes one application,
with `Name`,
`Branch`,
`Url`,
`RuntimeRepo`,
`IsRuntime`,
and `GPGKey`;
`flatpak install` accepts a URL or a local file,
and it says it contains all the information needed to install
([repositories][flatpak-repositories]).
The trial wrote both files.
The `.flatpakrepo` carried the repo URL and key,
and the `.flatpakref` added `RuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo`.
The application bundle still uses the freedesktop runtime,
so a client without the Flathub remote still needs the runtime;
the trial's first install failed with "requires the runtime org.freedesktop.Platform/x86_64/26.08 which was not found"
until it added Flathub and installed that runtime.
Installing through `.flatpakref` carries the runtime repository in its metadata,
but that install path was not run in this trial.

What a signature protects:
Flatpak's builder documentation says "Every commit to a Flatpak repository should be signed with a GPG signature"
([builder signing][flatpak-builder-signing]).
The summary carries the refs and all static delta checksums,
and it "can also be GPG signed (detached)";
OSTree calls this "the only way to provide GPG signatures (transitively) on deltas" ([repository][ostree-repo]).
Without a trusted key,
Flatpak refuses the summary:
in the wrong-key trial,
`flatpak install` stopped after fetching `summary.idx` and its signature with
`Unable to load summary from remote wrongrepo: Signature made ... using RSA key ID ...` and
`Can't check signature: public key not found`.
The manual notes that verification can be turned off with `--no-gpg-verify`,
but it is not recommended,
and updating such a repository needs root
([builder signing][flatpak-builder-signing]).
The GPG signature binds the repository tree and its deltas to the owner's key;
the content-addressed object names and HTTPS protect transfer separately.

Changing the key later was measured in three steps:
signing a version with both keys,
listing both public keys in the summary,
and waiting until clients have seen that version.
In the trial,
version 3 was signed with keys A and B and both keys were in the summary;
a client that had trusted only A updated successfully,
and `ostree remote gpg-list-keys` then listed both keys.
Version 4 was signed only with B,
with only B in the summary,
and the same client updated successfully because it had already added B to its remote.
A client that missed the overlap failed `flatpak remote-ls` on the B-only repository with
`Can't check signature: public key not found`;
after `flatpak remote-modify --user --gpg-import=pubkey-b.gpg oldkey` it listed the app.
The same repair is documented as `--gpg-import=FILE` on `flatpak remote-modify`
([remote modify manual][flatpak-remote-modify]).
An installed client that missed the overlap window sees a non-fatal fetch warning
and keeps its old version until it imports the new key
or the remote is added again.

## What a version adds and what pruning removes

The trial repository for version `0.1.21`,
signed with key A and with static deltas,
had 70 files including an empty `.lock` file,
69 files served,
and 18,027,994 bytes.
The empty local `.lock` and any `uncompressed-objects-cache/` folder are local build state.
Version `0.1.22`,
made by changing the binary version string and adding a small marker file,
had 103 files and 79,004,042 bytes in the build repository,
of which 17 files and 43,103,844 bytes were the local `uncompressed-objects-cache/` and `.lock`.
The publishable tree was 86 files and 35,900,198 bytes.
The new version added 18 served files and 17,872,572 bytes,
changed `summary` and `summary.idx` by 224 bytes,
and retired one 592-byte summary signature.

A new application version therefore cost about 17.9 MB of server space in this case,
most of it one new 17,758,822-byte `.filez` file,
even though a client updated from the old version with only 39,931 bytes.
The delta compiler produced a from-nothing delta,
a delta from the old commit to the new one,
and summary files;
the old version stays unless pruning removes it.
At one such version per release,
a tree without pruning grows by about 18 MB each time.

Adding the remote from `.flatpakrepo` fetched 4 requests and 4,662 bytes:
the `.flatpakrepo` itself,
`summary.idx`,
`summaries/<hash>.idx.sig`
and `summaries/<hash>.gz`.
The following install fetched 8 requests and 17,927,338 bytes:
the cached summary,
the config,
the delta index and superblock,
a delta part of 71,041 bytes,
a 90,125-byte fallback object,
a 17,758,822-byte fallback object,
and the new commit's metadata.
From no remote or installation to the running app,
the count was 12 requests and 17,932,000 bytes.
Flatpak reported the installed application as 43.1 MB
and started `music-player 0.1.21`.

The update from `0.1.21` to `0.1.22` fetched 8 requests and 39,931 bytes:
the new summary and signature,
a 390-byte summary delta,
the config,
a 322-byte delta index,
a 2,068-byte superblock,
a 32,405-byte delta part,
and the new commit metadata.
It changed the installed version to `0.1.22`,
and the marker file read `version 2`.
The next overlap and B-only updates likewise fetched 8 requests each,
44,620 and 40,273 bytes.

Pruning with `--prune --prune-depth=1` on the two-version copy kept both versions.
It changed only summary files and commit-metadata sidecars:
103 files and 79,004,042 bytes became 107 files and 79,007,768 bytes,
one old 592-byte summary signature was removed,
and five `*.commitmeta2` files were added.
Pruning with `--prune --prune-depth=0` on the four-version copy left only the latest version:
111 files and 71,461,868 bytes became 87 files and 18,069,859 bytes,
removing 28 files and 53,395,016 bytes,
including the old `.filez` objects and old deltas,
and adding four small files.
An old client that updates after this can no longer find a delta from its own commit;
OSTree's documents describe falling back to another delta or objects,
but that fallback was not run in this trial.

## What a person meets when publishing or downloading fails

The trial checked these states on the client,
all with Flatpak 1.14.6:

- Wrong key:
  the client stopped after `summary.idx` and its signature,
  with `Unable to load summary from remote wrongrepo` and `Can't check signature: public key not found`,
  and installed nothing.
- A delta part cut to 100 bytes:
  `flatpak install` failed with
  `While pulling app/dev.monochromatic.musicplayer/x86_64/stable from remote music-player: Input buffer too small`.
  The access log showed the 100-byte part requested repeatedly,
  plus full object fetches.
  Restoring the file and retrying succeeded.
- `summary.idx` swapped before the new summary files existed:
  the client fetched `summary.idx`,
  got HTTP 404 for `summaries/<hash>.idx.sig`,
  fell back to `summary.idx.sig`,
  and finished with exit code 0 and `Warning: Treating remote fetch error as non-fatal ... No such ref ...`
  followed by `Nothing to do.` The installed application still ran.
- `summary.idx` and the new summary files present,
  but the new objects and deltas missing:
  the client printed `Updating app/dev.monochromatic.musicplayer/x86_64/stable`
  and failed with exit code 1 and `Failed to update dev.monochromatic.musicplayer ... Server returned HTTP 404`.
  The old installation remained.
- Every immutable new file uploaded while the old `summary.idx` remained:
  the client saw nothing new,
  exited 0,
  and printed `Nothing to do.`
- The repository removed entirely:
  `flatpak update` exited 0 with `Warning: Treating remote fetch error as non-fatal ... No such ref ...`
  and `Nothing to do.`,
  making 3 requests that all answered 404.
  A new install would fail;
  the installed player remains installed.

The order that avoids a half state is therefore fixed by what the client reads.
Upload all immutable files first:
new `objects/` files,
new `deltas/`,
new `delta-indexes/`,
new `summaries/<hash>.*` files,
the ref and `config`.
Then replace the summary files last,
with `summary` last of all,
through a temporary name and atomic rename where the host allows it.
The measured Flatpak 1.14.6 requested `summary.idx` and the content-addressed `summaries/<hash>.idx.sig`,
so with those hashed files already present,
only `summary.idx` needed the atomic switch in the trial.
The legacy `summary.sig` and `summary.idx.sig` copies have no two-file atomic rename,
so an older client that reads them can see a mismatch for a moment;
a host that replaces the whole site atomically,
as GitHub Pages does,
avoids that window,
but the repository files still must be complete in the deployed tree.
Keep-alive was not counted in this trial,
and no HTTP Range request appeared in the logs.

## Places where the repository could live

**Written by Claude.**
Each option below was worked out to the point where a rule or a limit decides it.
Costs are from the cited page or the repository record,
not from a bill.

### GitHub release assets

Cost:
free for the public repository;
GitHub allows up to 1,000 assets per release,
each under 2 GiB,
with no total size or bandwidth limit
([GitHub releases][gh-releases]).
This repository's releases are immutable,
so a later run cannot add or replace an asset in an existing release
([release decision][music-player-releases]).
Who can write:
people with write access to the repository manage releases;
the release workflow already creates the release with its GitHub token.
How the release workflow would publish:
it would upload each repository file as a release asset name.
Assets have flat names,
not nested paths,
so `objects/ab/...` cannot be requested as a file tree,
and the immutable `summary.idx` cannot be updated when a later version ships.
What a person would type:
nothing for a repository;
the existing single-file `.flatpak` download already works,
and no `flatpak remote-add` exists for it.
What happens when it is gone:
an asset URL returns 404;
the installed app still runs,
but no update exists.
Pros:
already used for the single file,
free,
attested and immutable.
Cons:
cannot serve a nested tree or replace the summary pointer in place;
would put hundreds of assets in every release;
ruled out for the repository,
though it stays the single-file download.

### GitHub Pages of a repository of its own

Cost:
free for a public repository.
GitHub Pages limits a published site to 1 GB,
recommends a source repository under 1 GB,
times deployments out after 10 minutes,
sets a soft bandwidth limit of 100 GB per month,
and a soft limit of 10 builds per hour that does not apply to custom workflows
([GitHub Pages limits][gh-pages-limits]).
The trial's publishable two-version tree was 35.9 MB,
and a pruned one-version tree was 18.07 MB,
so it fits for a long time with pruning;
the site's 1 GB limit would arrive after roughly 50 unpruned versions of this size.
Who can write:
the repository's owner and administrators enable Pages;
a workflow in that repository deploys with `pages: write` and `id-token: write`,
as [`player-page.yml`](../../.github/workflows/player-page.yml) already does.
A repository's Pages site can only be deployed from that repository,
so either the new repository runs the publishing workflow after a release,
or the release workflow here builds and pushes the tree to it with a write token in a protected environment,
the pattern already used by [`site-publish.yml`](../../.github/workflows/site-publish.yml) for `SITE_BUILDS_TOKEN`.
How the release workflow would publish:
after the existing Flatpak build,
import the bundle into an archive repository,
sign the commit and summary,
run `build-update-repo --generate-static-deltas --prune`,
put `music-player.flatpakrepo` and `music-player.flatpakref` at the site root,
then deploy through the Pages actions.
The Pages artifact is a gzipped tar under 10 GB with no symlinks or hard links
([GitHub custom workflows][gh-pages-workflows]).
What a person types:
`flatpak remote-add --if-not-exists music-player https://aquaticats.github.io/<repo>/music-player.flatpakrepo`,
or clicks that `.flatpakrepo` link,
or installs the `.flatpakref`.
What happens when it is gone:
the URL returns 404;
`flatpak update` warns and does nothing,
as measured for the missing repository,
and the installed player keeps running.
Pros:
free in the existing GitHub organization;
no new vendor;
static HTTPS tree with a whole-site atomic deployment,
so no partial upload window;
the trial's pruned tree is far below the limits;
a real Pages workflow already exists as a precedent.
Cons:
needs a new repository and either a token secret or a publishing workflow there;
the 1 GB site and 100 GB per month soft limits still apply;
the name and URL need an owner choice,
and a custom domain would need owner DNS work;
the mobile and public traffic ceiling is a GitHub soft limit.

### GitHub Pages of this repository

Cost:
the same free plan and the same 1 GB,
100 GB per month and 10-minute limits
([GitHub Pages limits][gh-pages-limits]).
Who can write:
the repository's Pages deployment holds `pages: write`;
the existing owner is the player page,
not the Flatpak repository.
[`player-page.yml`](../../.github/workflows/player-page.yml) says the page "owns only the site root"
and its deployment action uploads `package/terminal-recording/player-page/dist/site`
as "the one github-pages artifact".
A Pages deployment replaces the whole site,
so a second workflow deploying the Flatpak tree would erase the player page,
and a player-page deployment would erase the Flatpak tree
([Pages replacement record][pages-replaces]).
How the release workflow would publish:
both products would have to be built into one site tree and deployed together,
or one new workflow would own the site and trigger on both player-page and music-player changes.
The Flatpak repository would live at a path such as
`https://aquaticats.github.io/Monochromatic/flatpak/music-player.flatpakrepo`.
What a person types:
that longer path with `flatpak remote-add`.
What happens when it is gone:
the path returns 404;
updates warn and do nothing;
the player page would also be unavailable if its deployment failed.
Pros:
no new repository;
one existing Pages site and token;
the Flatpak tree fits inside the quota.
Cons:
couples the music-player release to the terminal-recording player page build,
tests and deployment;
both workflows currently own a whole-site artifact,
so one combined deployment path is unavoidable;
a broken page deploy can take the repository down too.

### The hosting this repository already uses

The repository's site already publishes a built tree through
[`site-publish.yml`](../../.github/workflows/site-publish.yml):
one release in `Aquaticats/aquati.cat-builds` with a tar and its signature,
a Hetzner server whose timer runs `systemd-sysupdate`
and moves the `current` symlink that Caddy serves,
then copies in an S3 bucket behind CloudFront and in Fastly's KV store
([site update design][site-update]).
The private npm registry runs separately on the owner's Coolify host behind Caddy
([npm registry decision][private-npm]).
Cost:
the GitHub release is free within GitHub's release limits;
the Hetzner server,
AWS and Fastly are already paid for,
and their bills were not read here.
Who can write:
the site publish workflow holds `SITE_BUILDS_TOKEN` for the builds repository,
AWS credentials and the Fastly token in protected jobs;
`site-publish` runs only by manual `workflow_dispatch` on `main`,
not on a music-player release.
The Coolify host is the owner's;
the deploy runbook records that no host SSH access,
Coolify API token or Njalla DNS token is shared with agents.
How the release workflow would publish:
the Flatpak tree would have to become part of the whole site build and its sweep,
or a separate publish path into the same Caddy root and mirrors would be added;
the existing site release and `systemd-sysupdate` timestamp/wait steps would run for every music-player version.
What a person types:
`flatpak remote-add ... https://aquati.cat/flatpak/music-player.flatpakrepo`,
or a subdomain,
depending on where the route is added.
What happens when it is gone:
the origin or the current mirror returns 404 or falls back to another copy;
updates warn and do nothing;
old copies on mirrors may still answer until their next publish.
Pros:
the owner already runs a static HTTPS origin and two CDN mirrors;
Caddy serves static files and the site is built from this repository;
no new vendor account.
Cons:
a whole-site manual pipeline built for the web site,
not a per-release Flatpak repository;
couples two products,
doubles a full site build/sweep/wait for every player release;
requires expanding site tokens and mirror manifests,
and the origin and mirrors are paid;
the Coolify alternative has a volume with no backup for pnpr,
serves an application registry rather than a static tree,
and needs a new service or Caddy route that agents may not configure.
This option could work with substantial integration,
but it is much more machinery than the Flatpak tree needs.

### Cloudflare R2 object storage

Cost:
Cloudflare's R2 pricing page lists Standard storage at 0.0185 USD per GB-month
and says that rate takes effect on 2027-01-01 for new subscriptions
and 2027-03-15 for existing pay-as-you-go subscriptions;
the free tier includes 10 GB-months of storage,
1 million Class A operations,
10 million Class B operations per month and free egress
([R2 pricing][r2-pricing]).
The trial tree is 18 to 36 MB,
and every install or update makes about 8 GET requests,
far below the free tier.
Who can write:
the owner's Cloudflare account;
the existing LFS worker uses the R2 bucket `monochromatic-lfs`
and per-machine write credentials,
with no R2 keys in the repository
([LFS worker][lfs-worker]).
The `r2.dev` public endpoint is not for production:
Cloudflare gives it a variable rate limit
and recommends a custom domain
([R2 public buckets][r2-public],
[R2 limits][r2-limits]).
A custom domain must be added as a Cloudflare zone in the same account;
the repository's earlier Cloudflare record found that keeping `aquati.cat` DNS at Njalla
makes free partial setup unavailable
([Cloudflare mirror record][cloudflare-mirror]).
A new Worker with a `workers.dev` hostname avoids DNS,
but the Workers Free plan allows 100,000 requests per day and 10 ms CPU per request
([Workers limits][workers-limits]).
How the release workflow would publish:
a new Worker or bucket and Cloudflare API token would be added;
after building the repo,
the workflow uploads all immutable files first and writes `summary` last,
as the trial proved.
What a person types:
`flatpak remote-add --if-not-exists music-player https://<worker>.aquaticat.workers.dev/music-player.flatpakrepo`,
unless the owner moves DNS or pays for a custom-domain route.
What happens when it is gone:
the Worker or bucket returns 404 or an error;
updates warn and do nothing;
the installed app keeps running.
Pros:
already used by this repository for LFS through R2;
no 1 GB site limit,
unlimited storage and objects per bucket,
5 TiB per object,
free egress,
and the free tier covers this tree for a long time;
object uploads fit the measured last-write-of-`summary` order;
no vendor new to the project.
Cons:
requires a new bucket or Worker route and a new credential secret;
`r2.dev` is not for production,
and a custom domain under `aquati.cat` is blocked by the Njalla DNS and Cloudflare plan constraint
recorded in the repository;
a Worker on `workers.dev` is a new service to operate and its free plan is capped at 100,000 requests per day;
more pieces than a Pages site.

## One ranking of the places

**Written by Claude.**
Ranked by how well each place serves a signed,
updatable Flatpak repository tree for this project,
not by what the project uses today.

1.  GitHub Pages of a repository of its own.
2.  Cloudflare R2 object storage through a Worker or custom domain.
3.  GitHub Pages of this repository.
4.  The hosting this repository already uses for aquati.cat and pnpr.
5.  GitHub release assets.

Reasons between neighbours:

- Place 1 beats place 2 because Pages needs no new vendor,
  no bucket or Worker code,
  no new Cloudflare credential,
  and no DNS or Worker daily-request issue;
  its whole-site deploy is atomic,
  and the measured pruned tree at about 18 MB is far under its 1 GB and 100 GB soft limits.
  Its cost is a new repository and a publishing workflow or write token,
  which is small beside a new service.
- Place 2 beats place 3 because R2 keeps the repository independent of the player page's whole-site deployment,
  has no 1 GB site ceiling or 100 GB monthly bandwidth soft limit,
  and has free egress and an existing project account;
  place 3 forces the player page and the repository into one deployment
  and lets either product's failure block the other.
- Place 3 beats place 4 because Pages is a direct static deployment with a small,
  measured tree,
  while the aquati.cat route makes every music-player release rebuild,
  test and sweep the whole web site,
  waits for the origin timer and mirrors,
  and depends on the site's tokens,
  paid server and mirror accounts;
  the Coolify alternative needs a new service and a backup because its pnpr volume has none.
- Place 4 beats place 5 because place 4 can serve a nested tree and replace the summary
  pointer through a static server,
  while release assets cannot serve a tree at all;
  assets remain the right home for the single-file `.flatpak` download.

## Who holds the signing key

**Written by Claude.**
The trial proved both the signing commands and a two-key overlap rotation;
the question is custody and automation.

### In the secrets of the release workflow

How it works:
the private key is stored as an armored GPG private key,
and its passphrase if any,
in GitHub Actions secrets read only by the signing step.
The pattern already exists for Android in
[`music-player-release.yml`](../../.github/workflows/music-player-release.yml):
repository secrets are read only in the release job and only on `main`,
and every other ref signs with a key generated for the run only.
A protected environment,
like the `site-publish` environment used for `SITE_BUILDS_TOKEN`,
can restrict the secret to `main`.
A dry run on a branch would use a throwaway key,
while a real release on `main` signs the repository.
Rotation needs both old and new private keys in secrets for the overlap window:
sign a version with both keys and publish both public keys in the summary and `.flatpakrepo`,
wait for installed clients to update,
then remove the old key from the secrets,
the signature list and the `.flatpakrepo`.
What it stores and changes permanently:
GitHub stores the secret,
write-only and unreadable back after saving,
and the release workflow writes signed repository files to the chosen host.
What it gives up:
the key is held by GitHub and usable by any workflow that can reach the secret;
the owner must keep an offline backup because GitHub cannot show the secret again,
and cannot sign an overlap with a lost old key;
the workflow's dry-run and branch guards must stay correct.
Pros:
the repository updates on every release without the owner being online;
same pattern as the existing Android release key;
dry runs use throwaway keys;
the turn from release to published update is fast.
Cons:
key custody is with GitHub,
and an account or workflow compromise exposes the signing identity;
an offline backup and a deliberate rotation schedule remain the owner's work.

### By hand on the owner's machine

How it works:
the private key lives only in a GPG home on the owner's machine,
with an offline encrypted backup;
the release pipeline builds the bundle and hands the built repository or bundle to the owner.
The owner imports the bundle,
runs `flatpak build-import-bundle --gpg-sign`,
`flatpak build-update-repo --gpg-sign --generate-static-deltas --prune`,
and uploads the tree to the chosen host,
or runs a local script that does those steps after downloading the release artifact.
What it stores and changes permanently:
a key file and its backup on the owner's side;
the host receives the signed tree only when the owner publishes it.
What it gives up:
automatic publication at release time;
every version waits for the owner's hand,
and a machine left off delays updates for everyone.
Pros:
the key never reaches GitHub,
Actions or a cloud account;
only the owner can sign;
the owner controls the passphrase and backup directly;
no workflow can leak the key.
Cons:
the owner becomes the release step for every version;
the repository can lag behind the GitHub release;
rotation and backup are manual;
if the machine or backup is lost,
an overlap rotation to a new key is impossible without the old key.

### Ranking of the key choices

**Written by Claude.**

1.  In a protected environment's secrets of the release workflow,
    with an offline encrypted backup.
2.  By hand on the owner's machine,
    reusing the offline backup as the only copy.

Reason between neighbours:
choice 1 keeps the release path automatic,
matching the project's CI release decision and the existing Android key pattern,
and costs only a protected environment,
a backup and a guarded dry-run path;
choice 2 gives the strongest custody but stops every repository update at the owner's hand,
so a release can sit unpublished until the owner signs it.
Neither choice avoids the key backup:
without the old private key,
no overlap rotation can be signed.

## What is not shown

- No workflow step was written or run for the repository,
  and no GitHub Actions secret or key was created.
- The trial did not run against GitHub Pages or R2;
  their limits and constraints come from their documentation and repository records,
  not from a live deployment.
- No account,
  site or repository was created;
  no DNS record was changed;
  no release,
  tag or version bump was made;
  nothing was posted or uploaded outside the trial guest.
- The trial used Flatpak 1.14.6 and libostree 2024.5 on x86_64 Linux only.
  Other architectures,
  older clients,
  graphical software centers and the legacy summary path beyond the fallback seen were not tested.
- The runtime repository was added to Flathub separately;
  installing through the `.flatpakref` was not run.
- Pruning with an old installed client updating afterward was not run;
  the fallback is described by OSTree documents only.
- HTTP keep-alive and connection counts were not measured;
  the access log recorded requests and bytes,
  and no Range requests appeared.
- The owner's machine key path and hardware token support were not tried.
- The privacy or licensing terms of each host were not reviewed beyond the cited limits.

## Questions for the owner

1.  Where should the repository live:
    a GitHub Pages site of a new repository of its own (Claude's first choice),
    Cloudflare R2 behind a Worker or custom domain,
    the existing GitHub Pages site of this repository,
    the existing aquati.cat origin and mirrors,
    or somewhere else?
    If GitHub Pages of a new repository:
    what owner and repository name,
    and would you add a custom domain?
2.  Who should hold the signing key:
    GitHub Actions secrets in a protected environment of the release workflow,
    with an offline backup and an overlap rotation window (Claude's first choice),
    or your own machine with a manual publish step for every release?
    If in GitHub secrets,
    how long should the old key remain alongside the new one during a rotation,
    and where will the offline backup be kept?
3.  Should the repository keep old versions or prune to the latest version after each release?
    Pruning to the latest kept the trial tree near 18 MB,
    but an old installation then has no delta from its own version.

## Reference links

[flatpak-build-script]: ../../package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts
[flatpak-manifest]: ../../package/music-player/desktop-app/flatpak/dev.monochromatic.musicplayer.yml
[flatpak-hosting]: https://docs.flatpak.org/en/latest/hosting-a-repository.html
[flatpak-repositories]: https://docs.flatpak.org/en/latest/repositories.html
[flatpak-bundles]: https://docs.flatpak.org/en/latest/single-file-bundles.html
[flatpak-builder-signing]: https://github.com/flatpak/flatpak-docs/blob/5a6b0c1df0921e503b75b2f6e4bdf335404c0989/docs/flatpak-builder.rst#L54-L72
## What the local Worker trial measures, 2026-12-26T05:37

**Written by Claude.**
The trial is
[`publish-and-update-flatpak-repository-trial.ts`](music-player-desktop-the-flatpak-repository-of-our-own-evidence/scripts/publish-and-update-flatpak-repository-trial.ts),
run by `pants --no-pantsd run //:music-player-flatpak-repository-trial`
on one rented machine.
It runs against `wrangler dev --local` on port 8787 and a logging proxy on port 8788,
with a fresh bucket state for every cut scenario.
Every figure below is seconds,
PUTs,
PUT bytes,
GETs and GET bytes from the proxy log.

- First publication into an empty bucket:
  1 s,
  42 PUTs,
  16,350 bytes.
- Install from `music-player.flatpakref` with signature checked by Flatpak:
  0 s,
  9 GETs,
  7,359 bytes.
  A second client installed the same way with the same figures.
- Second version:
  publish 1 s,
  37 PUTs,
  14,074 bytes;
  client update 0 s,
  22 GETs,
  10,116 bytes
  (delta index,
  superblock and delta,
  not a full bundle).
- Cut upload of version 3 after 5 PUTs:
  publish failed in 1 s,
  6 PUTs,
  4,276 bytes,
  1 PUT refused;
  the client stayed on version 2 after 1 GET of 1,158 bytes,
  and a fresh client installed version 2 (9 GETs,
  7,437 bytes).
  The next publish repaired it in 1 s,
  37 PUTs,
  14,074 bytes;
  the client updated to version 3 in 0 s,
  14 GETs,
  5,060 bytes,
  and the other client in 0 s,
  22 GETs,
  10,116 bytes.
- Republishing version 3 uploaded 0 files (0 PUTs,
  16 GETs,
  5,627 bytes) and said
  `already holds`.
- Wrong signing key refused:
  status 1,
  0 s,
  2 GETs,
  1,494 bytes at `flatpak remote-add`.
- Wrong write token refused:
  status 1,
  1 s,
  1 PUT refused (141 bytes),
  18 GETs,
  7,821 bytes.
- Whole trial including the cut sweeps:
  157 s.

### Every mutable-file cut

The trial derived the mutable PUT count from a run (no typed number):
the first publication had 10 mutable PUTs (42 total),
and version 2 over version 1 had 8 mutable PUTs (37 total).

For the first publication,
the bucket was reset for each cut,
the publish was cut at mutable PUT k for every k from 1 to 10,
both clients tried to install the partially published repository,
then the next publish finished and both clients held version 1.
Cuts at k = 1 to 8:
both installs failed (status 1).
Cuts at k = 9 and 10:
both installs succeeded from `summary.idx` before `repo/summary` was uploaded.

For version 2 over version 1,
the bucket was reset,
version 1 was published and installed into the old client,
then the version 2 publish was cut at mutable PUT k for every k from 1 to 8.
Every cut left both clients on version 1 (fresh install and old client update exited 0);
the next publish finished and both clients then held version 2.
The upload order and the probe were the fix for the hole where a run cut
after `repo/summary` said `already holds` while `repo/summary.idx` was old.

### The moment when a new summary signature meets the old summary index

Flatpak 1.14.6,
`common/flatpak-dir.c`:
`flatpak_dir_remote_fetch_summary_index` fetches `summary.idx` at line 12331,
computes its SHA-256,
requests `summaries/<digest>.idx.sig` and falls back to `summary.idx.sig` at
lines 12359 to 12367,
and calls `remote_verify_signature` at lines 12379 to 12382.
`remote_verify_signature` calls `ostree_repo_gpg_verify_data` at
`common/flatpak-dir.c:12225` and
`ostree_gpg_verify_result_require_valid_signature` at line 12231.
On a mismatch the client gets the signature error;
OSTree 2024.5 `src/libostree/ostree-gpg-verify-result.c:719` to `773`
sets `OSTREE_GPG_ERROR_INVALID_SIGNATURE` and returns false.
Flatpak returns false from `flatpak_dir_remote_fetch_summary_index` without retrying;
`common/flatpak-dir.c:12689` to `12709` propagates the error as a hard failure
unless the caller asked for an optional state.
The previous cached summary on disk is not replaced because caching happens
only after verification at lines 12392 to 12396.

### The legacy summary pair

OSTree 2024.5 `src/libostree/ostree-repo-pull.c` fetches `summary.sig` first
at lines 4134 to 4149,
and `summary` at lines 4192 to 4198,
then verifies them together with `ostree_repo_verify_summary` at lines 4243 to 4245.
If a new `summary.sig` is present with the old `summary`,
verification fails and the error propagates at lines 4283 to 4284
when the summary came from the network;
there is no retry and no old-summary fallback.
A cached summary whose cached signature differs is not loaded
(lines 4169 to 4172).
That is why the upload order puts `summary.idx.sig` before `summary.idx`,
`summary.sig` before `summary`,
and `repo/summary` last,
and why the probe asks for `repo/summary`.
In the trial the gap from `PUT /repo/summary.idx.sig` to `PUT /repo/summary.idx`
was 24 ms (both publishes);
no client fetched in that gap.

## The single Flatpak file updates itself, 2026-12-26T03:20:36-05:00

**Written by Claude.**

The trial is
[`trial-single-flatpak-file-updates-itself.ts`](music-player-desktop-the-flatpak-repository-of-our-own-evidence/scripts/trial-single-flatpak-file-updates-itself.ts),
run as root on a rented Ubuntu machine with Flatpak 1.14.6 and OSTree 2024.5.
It made five signed bundles and one unsigned bundle with throwaway keys,
served the repository through a local Node HTTP server implementing the Worker's GET,
HEAD and PUT routes,
and published through the release step.

What it observed:

- Wrong-key publish refused with status 1,
  named `package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc`
  and said `Nothing was uploaded.`;
  no repository file was written.
- Version 1 publish uploaded 42 files,
  16,390 bytes.
- The unsigned bundle with the embedded key was refused:
  `GPG verification enabled, but no signatures found`.
- The signed single file installed with origin `musicplayer-origin`,
  `url=http://127.0.0.1:8788/repo/`,
  `gpg-verify=true`,
  `gpg-verify-summary=true`,
  and the throwaway public key listed.
- Publishing version 2 and running `flatpak update --user --noninteractive --no-deps`
  brought the installed marker from 1 to 2.
- With the server stopped,
  installing version 1 succeeded and `flatpak update` stayed at 1 with
  `Warning: Treating remote fetch error as non-fatal`;
  after the server returned,
  the same update brought it to 2.
- Installing through `music-player.flatpakref` gave version 3 with origin `music-player`;
  installing the version 4 bundle over it gave version 4 with origin `music-player`;
  publishing version 5 updated it to 5.
- The run sent 335 HTTP requests,
  190 of them PUTs,
  and took 28 s of trial time after the machine was ready.

[flatpak-import-manual]: https://github.com/flatpak/flatpak/blob/7f83d9ed987b3bc00aeff005cca4ff7df09f635a/doc/flatpak-build-import-bundle.xml
[flatpak-update-manual]: https://github.com/flatpak/flatpak/blob/7f83d9ed987b3bc00aeff005cca4ff7df09f635a/doc/flatpak-build-update-repo.xml
[flatpak-remote-modify]: https://github.com/flatpak/flatpak/blob/7f83d9ed987b3bc00aeff005cca4ff7df09f635a/doc/flatpak-remote-modify.xml
[flatpak-repo-utils]: https://github.com/flatpak/flatpak/blob/7f83d9ed987b3bc00aeff005cca4ff7df09f635a/common/flatpak-repo-utils.c#L1820-L1840
[ostree-formats]: https://github.com/ostreedev/ostree/blob/main/docs/formats.md
[ostree-repo]: https://github.com/ostreedev/ostree/blob/main/docs/repo.md
[ostree-repository-management]: https://github.com/ostreedev/ostree/blob/main/docs/repository-management.md
[gh-releases]: https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases
[gh-pages-limits]: https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits
[gh-pages-workflows]: https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages
[r2-pricing]: https://developers.cloudflare.com/r2/pricing/
[r2-public]: https://developers.cloudflare.com/r2/buckets/public-buckets/
[r2-limits]: https://developers.cloudflare.com/r2/platform/limits/
[workers-limits]: https://developers.cloudflare.com/workers/platform/limits/
[music-player-releases]: ../decision/music-player-releases.md
[pages-replaces]: ../research/cargo-crates-and-tools-without-crates-io.md
[site-update]: ../../package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md
[private-npm]: ../decision/private-npm-registry.md
[cloudflare-mirror]: ../troubleshooting/cloudflare-mirror-evaluation.md
[lfs-worker]: ../../package/config/lfs-r2-worker/README.md
