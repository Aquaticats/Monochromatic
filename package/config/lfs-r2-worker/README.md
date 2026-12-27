# lfs-r2-worker

Git LFS server for this repository,
backed by Cloudflare R2 and deployed as a Cloudflare Worker.
It has two jobs:

- Serve LFS objects to clones from free-egress R2 instead of GitHub's metered LFS bandwidth.
- Serve Markdown-embedded images to GitHub's README renderer,
  which reads LFS objects only from GitHub's own store (issue #476).

## Why this exists

The repo is public and gets cloned thousands of times per day,
almost all of it by bots (clone traffic dwarfs human views by roughly three thousand to one).
Each clone with default git config smudges LFS and pulls the object set,
and on GitHub that download is billed to the repo owner.
Routing LFS through R2 keeps that traffic on a backend whose egress is free.

The repo-root `.lfsconfig` points every clone at this Worker:

```ini
# .lfsconfig
[lfs]
	url = https://monochromatic-lfs.aquaticat.workers.dev
```

GitHub never consults `.lfsconfig`.
Its web UI renders an LFS-tracked image only when the object sits in GitHub's own LFS store,
so a README image written as a relative link renders as pointer text once objects live here.
That is why Markdown links to LFS-tracked images are rewritten to this Worker's object URLs;
see the "README images" section.

Rolling back to GitHub LFS is not supported for now.
The decision and its context are recorded in `doc/planning/lfs-readme-image-rendering.md`.

## How it works

- Download is anonymous,
  so public `git clone` and `git lfs pull` need no credentials and `.lfsconfig` carries no secrets.
- Upload is authorized per machine by a row of the `clients` table:
  git-lfs sends the client id as the HTTP Basic user name and that machine's token as the password,
  and the Worker compares the token's SHA-256 against the row's hash.
  While the change-over runs,
  the old shared `LFS_WRITE_TOKEN` secret is accepted as well;
  it is removed once every pushing machine holds a token of its own.
  See "Per-machine write credentials".
- Objects live in the `monochromatic-lfs` R2 bucket,
  keyed by their 64-hex sha256 oid,
  reached through the Worker's `BUCKET` binding.
  No R2 access keys are stored in the repo or in the Worker source.
- Which oids exist is also recorded in the `monochromatic-lfs-index` D1 database (`INDEX` binding),
  so a batch needs one query instead of one R2 lookup per object;
  see "Presence index".

Routes:

- `POST /objects/batch`:
  the Git LFS batch API;
  returns per-object download or upload actions.
- `GET /<oid>` and `GET /<oid>/<repo-relative path>`:
  stream an object from R2 (anonymous).
  The path suffix is never looked up;
  it only selects the `Content-Type` from its extension
  (`png`,
   `jpg`,
   `jpeg`,
   `gif`,
   `webp`,
   `avif`,
   `heif`,
   `jxl` map to `image/*`,
  anything else is `application/octet-stream`).
  Responses carry `Cache-Control: public, max-age=31536000, immutable` and `ETag: "<oid>"`,
  and a matching `If-None-Match` returns `304`.
  Bytes are content-addressed,
  so a URL never changes meaning.
- `HEAD` on the same paths returns the headers without a body.
- `PUT /<oid>`:
  store an object in R2 (requires a write credential).
  A path suffix is rejected on `PUT`.
  The Worker passes the oid to R2's `put()` as the upload's SHA-256 checksum,
  so R2 verifies the streamed bytes while receiving them:
  a body that does not hash to the oid is answered `400` (`Digest mismatch`),
  nothing of it is stored or recorded in the presence index,
  and an existing object under that oid is left as it was.
  A matching upload stores the bytes and answers the same empty `200` as before.

## Presence index

A batch names up to hundreds of objects,
and one R2 `head` per object costs 0.25 to 0.45 ms of CPU,
which exceeds the 10 ms a Workers Free request may use (Cloudflare Error 1102).
The Worker therefore asks a D1 database (`monochromatic-lfs-index`,
binding `INDEX`,
schema in `schema.sql`) which oids exist,
in one query per 500 oids.
R2 stays the source of truth:

- an index row means the object exists,
  and a missing row proves nothing;
- an upload batch gives an upload action to every oid the index lacks,
  and `PUT` is idempotent;
- a download batch confirms its first 10 index misses with `head`,
  records the ones R2 holds,
  and reports further misses absent (a stored object can then get a per-object 404
  until later batches record it,
  so rebuild a stale index promptly);
- `PUT /<oid>` records the oid once R2 has accepted the bytes;
- without the binding,
  or when a query fails,
  every object is checked with `head`,
  which is correct but too costly for a batch of 100.

Deleting an object from R2 by hand leaves a stale row,
so delete the row too (`DELETE FROM present WHERE oid = '<oid>'`).
The incident,
its measurements and the rebuild procedure are in
`doc/troubleshooting/lfs-r2-worker-error-1102.md` and `doc/runbook/lfs-r2-worker.md`.

## Per-machine write credentials

Every machine that pushes holds a token of its own,
and the Worker learns it from the `clients` table of the same D1 database as the presence index
(`schema.sql`).
One row per machine:
`id` (the Basic user name),
`label`,
`scope` (`write`;
reads stay anonymous),
`hash` (the SHA-256 hex of the token,
never the token),
`created`,
`expires` and `revoked`.
Rows are written and revoked by Pants targets that call `wrangler d1 execute`;
there is no endpoint that writes them.

A write is authorized when the Basic user name is a row's id,
the password's SHA-256 equals that row's hash,
the row is neither revoked nor past its expiry,
and its scope is `write`.
The four checks are independent and a refusal is the same `401` whatever failed;
the Worker's own log names the check and never carries a password or a secret.
The comparison visits every code unit of both values,
so it cannot be timed for a prefix.
The digest is SHA-256 because a token is 256 bits of platform randomness rather than a human password:
an offline search for its preimage is infeasible at any digest speed,
and a deliberately slow key-derivation function would spend the CPU a Workers Free request has.
Cloudflare documents SHA-256 among the digests `crypto.subtle.digest` supports
(<https://developers.cloudflare.com/workers/runtime-apis/web-crypto/>),
and the 10 ms of CPU a Workers Free request has,
with database waits outside that count
(<https://developers.cloudflare.com/workers/platform/limits/>);
one check costs the digest alone,
about a thousandth of that budget,
measured in "What the per-machine build landed,
2026-11-29" in `doc/troubleshooting/lfs-credential-in-url.md`.

```sh
pants --no-pantsd run //package/config/lfs-r2-worker:client.add -- --label "<what this machine is>"
pants --no-pantsd run //package/config/lfs-r2-worker:clone.credential-helper -- "<path of the clone>"
pants --no-pantsd run //package/config/lfs-r2-worker:client.revoke -- --id "<client id>"
```

`client:add` prints the client id and the private file,
and never the token;
`client:revoke` timestamps the row so the token stops authorizing writes on its next request.
The operator procedure,
and the order the shared secret goes away in,
is `doc/runbook/lfs-r2-worker.md`.

## README images

The `markdown/lfs-image-url` rule of `monochromatic-lint` (`package/linter/monochromatic-lint`)
rewrites a Markdown image,
or the `src` of an `<img>` and the `srcset` URL of an `<img>` or `<source>` written as HTML in Markdown,
whose target is an LFS-tracked file to `https://monochromatic-lfs.aquaticat.workers.dev/<oid>/<repo-relative path>`.
The `markdown/autofix` cli-git policy (native wrapper `package/git-policy/cli`,
configured in the repository's settings file,
`monochromatic-git-policy-cli.config.jsonc`) applies that rewrite inside every commit,
so authors keep writing relative links and the landed commit carries absolute ones.
`package/ssg/` is excluded because those MDX pages resolve images through the site build.

The oid in the URL is the sha256 of the bytes,
so replacing an image produces a new URL and the rule refreshes stale ones on the next commit.

Verify every embedded URL against production:

```sh
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:check.markdown-urls
```

The task performs a `HEAD` request for each `<oid>/<path>` URL found in repository Markdown and asserts status `200`,
an `image/*` content type,
the URL oid equal to the local pointer's oid,
and `Content-Length` equal to the pointer size.
Each request is aborted after 60 seconds,
the same bound as the repository's browserslist registry fetch,
and a stalled or failed URL is reported as a `FAIL` line naming the URL and why the request ended
instead of hanging the task.

## Deploy

Deploy,
dry run,
schema,
and secret changes are Pants targets;
each needs a prior `wrangler login`.
The operator procedure is `doc/runbook/lfs-r2-worker.md`.

```sh
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:deploy
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:deploy.dry-run
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:index.schema
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:secret.write-token < "${HOME}/temp/lfs-write-token.txt"
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:secret.remove
```

`index:schema` is idempotent and creates whichever table the database lacks:
`present`,
the presence index,
and `clients`,
the per-machine write credentials.
`secret:remove` deletes the shared secret and asks wrangler for confirmation;
removing it is the last step of the change-over,
once every pushing machine holds a token of its own.

`wrangler secret put` stores an **empty** secret without complaint when its stdin delivers no value.
`authorized()` refuses an absent or blank `LFS_WRITE_TOKEN` as that way in,
and the per-machine rows still decide,
so a blank secret costs nothing worse than the shared way in it was meant to be;
before the blank guard landed on 2026-10-01,
a blank secret accepted an empty Basic-auth password and opened uploads to any anonymous caller.
Redirect the value from a private file,
then verify the live Worker against three credentials (correct,
empty,
wrong) before trusting a rotation.
`doc/runbook/lfs-r2-worker.md` carries the procedure;
`doc/troubleshooting/wrangler-secret-put-empty-stdin.md` carries the measurements and the source trace.

The R2 bucket is created once with `cf r2 buckets create --name monochromatic-lfs`
(or `wrangler r2 bucket create monochromatic-lfs`).

## Pushing new images

A machine that adds images holds a token of its own in a private file of mode 600,
and only the clones a person names point a credential helper at that file.
Nothing global is set,
and the token never reaches a Git config value,
a URL or a command line.
The committed `.lfsconfig` already names the plain Worker URL,
so no local `lfs.url` is needed.
`git-lfs` asks `git credential fill` when the Worker answers an upload batch with `401` and `LFS-Authenticate: Basic`,
and the helper named in that clone's own settings answers with the client id and the token.

```sh
# package/config/lfs-r2-worker/README.md
pants --no-pantsd run //package/config/lfs-r2-worker:client.add -- --label "work laptop"
pants --no-pantsd run //package/config/lfs-r2-worker:clone.credential-helper -- ~/src/Monochromatic
```

`client:add` draws the token,
writes the row's hash to D1 with `wrangler d1 execute --file`,
stores the token into `~/.config/monochromatic-lfs/credentials` through `git credential approve` on standard input,
reads it back with `git credential fill`,
and prints the client id,
the label and the file path,
never the token.
`clone:credential-helper` writes

```ini
[credential "https://monochromatic-lfs.aquaticat.workers.dev"]
	helper = store --file /home/<you>/.config/monochromatic-lfs/credentials
```

into the named clone's own `config`,
refuses a path that is no Git repository,
says which file it wrote,
and leaves a second run as it was.
Reverting is `git config --local --unset-all credential.https://monochromatic-lfs.aquaticat.workers.dev.helper`
in that clone.
`doc/runbook/lfs-r2-worker.md` carries the whole procedure,
the verification and the rotation.
The store is the stock `git credential-store` with a file scoped to this host;
a keyring-backed helper is a drop-in replacement at the same setting.

### Git commands that may need a login

AKP:
Git and `git-lfs` commands this package's scripts,
runbooks or agents start that may reach a login set `GIT_ASKPASS` to the empty string and `GIT_TERMINAL_PROMPT=0`.

Set only `GIT_TERMINAL_PROMPT=0` and the desktop's password dialog still opens on a host whose `SSH_ASKPASS` names one,
because Git 2.56.0 and git-lfs 3.8.1 try the askpass programs before they read `GIT_TERMINAL_PROMPT`;
[Git tries three prompt programs before it looks at `GIT_TERMINAL_PROMPT`](../../../doc/troubleshooting/git-askpass-dialog-despite-terminal-prompt-off.md#git-tries-three-prompt-programs-before-it-looks-at-git_terminal_prompt)
has the source trace of that order.
A probe or a test that uploads writes `GIT_ASKPASS= GIT_TERMINAL_PROMPT=0 git lfs push ...` in front of the command.
The wrapper adds four variables to every command it runs or forwards:
`GIT_ASKPASS` set to the empty string,
`GIT_TERMINAL_PROMPT=0`,
`SSH_ASKPASS=false` and `SSH_ASKPASS_REQUIRE=force`,
with or without a controlling terminal,
so an agent session is covered without this rule.

With that set,
the normal flow uploads to R2 automatically,
because git's pre-push hook runs `git lfs push`:

```sh
git add path/to/new-image.png
git commit -m "..."
git push
```

Never put the token in `lfs.url`,
in a remote URL,
in a `lfs.<url>.*` key name,
or in `http.extraHeader`:
`git-lfs` echoes the URL it uses in its error messages and crash logs (`.git/lfs/logs`),
and every copy of `.git` carries Git config.
Guards that fail on it:

- `pants --no-pantsd export-codegen //package/config/lfs-r2-worker:check.no-credential-in-git-config` checks every Git config scope and the tracked tool configs
  and prints only the key names (credentials masked) and `credential-free: yes` or `no`.
- The `url-userinfo-credential` rule in `forbidden-strings.append.txt` blocks a committed file that holds
  `scheme://user:password@host`.

The incident that produced these guards,
with the inventory of copies and the design decisions
(per-machine credentials,
read and write scopes,
CI through GitHub OIDC),
is in `doc/troubleshooting/lfs-credential-in-url.md`.
The per-machine credentials have been live since 2026-11-29T17:17:57-05:00,
and the shared secret is removed:
that record's "The per-machine Worker went live on 2026-11-29" shows each check.

## CI note

CI in this repo checks out with `lfs: false`,
so no workflow pulls or pushes LFS objects and none needs the token.
If a future workflow commits images (for example a screenshot regenerator),
give it a credential through a Git credential helper (see "Pushing new images"),
never through `lfs.url`.
The open decision on how CI authenticates is in `doc/troubleshooting/lfs-credential-in-url.md`.

## Develop

```sh
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:build
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:test.unit
pants --no-pantsd export-codegen //package/config/lfs-r2-worker:lint
```

`src/worker.ts` is the wrangler entry and exports only the `fetch` handler,
because workerd rejects non-handler named exports on the main module.
`src/index.ts` is the library surface the tests import,
including an in-memory object store.
