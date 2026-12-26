# pacman 7.1.0.r9.g54d9411-6 fails a `--sync --refresh` when a mirror hands out a database list with an invalid signature and tries no other mirror

## Symptom

Two jobs of push run 51976546105 on 2026-12-26 at about 11:41 local time stopped in the first
`pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed ...` of two image builds,
`package/terminal/app` (job 160703840927) and `package/terminal-recording/readme-images` (job 160703840996),
on two machines that started from `docker.io/cachyos/cachyos-v4:latest`.
Each printed:

```text
# command output of pacman 7.1.0.r9.g54d9411-6 in docker.io/cachyos/cachyos-v4:latest
error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: failed to synchronize all databases (unexpected error)
```

The job exited nonzero,
so the `podman build` layer failed and the image was not built.
The same command succeeded half an hour earlier for the IDE image on the same machine kind,
and a mirror answering 404 for packages its list named in the night before (run 51937708363)
did move pacman to the next server.

## Root cause

The installed tool inside `docker.io/cachyos/cachyos-v4:latest` is CachyOS's pacman fork
at version `7.1.0.r9.g54d9411-6` (`pacman --version` and `pacman -Qi pacman` in that image on
2026-12-26).
The source behavior below was read from `54d94116164b0b2202c6061c4a59c6f3e70820d8`
(`git describe --tags --long --abbrev=7` prints `v7.1.0-9-g54d9411`),
and checked against CachyOS's fork at
[`663941f641595667f4e21052ea54060414bfeec3`](https://github.com/CachyOS/pacman/commit/663941f641595667f4e21052ea54060414bfeec3),
where `dload.c` and `signing.c` are identical and `be_sync.c` has the same download and validation
sequence with sqlite database parsing added.
The links below point at that fork commit.

### The database list and its signature come from one mirror

`alpm_db_update` makes one download payload for every sync database,
with the database's whole server list
and the database file name `<repo>.db`:

```c
// lib/libalpm/be_sync.c:193-199 at 663941f641595667f4e21052ea54060414bfeec3
CALLOC(payload, 1, sizeof(*payload), GOTO_ERR(handle, ALPM_ERR_MEMORY, cleanup));
payload->servers = db->servers;
/* print server + filename into a buffer */
len = strlen(db->treename) + strlen(dbext) + 1;
MALLOC(payload->filepath, len,
    FREE(payload); GOTO_ERR(handle, ALPM_ERR_MEMORY, cleanup));
snprintf(payload->filepath, len, "%s%s", db->treename, dbext);
```

See [payload setup](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/be_sync.c#L193-L199).
`payload_next_server` hands out servers in mirrorlist order,
skipping a host after three soft errors or one hard error:

```c
// lib/libalpm/dload.c:224-247 at 663941f641595667f4e21052ea54060414bfeec3
static const char *payload_next_server(struct dload_payload *payload)
{
    while(payload->cache_servers
            && should_skip_cache_server(payload->handle, payload->cache_servers->data)) {
        payload->cache_servers = payload->cache_servers->next;
    }
    if(payload->cache_servers) {
        const char *server = payload->cache_servers->data;
        payload->cache_servers = payload->cache_servers->next;
        payload->request_errors_ok = 1;
        return server;
    }
    while(payload->servers
            && should_skip_server(payload->handle, payload->servers->data)) {
        payload->servers = payload->servers->next;
    }
    if(payload->servers) {
        const char *server = payload->servers->data;
        payload->servers = payload->servers->next;
        payload->request_errors_ok = payload->errors_ok;
        return server;
    }
    return NULL;
}
```

See [server choice](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L224-L247).
`curl_add_payload` builds the first URL from the server and `payload->filepath`:

```c
// lib/libalpm/dload.c:767-774 at 663941f641595667f4e21052ea54060414bfeec3
const char *server = payload_next_server(payload);

ASSERT(server, GOTO_ERR(handle, ALPM_ERR_SERVER_NONE, cleanup));
ASSERT(payload->filepath, GOTO_ERR(handle, ALPM_ERR_WRONG_ARGS, cleanup));

len = strlen(server) + strlen(payload->filepath) + 2;
MALLOC(payload->fileurl, len, GOTO_ERR(handle, ALPM_ERR_MEMORY, cleanup));
snprintf(payload->fileurl, len, "%s/%s", server, payload->filepath);
```

See [initial URL](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L767-L774).
An HTTP error at or above 400 calls `curl_retry_next_server`,
which calls `payload_next_server` again and rewrites
`payload->fileurl`,
so a 404 moves to the next mirror:

```c
// lib/libalpm/dload.c:549-555 at 663941f641595667f4e21052ea54060414bfeec3
if(curl_retry_next_server(curlm, curl, payload) == 0) {
    (*active_downloads_num)++;
    return 2;
} else {
    payload->unlink_on_fail = 1;
    goto cleanup;
}
```

See [HTTP error failover](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L528-L556)
and [`curl_retry_next_server`](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L438-L455).

When the database file download succeeds,
pacman creates the signature payload from the URL that delivered the file,
`payload->fileurl`,
not from a fresh server choice.
It uses `effective_url` only when a redirect's effective filename contains `.db` or `.pkg`:

```c
// lib/libalpm/dload.c:613-642 at 663941f641595667f4e21052ea54060414bfeec3
/* Let's check if client requested downloading accompanion *.sig file */
if(!payload->signature && payload->download_signature && curlerr == CURLE_OK && payload->respcode < 400) {
    struct dload_payload *sig = NULL;
    char *url = payload->fileurl;
    ...
    /* Only use the effective url for sig downloads if the effective_url contains .dbext or .pkg */
    if(strstr(effective_filename, dbext) || strstr(effective_filename, ".pkg")) {
        url = effective_url;
    }
    ...
    snprintf(sig->fileurl, len, "%s.sig", url);
```

See [signature URL](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L613-L642).
The signature payload is created with `sig->fileurl` already set and no server list
(`curl_add_payload` asserts `!payload->servers` when `fileurl` is set):

```c
// lib/libalpm/dload.c:661-670 at 663941f641595667f4e21052ea54060414bfeec3
sig->signature = 1;
sig->handle = handle;
sig->force = payload->force;
sig->unlink_on_fail = payload->unlink_on_fail;
sig->errors_ok = payload->signature_optional;
/* set hard upper limit of 16KiB */
sig->max_size = 16 * 1024;

curl_add_payload(handle, curlm, sig);
(*active_downloads_num)++;
```

See [signature payload](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L661-L670)
and [the assertion](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L762-L765).
So in one refresh,
the database list and its signature come from the same mirror:
the one that delivered the list,
or the redirect target the list came from.

### An invalid signature is checked only after all downloads and is never retried on another mirror

`alpm_db_update` downloads all database payloads in one `_alpm_download` call,
then validates every database:

```c
// lib/libalpm/be_sync.c:226-236 at 663941f641595667f4e21052ea54060414bfeec3
event.type = ALPM_EVENT_DB_RETRIEVE_START;
EVENT(handle, &event);
ret = _alpm_download(handle, payloads, syncpath, temporary_syncpath);
if(ret < 0) {
    event.type = ALPM_EVENT_DB_RETRIEVE_FAILED;
    EVENT(handle, &event);
    goto cleanup;
}
event.type = ALPM_EVENT_DB_RETRIEVE_DONE;
EVENT(handle, &event);
```

See [download and validation order](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/be_sync.c#L226-L255).
`sync_db_validate` verifies the downloaded database and its signature with `_alpm_check_pgp_helper` and
`_alpm_process_siglist`.
`_alpm_check_pgp_helper` sets its return to `-1` for `ALPM_SIGSTATUS_INVALID`,
even when database signatures
are optional:

```c
// lib/libalpm/signing.c:858-860 at 663941f641595667f4e21052ea54060414bfeec3
case ALPM_SIGSTATUS_INVALID:
    _alpm_log(handle, ALPM_LOG_DEBUG, "signature is not valid\n");
    ret = -1;
    break;
```

See [invalid signature check](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/signing.c#L858-L860).
`_alpm_process_siglist` prints the error line from the symptom and leaves `retry` at zero for an invalid signature;
only `KEY_EXPIRED` and `KEY_UNKNOWN` can set `retry` after a key import:

```c
// lib/libalpm/signing.c:964-968 at 663941f641595667f4e21052ea54060414bfeec3
case ALPM_SIGSTATUS_INVALID:
    _alpm_log(handle, ALPM_LOG_ERROR,
            _("%s: signature from \"%s\" is invalid\n"),
            identifier, name);
    break;
```

See [invalid signature log and return](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/signing.c#L964-L968).
When validation fails,
`sync_db_validate` marks the database invalid,
sets `ALPM_ERR_DB_INVALID_SIG` and returns 1:

```c
// lib/libalpm/be_sync.c:130-135 at 663941f641595667f4e21052ea54060414bfeec3
if(ret) {
    db->status &= ~DB_STATUS_VALID;
    db->status |= DB_STATUS_INVALID;
    db->handle->pm_errno = ALPM_ERR_DB_INVALID_SIG;
    return 1;
}
```

See [database marked invalid](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/be_sync.c#L130-L135).
`alpm_db_update` then sets `ret = -1` and ends;
there is no call to `payload_next_server` or
`curl_retry_next_server` on this path,
and `sync_syncdbs` prints `failed to synchronize all databases`:

```c
// src/pacman/util.c:173-177 at 663941f641595667f4e21052ea54060414bfeec3
ret = alpm_db_update(config->handle, syncs, force);
if(ret < 0) {
    pm_printf(ALPM_LOG_ERROR, _("failed to synchronize all databases (%s)\n"),
        alpm_strerror(alpm_errno(config->handle)));
}
```

See [CLI failure message](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/src/pacman/util.c#L173-L177).
A new pacman process also starts at the first mirror again:
an invalid cached database only sets `dbforce = 1`
before the next download from `db->servers`,
whose order is unchanged.

## Verification

Version under test in `docker.io/cachyos/cachyos-v4:latest` on 2026-12-26:

```text
# podman run --rm --network=none docker.io/cachyos/cachyos-v4:latest pacman --version
 .--.                  Pacman v7.1.0 - libalpm v16.0.1
# podman run --rm --network=none docker.io/cachyos/cachyos-v4:latest pacman -Qi pacman | head -4
Name            : pacman
Version         : 7.1.0.r9.g54d9411-6
Description     : A library-based package manager with dependency support. CachyOS fork.
```

The source commit is Arch's `54d94116164b0b2202c6061c4a59c6f3e70820d8`
(`git describe --tags --long --abbrev=7` gives `v7.1.0-9-g54d9411`) plus the CachyOS packaging patches;
CachyOS's fork commit `663941f641595667f4e21052ea54060414bfeec3` was compared and has identical `dload.c`
and `signing.c` and the same `be_sync.c` validation path line for line apart from added sqlite parsing.

Catalog that works cleanly:
a fresh `pacman --sync --refresh` where the first mirror answers 404 for a database file takes the next mirror.
That path is `curl_check_finished_download` lines 528-556 and `curl_retry_next_server` lines 438-455 above,
shown by push run 51937708363 on 2026-12-25 when `cdn77.cachyos.org` answered 404 and pacman continued.
A refresh whose mirror answers with a valid database and signature succeeds as usual.

Catalog that fails:
a mirror that answers with a database list and a `.sig` that does not fit it.
The observed pair is the symptom above from push run 51976546105 on 2026-12-26.
The failing path is `sync_db_validate` lines 113-135,
`_alpm_check_pgp_helper` lines 855-862,
`_alpm_process_siglist` lines 960-973 and `sync_syncdbs` lines 167-180 above.

### The reproduction harness and its runs

On a rented Google Cloud machine from pushed commit `cbb5100fd31` on 2026-12-26,
a small Node HTTP server ran on the loopback address as the first mirror in a mirror list,
with `https://us.cachyos.org/repo/$arch_v4/$repo` second.
The server took the real `cachyos-extra-v4.db` and its `.db.sig` from the US mirror,
flipped one byte in the list and served the pair for every `.db` and `.db.sig` request.
The Containerfile copied that mirror list to `/etc/pacman.d/cachyos-v4-mirrorlist` and ran
`pacman --disable-sandbox --sync --refresh --noconfirm`.

Control build without the wrapper,
run directly with `podman build --network=host`:

```text
# proof-run-3.log control build on 2026-12-26
STEP 3/4: RUN pacman --disable-sandbox --sync --refresh --noconfirm
error: cachyos-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: cachyos-core-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: failed to synchronize all databases (unexpected error)
Error: building at STEP "RUN pacman --disable-sandbox --sync --refresh --noconfirm": while running runtime: exit status 1
```

The wrapper build,
run through `package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts`
with `--image localhost/monochromatic/pacman-mirror-proof --containerfile Containerfile --force -- --network=host`,
finished with exit status 0:

```text
# proof-run-3.log wrapper build on 2026-12-26
STEP 3/5: RUN pacman --disable-sandbox --sync --refresh --noconfirm
error: cachyos-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: cachyos-core-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid
error: failed to synchronize all databases (unexpected error)
:: Synchronizing package databases...
...
STEP 4/5: RUN echo mirror proof image built
mirror proof image built
COMMIT localhost/monochromatic/pacman-mirror-proof
pacman refresh failed with an invalid signature; retrying with another mirror first (retry 1 of 3)
```

The server's request list showed each of the three CachyOS `.db` files and their `.sig` files requested twice:
once while the local server was first,
and once after the wrapper moved it behind the US mirror.
`podman image exists localhost/monochromatic/pacman-mirror-proof` exited 0.
The wrapper accepted no invalid signature:
the first attempt failed,
the mirror list rotated,
and the second attempt downloaded valid pairs from the next mirror.

## Verified workarounds

The repository wraps `pacman` for every image built through
`package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts`.

`buildContainerImage` writes a short POSIX shell wrapper named `pacman` into a private directory under
`node_modules/.monochromatic/container-image-build/` and mounts it read-only at `/usr/local/bin/pacman` for the
`podman build` run.
`/usr/local/bin` precedes `/usr/bin` on the CachyOS image's `PATH`,
so every `pacman` command in a
Containerfile reaches the wrapper.
The wrapper:

- runs `/usr/bin/pacman` with the original arguments;
- retries only when the arguments request a refresh (`--refresh` or a short option cluster holding `y`) and
  pacman exited nonzero after both `failed to synchronize all databases` and
  `: signature from "..." is invalid`;
- moves the first active `Server` line of every `/etc/pacman.d/*mirrorlist` file after the last one before
  retrying,
  so the next mirror is first;
- prints `pacman refresh failed with an invalid signature; retrying with another mirror first (retry N of 3)`
  and tries again up to three retries,
  four attempts in all;
- exits with pacman's nonzero status when every retry failed,
  when no mirror list holds a second server,
  or
  when the failure is any other error;
- never edits `/etc/pacman.conf`,
  `SigLevel`,
  or signature checking,
  so an invalid signature is never accepted.

Tradeoffs:
the wrapper rotates every `*mirrorlist` file in `/etc/pacman.d`,
so other repositories move to their next
mirror too,
and four attempts cap a persistent failure instead of walking the whole mirror list.
It reaches pacman only when a Containerfile calls `pacman` by name on its `PATH`;
a Containerfile invoking
`/usr/bin/pacman` directly bypasses it.

The source change is in `package/test-harness/core-matrix/src/pacman-mirror-retry.ts`,
`package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts` and their unit tests.

## What does not work

- `SigLevel = Optional DatabaseOptional` or `TrustAll` would accept an invalid signature;
  it weakens the security
  check and is not a fix.
- Running `pacman --sync --refresh` again without changing the mirror list hits the same first mirror again:
  pacman checks the signature after the download and has no server retry on that path,
  and a new process
  resets its server error counts.
- `pacman --sync --refresh --refresh` (`-Syy`) only forces a database refresh;
  it still starts at the first server.
- Pinning or hand-picking one mirror only moves the failure to that mirror's bad days.
- Pacman's 404 failover and three-soft-error server skip do not apply because the signature failure happens
  after `_alpm_download` has finished and never calls `server_soft_error` or `curl_retry_next_server`.

## Upstream filing decision

Decision:
do not file a report to CachyOS or to pacman's project.
The task brief says no report is to be made;
the draft below stays in this file as a record.

The 6-constraint check:

1. Is it really upstream's fault?
   Pacman's architecture downloads database lists and signatures together,
   validates after the download,
   and
   has no retry to another server on invalid signatures.
   It is a behavior gap in upstream and CachyOS's fork,
   not a wording problem.
2. Can upstream fix it?
   Yes,
   by retrying the database fetch from the next server after an invalid database signature,
   or by checking
   the signature per server before accepting the list.
   The wrapper here is a consumer-side workaround because
   this repository cannot change the base image's pacman.
3. Are they supporting this use case?
   Pacman already supports multiple mirrors,
   failover on HTTP errors,
   and server blacklisting,
   so invalid
   mirror database signatures fit the supported multi-mirror use case.
4. Would the repo welcome our contribution?
   Not researched for a filing because the brief forbids filing and no report will be posted.
   Pacman's Arch
   GitLab page showed a sign-in gate for account registration on 2026-12-26.
5. Will they likely fix it?
   Not researched for a filing for the same reason;
   no conclusion is claimed.
6. Have we prototyped a minimal fix compatible with their architecture?
   A consumer-side wrapper is prototyped,
   unit-tested and proved by an image build in this repository,
   but no
   pacman C patch was written because filing is forbidden here.

Duplicate search:
no upstream tracker search was completed because no report is filed.
Searching `CachyOS/pacman` and pacman's GitLab tracker for existing reports remains open for anyone who
later decides to file.

Draft,
do not file as-is:

~~~markdown
Title: pacman --sync --refresh does not try another mirror when a database list has an invalid signature

Expected: with several servers in the mirrorlist, an invalid database list signature from the first server
should let pacman try the next server, as it does for HTTP 404.

Actual: `alpm_db_update` downloads every database list and its `.sig` from the same server via `payload->fileurl`,
validates after `_alpm_download` returns, and on an invalid signature sets `DB_STATUS_INVALID` and
`ALPM_ERR_DB_INVALID_SIG` in `sync_db_validate` without calling `payload_next_server` or `curl_retry_next_server`
again.

Reproduction:

1. Put a local HTTP server first in `/etc/pacman.d/cachyos-v4-mirrorlist` serving a database list and a `.sig`
   that does not match it, with a working mirror second.
2. Run `pacman --sync --refresh --noconfirm`.
3. Observed:
   `error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid`
   `error: failed to synchronize all databases (unexpected error)`.

Suggested fix: in `alpm_db_update`, after `sync_db_validate` returns an invalid signature, retry that database's
download from the next server before failing, or verify each downloaded list with its signature inside the
download loop so an invalid mirror is skipped like an HTTP error while keeping `SigLevel` enforcement intact.
~~~

## What was checked in this round

Written by Claude on 2026-12-26 from the brief and the harness runs in the repository.
Not approved and not final.
Open:
no report is filed,
and the upstream duplicate search is unrun because filing is forbidden.
