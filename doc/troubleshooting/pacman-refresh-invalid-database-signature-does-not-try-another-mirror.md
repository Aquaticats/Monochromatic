# pacman tries no other mirror for an invalid database signature or a refused package signature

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

Two runs of the push checks on `main` on 2026-12-30,
both attempts of run 52752546254 among them,
failed when the first mirror refused package files and a package signature.
Each printed:

```text
# command output of pacman 7.1.0.r9.g54d9411-6 from push run 52752546254 on 2026-12-30
error: failed retrieving file 'llvm-libs-23.1.7-2-x86_64_v3.pkg.tar.zst' from cdn77.cachyos.org : The requested URL returned error: 572
error: failed retrieving file 'glibc-2.44+r98+gdbfe61f146a2-2-x86_64_v4.pkg.tar.zst' from cdn77.cachyos.org : The requested URL returned error: 404
error: failed retrieving file 'libgit2-1:1.9.8-1.1-x86_64_v4.pkg.tar.zst.sig' from cdn77.cachyos.org : The requested URL returned error: 572
warning: too many errors from cdn77.cachyos.org, skipping for the remainder of this transaction
warning: failed to retrieve some files
error: failed to commit transaction (unexpected error)
```

The image's mirror list did hold many servers:

```text
# /etc/pacman.d/cachyos-v4-mirrorlist in docker.io/cachyos/cachyos-v4:latest on 2026-12-30
Server = https://cdn77.cachyos.org/repo/$arch_v4/$repo
Server = https://us.cachyos.org/repo/$arch_v4/$repo
Server = https://mirror.lesviallon.fr/cachy/repo/$arch_v4/$repo
```

## Root cause

The installed tool inside `docker.io/cachyos/cachyos-v4:latest` is CachyOS's pacman fork
at version `7.1.0.r9.g54d9411-6` (`pacman --version` and `pacman -Qi pacman` in that image on 2026-12-26).
The source behavior in this file was read from `54d94116164b0b2202c6061c4a59c6f3e70820d8`
(`git describe --tags --long --abbrev=7` prints `v7.1.0-9-g54d9411`),
and checked against CachyOS's fork at
[`663941f641595667f4e21052ea54060414bfeec3`](https://github.com/CachyOS/pacman/commit/663941f641595667f4e21052ea54060414bfeec3),
where `dload.c` and `signing.c` are identical and `be_sync.c` has the same download and validation
sequence with sqlite database parsing added.
The source links in this file point at that fork commit.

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
which calls `payload_next_server` again and rewrites `payload->fileurl`,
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
even when database signatures are optional:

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
there is no call to `payload_next_server` or `curl_retry_next_server` on this path,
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

### A package file fails over, but its signature file does not

The image had many mirrors,
so the mirror list was not the reason pacman stopped.
`download_files` gives every package payload the database's whole server list:

```c
// lib/libalpm/sync.c:854-860 at 663941f641595667f4e21052ea54060414bfeec3
payload->max_size = pkg->size;
payload->cache_servers = pkg->origin_data.db->cache_servers;
payload->servers = pkg->origin_data.db->servers;
payload->handle = handle;
payload->allow_resume = 1;
payload->download_signature = (siglevel & ALPM_SIG_PACKAGE);
payload->signature_optional = (siglevel & ALPM_SIG_PACKAGE_OPTIONAL);
```

See [package payload servers](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/sync.c#L854-L860).
An HTTP error at or above 400 on that payload calls `curl_retry_next_server`,
which calls `payload_next_server` and takes the next server in mirrorlist order.
A package file therefore moves to the next mirror by itself.

When a package file succeeds,
`curl_check_finished_download` builds the signature payload's URL from the URL that delivered the package,
not from a fresh server choice:

```c
// lib/libalpm/dload.c:614-669 at 663941f641595667f4e21052ea54060414bfeec3
if(!payload->signature && payload->download_signature && curlerr == CURLE_OK && payload->respcode < 400) {
    struct dload_payload *sig = NULL;
    char *url = payload->fileurl;
    ...
    MALLOC(sig->fileurl, len, FREE(sig); GOTO_ERR(handle, ALPM_ERR_MEMORY, cleanup));
    snprintf(sig->fileurl, len, "%s.sig", url);
    ...
    sig->signature = 1;
    sig->handle = handle;
    sig->force = payload->force;
    sig->unlink_on_fail = payload->unlink_on_fail;
    sig->errors_ok = payload->signature_optional;
    /* set hard upper limit of 16KiB */
    sig->max_size = 16 * 1024;

    curl_add_payload(handle, curlm, sig);
    (*active_downloads_num)++;
}
```

See [signature payload URL](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L614-L669).
Because `sig->fileurl` is already set and `sig->servers` is empty,
`curl_add_payload` takes the fixed-URL branch and asserts that no server list is present:

```c
// lib/libalpm/dload.c:762-765 at 663941f641595667f4e21052ea54060414bfeec3
if(payload->fileurl) {
    ASSERT(!payload->servers, GOTO_ERR(handle, ALPM_ERR_WRONG_ARGS, cleanup));
    ASSERT(!payload->filepath, GOTO_ERR(handle, ALPM_ERR_WRONG_ARGS, cleanup));
    payload->request_errors_ok = payload->errors_ok;
```

See [fixed URL payload branch](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L762-L765).
On an HTTP error at or above 400 the signature payload logs `failed retrieving file`,
counts one server soft error,
and calls `curl_retry_next_server`:

```c
// lib/libalpm/dload.c:528-555 at 663941f641595667f4e21052ea54060414bfeec3
if(payload->respcode >= 400) {
    if(!payload->request_errors_ok) {
        handle->pm_errno = ALPM_ERR_RETRIEVE;
        /* non-translated message is same as libcurl */
        snprintf(payload->error_buffer, sizeof(payload->error_buffer),
                "The requested URL returned error: %ld", payload->respcode);
        _alpm_log(handle, ALPM_LOG_ERROR,
                _("failed retrieving file '%s' from %s : %s\n"),
                payload->remote_name, hostname, payload->error_buffer);
        server_soft_error(handle, payload->fileurl);
    }
    ...
    if(curl_retry_next_server(curlm, curl, payload) == 0) {
        (*active_downloads_num)++;
        return 2;
    } else {
        payload->unlink_on_fail = 1;
        goto cleanup;
    }
}
```

See [HTTP error handling](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L528-L555).
`payload_next_server` finds no servers on that signature payload and returns `NULL`,
so `curl_retry_next_server` returns `-1`:

```c
// lib/libalpm/dload.c:445-447 at 663941f641595667f4e21052ea54060414bfeec3
if((server = payload_next_server(payload)) == NULL) {
    _alpm_log(payload->handle, ALPM_LOG_DEBUG,
            "%s: no more servers to retry\n", payload->remote_name);
    return -1;
}
```

See [`curl_retry_next_server`](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/dload.c#L445-L447).
A required signature payload that fails ends `curl_download_internal` with `err = -1`,
`download_files` logs `failed to retrieve some files`,
and pacman reports `failed to commit transaction (unexpected error)`.
The third error on that host prints the `too many errors` warning at `lib/libalpm/dload.c:200-201`.
In run 52752546254 the third error was the `libgit2` `.sig` file,
and no other server received that signature request.

### A retry must read the databases of the new mirror again

A retry without forcing a refresh can keep some databases from the first mirror:
pacman passes `force = 0` for a single `--refresh`,
and only a second `--refresh` sets `force = 1`:

```c
// src/pacman/util.c:167-173 at 663941f641595667f4e21052ea54060414bfeec3
int sync_syncdbs(int level, alpm_list_t *syncs)
{
    int ret;
    int force = (level < 2 ? 0 : 1);

    multibar_move_completed_up(false);
    ret = alpm_db_update(config->handle, syncs, force);
```

See [refresh force](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/src/pacman/util.c#L167-L173).
Every `--refresh` increments `config->op_s_sync`,
and `alpm_db_update` passes `force` into each database payload:

```c
// lib/libalpm/be_sync.c:174-213 at 663941f641595667f4e21052ea54060414bfeec3
int dbforce = force;
...
if(db->status & DB_STATUS_INVALID) {
    dbforce = 1;
}
...
payload->handle = handle;
payload->force = dbforce;
```

See [database payload force](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/be_sync.c#L174-L213).
Without `force = 1`,
a database whose remote date is not newer can stay as the first mirror served it,
while other databases and packages come from the next mirror,
mixing two mirror states in one transaction.
The wrapper therefore adds two `--refresh` flags to every retry,
so all sync databases are downloaded again and validated from the new mirror before the transaction runs.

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
That path is `curl_check_finished_download` lines 528-556 and `curl_retry_next_server` lines 438-455,
shown by push run 51937708363 on 2026-12-25 when `cdn77.cachyos.org` answered 404 and pacman continued.
A package file whose mirror answers an HTTP error at or above 400 also takes the next server,
because its payload carries the database's server list (lib/libalpm/sync.c:854-860).
A refresh whose mirror answers with a valid database and signature succeeds as usual.

Catalog that fails:
a mirror that answers with a database list and a `.sig` that does not fit it.
The observed pair is the one under "Symptom",
from push run 51976546105 on 2026-12-26.
The failing path is `sync_db_validate` lines 113-135,
`_alpm_check_pgp_helper` lines 855-862,
`_alpm_process_siglist` lines 960-973 and `sync_syncdbs` lines 167-180.
A mirror that answers 404 or 572 for a package signature fails the same way:
the signature payload has a fixed URL and no server list.
That is `lib/libalpm/dload.c:614-669` and `762-765`,
observed in push run 52752546254 on 2026-12-30.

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
so every `pacman` command in a Containerfile reaches the wrapper.
The wrapper:

- runs `/usr/bin/pacman` with the original arguments;
- retries an invalid database signature when the arguments request a refresh (`--refresh` or a short option cluster
  holding `y`) and pacman exited nonzero after both `failed to synchronize all databases` and
  `: signature from "..." is invalid`;
- retries a mirror retrieval failure in any sync command when pacman exited nonzero after a line built at
  `lib/libalpm/dload.c:535` naming `The requested URL returned error: <three digits>` from a mirror,
  together with `failed to retrieve some files` or `failed to synchronize all databases`;
- moves the first active `Server` line of every `/etc/pacman.d/*mirrorlist` file after the last one before retrying,
  so the next mirror is first;
- adds two `--refresh` flags to each retry,
  so pacman forces a fresh download of every sync database from the new mirror and cannot mix two mirror states;
- prints `pacman refresh failed with an invalid signature; retrying with another mirror first (retry N of 3)` or
  `pacman could not retrieve files from a mirror; retrying with another mirror first (retry N of 3)`,
  and tries again up to `PACMAN_MIRROR_RETRY_COUNT` retries,
  four attempts in all;
- exits with pacman's nonzero status when every retry failed,
  when no mirror list holds a second server,
  or
  when the failure is any other error,
  such as a full disk,
  a package conflict,
  or a target no repository holds,
  keeping pacman's own words;
- never edits `/etc/pacman.conf`,
  `SigLevel`,
  or signature checking,
  so an invalid signature is never accepted.

Tradeoffs:
the wrapper rotates every `*mirrorlist` file in `/etc/pacman.d`,
so other repositories move to their next mirror too,
four attempts cap a persistent failure instead of walking the whole mirror list,
and a retry downloads every database again instead of trusting the previous mirror's files.
It reaches pacman only when a Containerfile calls `pacman` by name on its `PATH`;
a Containerfile invoking `/usr/bin/pacman` directly bypasses it.

The source change is in `package/test-harness/core-matrix/src/pacman-mirror-retry.ts`,
`package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts` and their unit tests.
The unit tests use a stand-in `pacman` that prints captured pacman lines;
they reach no real mirror.

## What does not work

- `SigLevel = Optional DatabaseOptional` or `TrustAll` would accept an invalid signature;
  it weakens the security check and is not a fix.
- Running `pacman --sync --refresh` again without changing the mirror list hits the same first mirror again:
  pacman checks the database signature after the download and has no server retry on that path,
  and a new process resets its server error counts.
- Running `pacman --sync --refresh` again after a package signature refusal hits the same first mirror for that
  signature,
  because the signature payload has no server list.
- A retry that reuses the previous mirror's databases can mix two mirror states when the next mirror serves another
  state;
  the wrapper prevents that by adding two `--refresh` flags.
- `pacman --sync --refresh --refresh` (`-Syy`) only forces a database refresh;
  it still starts at the first server.
- Pinning or hand-picking one mirror only moves the failure to that mirror's bad days.
- Pacman's 404 failover does not apply to a signature payload pinned to one URL,
  and the three-soft-error server skip only ends the transaction after the required signature has already failed.

## Upstream filing decision

Decision:
do not file a report to CachyOS or to pacman's project.
Nobody asked for a report;
the draft in this section stays as a record.

The 6-constraint check:

1. Is it really upstream's fault?
   Pacman's architecture downloads database lists and signatures together,
   validates after the download,
   and has no retry to another server on invalid signatures.
   Package signature payloads also carry only the URL that delivered their package,
   with no server list to retry from.
   It is a behavior gap in upstream and CachyOS's fork,
   not a wording problem.
2. Can upstream fix it?
   Yes,
   by retrying the database fetch from the next server after an invalid database signature,
   by checking the signature per server before accepting the list,
   and by giving a package signature payload the package's server list or retrying it on the next server.
   The wrapper here is a consumer-side workaround because this repository cannot change the base image's pacman.
3. Are they supporting this use case?
   Pacman already supports multiple mirrors,
   failover on HTTP errors,
   and server blacklisting,
   so invalid mirror database signatures fit the supported multi-mirror use case.
4. Would the repo welcome our contribution?
   Not researched for a filing because the brief forbids filing and no report will be posted.
   Pacman's Arch GitLab page showed a sign-in gate for account registration on 2026-12-26.
5. Will they likely fix it?
   Not researched for a filing for the same reason;
   no conclusion is claimed.
6. Have we prototyped a minimal fix compatible with their architecture?
   A consumer-side wrapper is prototyped,
   unit-tested and proved by an image build in this repository,
   but no pacman C patch was written because filing is forbidden here.

Duplicate search:
no upstream tracker search was completed because no report is filed.
Searching `CachyOS/pacman` and pacman's GitLab tracker for existing reports remains open for anyone who
later decides to file.

Draft,
do not file as-is:

~~~markdown
Title: pacman does not try another mirror for an invalid database signature or a refused package signature

Expected: with several servers in the mirrorlist, an invalid database list signature from the first server
should let pacman try the next server, as it does for HTTP 404,
and a package signature refused by one server should let pacman fetch that signature from the next server,
as it already does for the package file.

Actual: `alpm_db_update` downloads every database list and its `.sig` from the same server via `payload->fileurl`,
validates after `_alpm_download` returns, and on an invalid signature sets `DB_STATUS_INVALID` and
`ALPM_ERR_DB_INVALID_SIG` in `sync_db_validate` without calling `payload_next_server` or `curl_retry_next_server`
again. A package signature payload is built from the package URL with no `servers` list,
so a 404 or 572 response for the `.sig` file ends the transaction without another server.

Reproduction:

1. Put a local HTTP server first in `/etc/pacman.d/cachyos-v4-mirrorlist` serving a database list and a `.sig`
   that does not match it, with a working mirror second.
2. Run `pacman --sync --refresh --noconfirm`.
3. Observed:
   `error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid`
   `error: failed to synchronize all databases (unexpected error)`.
4. For the package signature, serve a package file and answer 404 or 572 for its `.sig` file from the first
   mirror, with a working mirror second, and run `pacman --sync --refresh --noconfirm <package>`.
5. Observed:
   `error: failed retrieving file '<package>.sig' from <host> : The requested URL returned error: 572`
   `warning: failed to retrieve some files`
   `error: failed to commit transaction (unexpected error)`.

Suggested fix: in `alpm_db_update`, after `sync_db_validate` returns an invalid signature, retry that database's
download from the next server before failing, or verify each downloaded list with its signature inside the
download loop so an invalid mirror is skipped like an HTTP error while keeping `SigLevel` enforcement intact.
For a package signature payload, give it the database's server list so `curl_retry_next_server` can fetch the
signature from the next server, or retry the signature request on the next server on an HTTP error.
~~~

## What was checked in this round

Written by Claude on 2026-12-30 from the brief,
the source at CachyOS's fork commit `663941f641595667f4e21052ea54060414bfeec3`,
the mirror list read in `docker.io/cachyos/cachyos-v4:latest`,
and the unit tests in the repository.
Not approved and not final.
The unit tests in `package/test-harness/core-matrix/src/pacman-mirror-retry.unit.test.ts`
failed before the wrapper change on the package retrieval and forced refresh cases,
and passed after it;
they use a stand-in `pacman`,
not a live mirror.
Open:
no full image build against a mirror that refuses a package signature was run in this round,
no report is filed,
and the upstream duplicate search is unrun because filing is forbidden.
