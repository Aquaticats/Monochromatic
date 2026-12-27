# Operating the LFS R2 worker

This repo serves its Git LFS objects from Cloudflare R2 through a Worker,
not from GitHub LFS.
The repo-root `.lfsconfig` points every clone at the Worker,
so `git clone` and `git lfs pull` fetch objects from R2 (free egress) instead of GitHub's metered LFS bandwidth.
Background and rationale live in `package/config/lfs-r2-worker/README.md`.

This runbook is the operator procedure for the parts a human runs by hand:
deploy or redeploy the Worker,
add and revoke a machine's write credential,
give a clone its helper setting,
set or rotate the shared upload secret while the change-over still needs it,
and remove that secret once it does not,
confirm README images render on GitHub,
and confirm the GitHub LFS bill actually drops.
Rolling back to GitHub LFS is not supported for now;
the "Restore" section records what that means.

Bridges tried,
so this is not an unconsidered handoff:
deploy,
dry-run,
and secret rotation use the project toolchain once Wrangler is authenticated,
so they are scripted,
not manual clicks.
The single step that cannot be done headless is the first `wrangler login`:
minting a scoped Cloudflare API token through the `cf` CLI failed
(`403 Unauthorized` on `tokens/permission-groups`),
so wrangler must be authorized through its interactive browser OAuth,
which also requires the account's two-factor prompt.

Status of the per-machine write credentials:
they have been live since 2026-11-29T17:17:57-05:00.
This workstation has its own credential,
and the shared secret this procedure ends by removing is removed,
so a machine without a credential of its own cannot push.
Where the change-over stands is recorded in `doc/troubleshooting/lfs-credential-in-url.md`,
"What the per-machine build landed,
2026-11-29" and "The change-over,
in order".

## Setup

Status:
TODO

Prerequisites for a fresh machine and a fresh checkout:

1.  Follow [initial setup](../../README.md#initial-setup) and run these commands at the checkout root.
    Check that `pants --version` prints the version in `chromapm.lock.json`.

2.  Provision wrangler,
     which the typed tool plan declares as `npm:wrangler` and `chromapm.lock.json` records.

    ```sh
    pants --no-pantsd run //:chromapm.install
    ```

    Expected:
     the sync converges every tool,
     and `wrangler --version` prints a version from the tool exposure directory.

3.  Authorize wrangler against the Cloudflare account that owns the bucket and Worker
    (account email `an@aquati.cat`).
    This opens a browser.

    ```sh
    wrangler login
    ```

    In the browser,
     complete the two-factor prompt and click **Allow** on the Cloudflare authorization screen.
    Expected:
     the terminal prints `Successfully logged in.`

4.  Confirm the active account.

    ```sh
    wrangler whoami
    ```

    Expected:
     the output table lists the email `an@aquati.cat`.

The Worker is `monochromatic-lfs`,
the R2 bucket is `monochromatic-lfs`,
and the public Worker URL is `https://monochromatic-lfs.aquaticat.workers.dev`.
If the bucket does not exist yet (full recreate),
create it once with `cf r2 buckets create --name monochromatic-lfs`
or `wrangler r2 bucket create monochromatic-lfs`.

## Steps

Status:
TODO

### Deploy or redeploy the Worker

1.  Run the deploy task from anywhere in the repo.

    ```sh
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:deploy
    ```

    Expected:
     the output lists the bindings `env.INDEX (monochromatic-lfs-index)` and `env.BUCKET (monochromatic-lfs)`,
    then `Deployed monochromatic-lfs triggers` and the URL `https://monochromatic-lfs.aquaticat.workers.dev`.

2.  To validate a change without shipping it,
     run the dry run instead.

    ```sh
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:deploy.dry-run
    ```

    Expected:
     the output ends with `--dry-run: exiting now.` and never prints `Deployed`.

### Create or rebuild the presence index

The Worker answers batches from the D1 database `monochromatic-lfs-index` (binding `INDEX`)
instead of asking R2 about every object,
because one R2 `head` per object exceeds the 10 ms CPU limit of a Workers Free request
(`doc/troubleshooting/lfs-r2-worker-error-1102.md`).
The database was created and filled on 2026-11-01.
A full recreate needs these steps.
A stale index is not harmless:
a download batch with more than 10 unindexed stored objects answers the rest with per-object 404s,
and git-lfs fails that checkout until later batches record them.
Rebuild a stale index promptly.
[Presence index](../../package/config/lfs-r2-worker/README.md#presence-index)
in the package README gives the full rules:
how the index heals itself from later batches,
and that an upload of an unindexed object is redundant but correct.

1.  Create the database and note the printed `database_id`
    (update `wrangler.toml` if it changed).

    ```sh
    # doc/runbook/lfs-r2-worker.md
    wrangler d1 create monochromatic-lfs-index
    ```

2.  Create the table.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:index.schema
    ```

    Expected:
     wrangler reports one statement run in the remote database.

3.  Fill it from R2's own listing with a throwaway Worker bound to both resources.
    Wrangler has no R2 listing command,
    so the listing has to run inside a Worker.
    Deploy this as `lfs-index-backfill` from a scratch directory
    (`wrangler.toml` with the same `r2_buckets` and `d1_databases` blocks as the package's,
    binding names `BUCKET` and `INDEX`),
    call it until `cursor` is `null`,
    then delete it with `wrangler delete --name lfs-index-backfill`.

    ```js
    // doc/runbook/lfs-r2-worker.md
    export default {
      async fetch(request, env) {
        const cursor = new URL(request.url).searchParams.get('cursor') || undefined;
        const page = await env.BUCKET.list({ limit: 250, cursor });
        const keys = page.objects.map((object) => object.key);
        if (keys.length > 0) {
          await env.INDEX.prepare('INSERT OR IGNORE INTO present (oid) SELECT value FROM json_each(?1)').bind(JSON.stringify(keys)).run();
        }
        return Response.json({ keys: keys.length, cursor: page.truncated ? page.cursor : null });
      },
    };
    ```

    The page size of 250 keeps each request far below the CPU limit.
    Expected:
     the pages' `keys` sum to the number of objects in the bucket (2174 on 2026-11-01).

4.  After deleting an object from R2 by hand,
    delete its row too,
    because the index would keep promising the object:

    ```sh
    # doc/runbook/lfs-r2-worker.md
    wrangler d1 execute monochromatic-lfs-index --remote --command "DELETE FROM present WHERE oid = '<oid>'"
    ```

To see what a request costs,
run `wrangler tail monochromatic-lfs --format json` while probing:
each event carries `cpuTime`,
`wallTime` and `outcome`.
A healthy 100-object batch reads 1 to 8 ms;
`outcome: exceededCpu` is the Error 1102 case.

### Add one machine's write credential

Each machine that pushes holds a token of its own,
and the Worker checks it against a row of the `clients` table.
The token lives in a private file of mode 600 on that machine,
and only the clones a person names point a helper at it.

1.  Make sure the database has the table (once for the whole change-over).

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:index.schema
    ```

    Expected:
    wrangler reports one statement run against the remote database,
    or none when `present` and `clients` already stand.
    The statement is `CREATE TABLE IF NOT EXISTS`,
    so repeating this is harmless.

2.  Add this machine,
    on the machine itself,
    with a label an operator will read before revoking it.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd run //package/config/lfs-r2-worker:client.add -- --label "work laptop"
    ```

    The task draws 256 bits of randomness,
    writes the row's SHA-256 to D1 with `wrangler d1 execute --file` from a private statement file,
    stores the token into `~/.config/monochromatic-lfs/credentials` through `git credential approve` on standard input,
    reads it back with `git credential fill`,
    and prints:

    ```text
    client id: work-laptop-6f2c1a94
    label: work laptop
    scope: write
    created: 2026-11-29T12:43:54Z
    expires: never
    row: written to monochromatic-lfs-index.clients by wrangler d1 execute
    credential file: ~/.config/monochromatic-lfs/credentials (mode 600, read back with git credential fill)
    ```

    Expected:
    the last line of the task's own output is unchanged and the command exits 0,
    and `stat --format=%a ~/.config/monochromatic-lfs/credentials` prints `600`.
    The token is printed nowhere:
    its only copy is that file.
    Record the client id in the note that says which machine holds which row;
    the id is not a secret and the token must not be written down.
    A `--expires` timestamp is optional and refuses the token after that moment.
    `--dry-run` prints the statement without writing anything or running wrangler.

3.  Give the clone you push from its helper setting.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd run //package/config/lfs-r2-worker:clone.credential-helper -- ~/src/Monochromatic
    ```

    Expected:
    `wrote: credential.https://monochromatic-lfs.aquaticat.workers.dev.helper = store --file ~/.config/monochromatic-lfs/credentials`,
    then the path of that clone's `config`.
    The setting lands in that clone's own config and nowhere else;
    a second run prints `left as it was`.
    The value names a file and a helper,
    never the token.

4.  Confirm the helper answers,
    the Worker refuses an anonymous write,
    and the row is live.
    This is the write-path check in "What to check",
    run from that clone;
    it asks `git credential fill` for the credential in memory and prints no credential.

    Expected exact output:
    `oid match: true; authenticated PUT: 200; unauthenticated PUT: 401`.
    If the authenticated `PUT` answers `401`,
    run `wrangler tail monochromatic-lfs` while repeating the check:
    the Worker's log names the check that refused
    (`unknown client id`,
    `revoked`,
    `expired`,
    `scope`,
    `hash`),
    and no line of it carries the token.

### Rotate one machine's token

A per-machine token is rotated by adding the machine again and revoking the row it replaces.
The order matters:
the new row works before the old one stops.

1.  Run `client:add` again with the same label.
    It draws a new token,
    writes a new row with a new suffix,
    and replaces the token in the same credential file,
    so the clone's helper setting keeps pointing at a file that now holds the new token.

2.  Verify with the write-path check.

    Expected exact output:
    `oid match: true; authenticated PUT: 200; unauthenticated PUT: 401`.

3.  Revoke the row the machine replaced,
    whose id `client:add` printed last time.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd run //package/config/lfs-r2-worker:client.revoke -- --id "work-laptop-old-id"
    ```

    Expected:
    the task prints the id and the moment of revocation after wrangler reports the statement run.
    A revoked row refuses that token on its next request,
    and the row stays in the table so an operator can still read which machine it was.

### Set or rotate the shared upload secret

The shared secret is the way in the per-machine tokens replace.
Keep it only while a machine still pushes with it;
removing it is the last step of the change-over.
Rotate it whenever it may have leaked,
or set it on first provisioning.

`wrangler secret put` reads the value from stdin when stdin is not a terminal,
and it stores an **empty** secret without complaint when stdin delivers nothing.
A blank `LFS_WRITE_TOKEN` used to be worse than an absent one:
`authorized()` in `package/config/lfs-r2-worker/src/authorize.ts` refused only an `undefined` secret,
so a blank one matched an empty Basic-auth password and let anyone upload objects.
It now refuses absent and blank secrets alike
(deployed 2026-10-01,
Worker version `b0009f5d-9b00-4719-bbb4-1b6e5902867f`),
so a blank secret fails closed and every push gets `401`.
That is still a silent breakage,
so supply the value by shell redirection from a private file
and verify the live Worker before trusting the rotation.
The failure mode,
its measurements,
and its source trace are recorded in `doc/troubleshooting/wrangler-secret-put-empty-stdin.md`.

1.  Generate a token into a private file with no trailing newline,
    so the value never reaches terminal scrollback or shell history.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    umask 077
    openssl rand -hex 32 | tr -d '\n' > "${HOME}/temp/lfs-write-token.txt"
    ```

    Expected:
     the file holds 64 hexadecimal characters and no newline.
    Record the same value in your password manager;
    every machine that still pushes with the shared secret needs it,
    and that list shrinks to nothing as each machine runs `client:add`.

2.  Upload it with the checkout launcher so Wrangler reads the file from standard input.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    ./node_modules/.bin/launcher exec -- wrangler secret put LFS_WRITE_TOKEN \
      --cwd package/config/lfs-r2-worker < "${HOME}/temp/lfs-write-token.txt"
    ```

    Expected:
     `✨ Success! Uploaded secret LFS_WRITE_TOKEN`.
    That message reports only that Cloudflare accepted a value,
    not that the value was the one you intended,
    so the verification step is mandatory.

3.  Verify the live Worker against three credentials:
    the new token,
    an empty password,
    and a wrong token.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    node --input-type=module -e '
    import { readFileSync } from "node:fs";
    const token = readFileSync(process.argv[1], "utf8").trim();
    const body = JSON.stringify({ operation: "upload", transfers: ["basic"], objects: [{ oid: "0".repeat(64), size: 1 }] });
    for (const password of [token, "", "definitely-wrong-token"]) {
      const response = await fetch("https://monochromatic-lfs.aquaticat.workers.dev/objects/batch", {
        method: "POST",
        headers: {
          Accept: "application/vnd.git-lfs+json",
          "Content-Type": "application/vnd.git-lfs+json",
          Authorization: `Basic ${Buffer.from(`lfs:${password}`).toString("base64")}`,
        },
        body,
      });
      console.log(response.status);
    }
    ' "${HOME}/temp/lfs-write-token.txt"
    ```

    Expected,
     in order:
    `200`,
    `401`,
    `401`.
    Three `401` responses mean the stored secret is blank or differs from the file;
    repeat the upload from a file that provably holds the token.
    A `200` for the empty password means the deployed Worker predates the blank-secret guard;
    redeploy it.
    The probe asks for an upload action but never sends a `PUT`,
    so it stores nothing.

4.  Destroy the file.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    shred -u "${HOME}/temp/lfs-write-token.txt"
    ```

    A rotated shared secret invalidates every machine's previously stored copy of it,
    so update each machine that still pushes with it (the per-machine procedure above) after rotating.

    Expected after updating a pushing machine:
     a test push (below) succeeds again.

### Remove the shared secret, once the last machine is on its own token

This is the last step of the change-over and it has no way back:
once the secret is gone,
a machine without a `clients` row can no longer push.

1.  Establish which machines still push with the shared secret.
    Each one that has run `client:add` holds a token of its own and needs the secret no longer.
    The repository names no other pushing machine
    (`doc/troubleshooting/lfs-credential-in-url.md`,
    "Every legitimate client and how it will be verified").

2.  Remove it.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    ./node_modules/.bin/launcher exec -- wrangler secret delete LFS_WRITE_TOKEN --cwd package/config/lfs-r2-worker
    ```

    Wrangler asks for confirmation.
    Expected:
     the deletion is reported for `LFS_WRITE_TOKEN`.

3.  Confirm the Worker refuses that way in and still accepts a machine.
    The write-path check (below) answers the same `oid match: true; authenticated PUT: 200; unauthenticated PUT: 401`
    from a machine with a token,
    and a request carrying the old secret is now refused like any other wrong password.

### Configure a clone to push new images

Downloads are anonymous,
so only machines that add images need this.
Each machine holds its own token in a private file,
and only the clones a person names point a helper at that file:
no Git config value holds a credential,
a URL holds none,
and nothing global or system-wide is set
(the incident that ended the old practice is `doc/troubleshooting/lfs-credential-in-url.md`).

1.  Add the machine,
    once,
    as the procedure "Add one machine's write credential" describes.
    That step creates `~/.config/monochromatic-lfs/credentials`,
    mode 600,
    holding the client id and the token.
    The stock `git credential-store` needs nothing installed;
    a keyring-backed helper is a drop-in replacement at the same setting.

2.  Name the clone that pushes,
    and let the task write that clone's own setting.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd run //package/config/lfs-r2-worker:clone.credential-helper -- ~/src/Monochromatic
    ```

    Expected:
     `wrote: credential.https://monochromatic-lfs.aquaticat.workers.dev.helper = store --file ~/.config/monochromatic-lfs/credentials`,
    then the path of that clone's `config`.
    A path that is no Git repository is refused with a message naming it,
    and a second run prints `left as it was`.
    Every worktree of that clone shares the one setting.

3.  Leave `lfs.url` unset locally,
    so the committed `.lfsconfig` supplies the plain URL.
    Optionally keep git-lfs from asking a Worker that has no locks API:

    ```sh
    # doc/runbook/lfs-r2-worker.md
    git config --local lfs.https://monochromatic-lfs.aquaticat.workers.dev.locksverify false
    ```

4.  Add an image and push it normally.
    The pre-push hook runs `git lfs push` against the Worker.
    `git-lfs` asks `git credential fill` for the credential,
    and the clone's helper answers with the client id and the token;
    nothing is typed at the terminal and the token is never a command argument.

    ```sh
    git add path/to/new-image.png
    git commit -m "add new image"
    git push
    ```

    Expected:
     the push log includes a line like `Uploading LFS objects: 100% (1/1), ... done`.

5.  Confirm that no Git config scope carries a credential.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:check.no-credential-in-git-config
    ```

    Expected exact last line:
     `credential-free: yes`.
    A `no` lists each offending key with the credential masked;
    remove the key and move the credential into the helper.

### Move a token out of an existing clone's `lfs.url`

A clone configured before 2026-11-07 may hold the token in `lfs.url` and in the name of a `lfs.<url>.locksverify` key.
Never print either key unmasked:
the key name embeds the token.
Rotating the shared secret (above) or revoking the machine's row makes the old value useless,
and the check in the previous procedure names the keys that remain.
The status of this machine's migration is recorded in `doc/troubleshooting/lfs-credential-in-url.md`.

### Migrate an existing clone after the Worker URL changes

A committed `.lfsconfig` change does not reach a clone that carries a local `lfs.url` override,
because git-lfs prefers the local value.
With the credential in a helper,
no clone needs such an override:
unset `lfs.url` and the `lfs.<url>.locksverify` key of the old host,
and a plain `git pull` picks up the new `.lfsconfig`.

1.  List the local LFS keys with any URL userinfo masked.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    git config --local --get-regexp '^lfs\.' | cut -d' ' -f1 | sed -E 's#//[^@/]*@#//<credentials>@#'
    ```

    Expected:
     keys for the plain host only.

2.  If the output still names the old host,
    unset the stale keys with the masked listing's names (an unmasked name passes through the process table).

3.  Run the write-path check in "What to check".

    Expected exact output:
    `oid match: true; authenticated PUT: 200; unauthenticated PUT: 401`.
    A `401` for the authenticated `PUT` means the credential in the helper no longer matches the Worker secret.

## What to check

Status:
TODO

1.  The Worker serves a known object with intact bytes.
    This oid is `wolf-s.png` (320 bytes).

    ```sh
    curl --silent \
      "https://monochromatic-lfs.aquaticat.workers.dev/8a2f3dfd12cbaf3aa59a65937584ce25070bf3be5156dcbc14f0b4920626c0b8" \
      | sha256sum
    ```

    Expected exact output:
    `8a2f3dfd12cbaf3aa59a65937584ce25070bf3be5156dcbc14f0b4920626c0b8  -`

2.  The Worker serves the same object under a path suffix with an image content type,
    which is the URL shape README images use.

    ```sh
    curl --silent --head \
      "https://monochromatic-lfs.aquaticat.workers.dev/8a2f3dfd12cbaf3aa59a65937584ce25070bf3be5156dcbc14f0b4920626c0b8/package/ssg/aquati.cat/src/content/wolf-s.png"
    ```

    Expected:
     the headers include `HTTP/2 200`,
    `content-type: image/png`,
    `content-length: 320`,
    and `cache-control: public, max-age=31536000, immutable`.

3.  Every Worker URL embedded in repository Markdown resolves to the right bytes.

    ```sh
    pants --no-pantsd export-codegen //package/config/lfs-r2-worker:check.markdown-urls
    ```

    Expected:
     one `ok` line per URL,
    no `FAIL` line,
    and a final `N/N Worker object URLs verified` where both numbers match.
    Then open `https://github.com/Aquaticat/Monochromatic/blob/main/package/music-player/README.md`
    in a logged-out browser and confirm every gallery image shows a picture,
    not pointer text.

4.  The write path accepts the configured push credential and refuses everyone else.
    This needs a clone whose helper setting names a file holding this machine's token,
    and it re-uploads an object that already exists,
    so it stores nothing new:
    objects are content-addressed,
    and putting identical bytes under the same oid is a no-op.
    The script asks `git credential fill` for the credential in memory and prints no credential.

    ```sh
    # doc/runbook/lfs-r2-worker.md
    node --input-type=module -e '
    import { createHash } from "node:crypto";
    import { execFileSync } from "node:child_process";
    const origin = "https://monochromatic-lfs.aquaticat.workers.dev";
    const filled = execFileSync("git", ["credential", "fill"], { input: "protocol=https\nhost=monochromatic-lfs.aquaticat.workers.dev\n\n", encoding: "utf8", env: { ...process.env, GIT_TERMINAL_PROMPT: "0" } });
    const fields = Object.fromEntries(filled.split("\n").filter((line) => line.includes("=")).map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]));
    const authorization = `Basic ${Buffer.from(`${fields.username}:${fields.password}`).toString("base64")}`;
    const oid = "8a2f3dfd12cbaf3aa59a65937584ce25070bf3be5156dcbc14f0b4920626c0b8";
    const bytes = new Uint8Array(await (await fetch(`${origin}/${oid}`)).arrayBuffer());
    const digest = createHash("sha256").update(bytes).digest("hex");
    const put = await fetch(`${origin}/${oid}`, { method: "PUT", headers: { Authorization: authorization }, body: bytes });
    const anonymous = await fetch(`${origin}/${oid}`, { method: "PUT", body: bytes });
    console.log(`oid match: ${digest === oid}; authenticated PUT: ${put.status}; unauthenticated PUT: ${anonymous.status}`);
    '
    ```

    Expected exact output:
    `oid match: true; authenticated PUT: 200; unauthenticated PUT: 401`.
    An authenticated `401` means the Worker refused the credential.
    `wrangler tail monochromatic-lfs` names the check that refused it
    (`unknown client id`,
    `revoked`,
    `expired`,
    `scope`,
    `hash`),
    and never prints the token:
    a revoked or expired row needs a new `client:add`,
    a `hash` refusal means the file holds a token whose row is gone or whose row holds another hash,
    and `unknown client id` means the file's user name has no row.

5.  A fresh clone resolves LFS from the Worker and verifies clean.

    ```sh
    git clone --depth 1 https://github.com/Aquaticat/Monochromatic /tmp/lfs-check
    cd /tmp/lfs-check && git lfs fsck
    ```

    Expected exact output:
     `Git LFS fsck OK`.

6.  The GitHub LFS bandwidth bill drops over the following days.
    In GitHub,
     open **Settings**,
     then **Billing and licensing**,
     then the **Git LFS** usage detail,
     and read the daily bandwidth figures.
    Expected:
     the anonymous and unauthenticated bandwidth line trends toward `0 GB` per day after the cutover date,
    since raw clones now read `.lfsconfig` and fetch from R2.
    Objects that predate the cutover remain in GitHub LFS storage (well under the free `10 GB`),
    so storage stays billed at `$0`.
    The web UI renders README images from the Worker URLs,
    never from GitHub LFS (issue #476).

## Restore

Status:
Not supported for now

Rolling back to GitHub LFS is not supported for now.
The decision is recorded in `doc/planning/lfs-readme-image-rendering.md`.
Two facts make the old "delete `.lfsconfig`" procedure insufficient:
objects pushed since the cutover exist only in R2,
and committed Markdown names this Worker's object URLs,
so removing the redirect alone would leave clones missing objects and READMEs pointing at the Worker.
If a rollback is ever needed,
treat it as a planned project (re-upload every object to GitHub LFS,
rewrite the Markdown links,
then drop `.lfsconfig`),
not as a runbook step.
Never tear down the Worker or the bucket while `.lfsconfig` and the Markdown links still name them.
