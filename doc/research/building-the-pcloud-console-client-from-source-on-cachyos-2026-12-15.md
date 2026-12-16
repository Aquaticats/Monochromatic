# Building the pCloud console client from source on CachyOS in a container

This file records building the pCloud console client from upstream source in a container on 2026-12-15,
the failures and patches it took,
what the built binary printed,
and what the source says about pCloud's state database.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
It cites no owner acceptance of this revision.
The Pi run on the project's writer did every task recorded here and checked the build,
the container and host `--help` runs,
the `ldd` run,
the source reads and the upstream queries;
no second reviewer or owner has checked any of them.
The brief quotes the owner's answer of 2026-12-15:
"Keep pcloud,
pcloudcc.
We are supposed to install from source and fix anything not working ourselves by forking it."

What became of the files this record names:
the `keep/` folder and `<scratch>` stood in the round's scratch folder,
which expires a day after its last change.
The eleven patches are the first eleven commits after upstream's `980d2cadf670` on `master` of the fork `Aquaticat/console-client`,
applied in the order of their file names,
and the Containerfile of this record,
changed to copy that tree,
is the commit after them.
The coordinating session made the fork and those commits on 2026-12-15 and wrote this paragraph;
a path under the container's home folder is written as words.

## The commit built

The source was cloned with:

```sh
# clone upstream into the scratch folder, then disable pushes before any other work there
gh repo clone pcloudcom/console-client <scratch>/console-client -- --depth 1
git -C <scratch>/console-client remote set-url --push origin DISABLED
git -C <scratch>/console-client log -1 --format='commit %H%ncommitter date %cI%nauthor date %aI%nsubject %s'
```

The commit built is `980d2cadf670f1b14642c7dbe015f95bd2306175`.
Its committer and author dates are `2026-03-02T14:16:39+02:00`.
Its subject is `Update trusted certificates and pinned keys`.
The clone log is `keep/clone.log` and the commit details are `keep/cloned-commit.txt`.

## Commands run in order

`<scratch>` stands for `<scratch>`.
Every command that ran `podman`,
`gh` or `git` ran inside its own user scope:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=<percent> --property=MemoryMax=<size> \
  --property=TasksMax=<count> --property=IOWeight=1 -- bash -c '<command>'
```

The scopes were sized 200 percent CPU and 4 GiB for the clone and image pull,
200 percent CPU and 3 GiB for the image probes,
300 percent CPU and 6 GiB with `TasksMax=1024` for each image build,
and 100 percent CPU and 2 GiB for each single container run.

The setup and clone commands,
in order:

```sh
# setup and host probes
mkdir --parents <scratch>/keep
chmod 700 <scratch>
/lib64/ld-linux-x86-64.so.2 --help | grep --extended-regexp 'x86-64|supported'
uname -m
which podman systemd-run gh
podman --version
git --version

# clone upstream
cd <scratch> && gh repo clone pcloudcom/console-client console-client -- --depth 1 2>&1 | tee keep/clone.log
git -C <scratch>/console-client remote set-url --push origin DISABLED
git -C <scratch>/console-client log -1 --format='commit %H%ncommitter date %cI%nauthor date %aI%nsubject %s' | tee keep/cloned-commit.txt
```

The probes printed `x86-64`,
`x86_64`,
`/usr/bin/podman`,
`/usr/bin/gh`,
`podman version 6.2.1` and `git version 2.56.1`,
plus the repository's `monochromatic-git-policy-cli` wrapper line for `git`.
The loader printed `x86-64-v4 (supported, searched)`,
`x86-64-v3 (supported, searched)` and `x86-64-v2 (supported, searched)`.

The image pull and initial package probes,
in order:

```sh
# pull the project's base image
podman pull docker.io/cachyos/cachyos-v4:latest 2>&1 | tee keep/podman-pull.log

# inspect image compiler and package availability
podman run --rm --cpus=2 --memory=3g --pids-limit=512 --blkio-weight=10 \
  docker.io/cachyos/cachyos-v4:latest bash -c \
  'pacman --disable-sandbox --version | head -1; cmake --version | head -1; gcc --version | head -1; pacman --disable-sandbox -Si base-devel cmake boost boost-libs fuse2 zlib openssl systemd-libs udev pkgconf 2>&1 | grep -E "^(Name|Version|error|warning):" | head -80' \
  2>&1 | tee keep/initial-image-tool-versions.log

podman run --rm --cpus=2 --memory=3g --pids-limit=512 --blkio-weight=10 \
  docker.io/cachyos/cachyos-v4:latest bash -c \
  'pacman --disable-sandbox --sync --refresh --noconfirm 2>&1 | tail -5; for p in base-devel cmake boost boost-libs fuse2 fuse3 zlib openssl systemd-libs udev pkgconf sqlite; do printf "%s: " "$p"; pacman --disable-sandbox --query --info "$p" 2>&1 | grep -E "^(Version|error)" | head -1; done' \
  2>&1 | tee keep/initial-package-availability.log

podman run --rm --cpus=2 --memory=3g --pids-limit=512 --blkio-weight=10 \
  docker.io/cachyos/cachyos-v4:latest bash -c \
  'pacman --disable-sandbox --sync --refresh --noconfirm 2>&1 | tail -2; for p in cmake boost fuse2 fuse3 udev systemd-libs base-devel zlib openssl pkgconf; do printf "%s: " "$p"; pacman --disable-sandbox --sync --info "$p" 2>&1 | grep -E "^(Version|error)" | head -1; done' \
  2>&1 | tee keep/initial-package-availability-sync-info.log
```

The first probe reported that the package databases did not exist yet.
The sync query then reported `cmake: Version : 4.5.1-1.1`,
`boost: Version : 1.92.0-2.1`,
`fuse2: Version : 2.9.9-6`,
`fuse3: Version : 3.18.3-1.1`,
`systemd-libs: Version : 262.2-1`,
`base-devel: Version : 1-2` and `pkgconf: Version : 3.0.11-1.1`,
and reported `udev` not found.
The image compiler is `gcc (GCC) 16.2.1 20261122`.

The build attempts,
in order:

```sh
# attempt 1: Containerfile with zlib in pacman line
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt1 . 2>&1 | tee keep/build-attempt-1-unmodified-source.log

# attempt 2: Containerfile without zlib, unmodified source
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt2 . 2>&1 | tee keep/build-attempt-2-without-zlib-package.log

# attempts 3 to 16: patches accumulated in keep/*.patch; same build command
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt3 . 2>&1 | tee keep/build-attempt-3-gcc16-pointer-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt4 . 2>&1 | tee keep/build-attempt-4-clean-patch-apply.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt5 . 2>&1 | tee keep/build-attempt-5-delim-char-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt6 . 2>&1 | tee keep/build-attempt-6-callback-pointer-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt7 . 2>&1 | tee keep/build-attempt-7-first-login-error-argument-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt8 . 2>&1 | tee keep/build-attempt-8-psync-time-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt9 . 2>&1 | tee keep/build-attempt-9-commit-transaction-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt10 . 2>&1 | tee keep/build-attempt-10-rsa-lock-signature-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt11 . 2>&1 | tee keep/build-attempt-11-process-bres-prototype-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt12 . 2>&1 | tee keep/build-attempt-12-device-monitor-callback-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt13 . 2>&1 | tee keep/build-attempt-13-ptools-errors-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt14 . 2>&1 | tee keep/build-attempt-14-event-id-pointer-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt15 . 2>&1 | tee keep/build-attempt-15-crypto-keys-match-patch.log
cd <scratch> && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-attempt16 . 2>&1 | tee keep/build-attempt-16-cmake-version-patch.log

# attempts 17 to 19: a self-contained Containerfile that ran git clone inside the build
cd <scratch>/keep && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc . 2>&1 | tee <scratch>/keep/build-attempt-17-self-contained-containerfile.log
cd <scratch>/keep && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc . 2>&1 | tee <scratch>/keep/build-attempt-18-self-contained-containerfile-in-home.log
cd <scratch>/keep && podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc . 2>&1 | tee <scratch>/keep/build-attempt-19-self-contained-containerfile-mkdir-first.log

# final build verification with keep/Containerfile and the final patch set
cd <scratch> && podman build --file keep/Containerfile --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-final-verify . 2>&1 | tee keep/build-attempt-20-rebuilt-with-final-minimal-patches.log
cd <scratch> && podman build --file keep/Containerfile --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc-final-verify . 2>&1 | tee keep/build-attempt-21-rebuilt-with-final-patches.log
```

The Containerfile changed during attempts 1 to 16:
the `zlib` package was removed after attempt 1,
and the patch loop was changed from `patch -p1` to `patch --batch --forward -p1` after attempt 3.
The final Containerfile is `keep/Containerfile`.
The final build with it is attempt 21,
which succeeded.

The runtime and host checks,
in order:

```sh
# help inside the container from the first successful image
podman run --rm --cpus=1 --memory=2g --pids-limit=256 --blkio-weight=10 \
  localhost/pcloudcc-attempt16 bash -c 'cd /src/console-client/pCloudCC && ./pcloudcc --help' \
  2>&1 | tee keep/pcloudcc-help-inside-container.log

# copy built binary and library into the scratch folder
podman run --rm --cpus=1 --memory=2g --pids-limit=256 --blkio-weight=10 \
  --volume <scratch>/built:/out:rw localhost/pcloudcc-attempt16 \
  bash -c 'cp /src/console-client/pCloudCC/pcloudcc /out/ && cp /src/console-client/pCloudCC/libpcloudcc_lib.so /out/ && ls -l /out' \
  2>&1 | tee keep/copy-built-artifacts.log

# host dynamic linker and help checks
LD_LIBRARY_PATH=<scratch>/built ldd <scratch>/built/pcloudcc
LD_LIBRARY_PATH=<scratch>/built ldd <scratch>/built/libpcloudcc_lib.so
LD_LIBRARY_PATH=<scratch>/built <scratch>/built/pcloudcc --help
pacman --query fuse2
ldconfig -p | grep --fixed-strings libfuse

# host FUSE check
pacman --query fuse2 fuse3 fuse-common
command -v fusermount
command -v fusermount3
ls -l /usr/lib/libfuse.so.2 /usr/lib/libfuse3.so.4 /dev/fuse

# final image help check
podman run --rm --cpus=1 --memory=2g --pids-limit=256 --blkio-weight=10 \
  localhost/pcloudcc-final-verify bash -c 'cd /src/console-client/pCloudCC && ./pcloudcc --help' \
  2>&1 | tee keep/pcloudcc-help-from-final-verify-image.log

# final artifacts and host ldd and help checks
podman run --rm --cpus=1 --memory=2g --pids-limit=256 --blkio-weight=10 \
  --volume <scratch>/built:/out:rw localhost/pcloudcc-final-verify \
  bash -c 'cp /src/console-client/pCloudCC/pcloudcc /out/ && cp /src/console-client/pCloudCC/libpcloudcc_lib.so /out/ && ls -l /out' \
  2>&1 | tee keep/copy-built-artifacts-from-final-verify.log
LD_LIBRARY_PATH=<scratch>/built ldd <scratch>/built/pcloudcc
LD_LIBRARY_PATH=<scratch>/built <scratch>/built/pcloudcc --help
```

The source and upstream queries,
in order:

```sh
# read source files with nl, sed and rg; no files in the main checkout were changed
nl -ba pCloudCC/lib/pclsync/plibs.c | sed -n '395,455p'
nl -ba pCloudCC/lib/pclsync/pdatabase.h | sed -n '44,58p'
nl -ba pCloudCC/lib/pclsync/pdatabase.h | sed -n '155,175p'
nl -ba pCloudCC/lib/pclsync/pdatabase.h | sed -n '290,300p'
nl -ba pCloudCC/lib/pclsync/pcompat.c | sed -n '460,480p'
nl -ba pCloudCC/lib/pclsync/psynclib.c | sed -n '235,250p'
nl -ba pCloudCC/lib/pclsync/psettings.h | sed -n '132,142p'
nl -ba pCloudCC/lib/pclsync/pfs.c | sed -n '30,40p'
nl -ba pCloudCC/lib/pclsync/pfs.c | sed -n '3384,3438p'

# database version at upstream commits
gh api 'repos/pCloud/console-client/commits?path=pCloudCC/lib/pclsync/pdatabase.h&per_page=20'
gh api repos/pCloud/console-client/contents/pCloudCC/lib/pclsync/pdatabase.h?ref=980d2cadf670f1b14642c7dbe015f95bd2306175
gh api repos/pCloud/console-client/contents/pCloudCC/lib/pclsync/pdatabase.h?ref=f5805f20c3dc
gh api repos/pCloud/console-client/contents/pCloudCC/lib/pclsync/pdatabase.h?ref=1850db4446c9
gh api repos/pCloud/console-client/contents/pCloudCC/lib/pclsync/pdatabase.h?ref=f5e7ebe1173f

# upstream issues, searches and forks
gh issue list --repo pcloudcom/console-client --state all --limit 100 --json number,title,state,url,updatedAt > keep/upstream-issues-all.json
for q in "build fail" "compile error" "gcc" "cmake" "fuse" "fork" "compile" "Fedora" "Debian"; do gh issue list --repo pcloudcom/console-client --state all --search "$q" --limit 50 --json number,title,state,url; done > keep/upstream-issue-searches.txt
gh issue view <number> --repo pcloudcom/console-client --json number,title,state,createdAt,updatedAt,url,body,comments --jq ...
gh api repos/pcloudcom/console-client/forks --paginate --jq '.[] | {full_name, html_url, created_at, updated_at, pushed_at, stargazers_count, forks_count, default_branch, description}'
gh pr view 209 --repo pcloudcom/console-client --json number,title,state,url,createdAt,updatedAt,body
gh api repos/<fork>/commits?per_page=6
gh api repos/<fork>/commits/<sha>
```

The issue search command with `--search` returned `[]` for every term tried.
The full open and closed issue list was read with `--state all --limit 100` instead
(`keep/upstream-issues-all.json`,
`keep/upstream-issues-all.txt`).
The detailed issue bodies and comments are in `keep/upstream-build-issue-details-2026-12-15.txt`,
the fork listing is in `keep/upstream-forks-inspected.txt`,
and the fork commit patches are in `keep/upstream-fork-build-commits.txt`.
A failed helper invocation left `keep/upstream-build-issue-details.jsonl` with partial pretty-printed JSON;
the complete one-issue-per-record output is in `keep/upstream-build-issue-details-2026-12-15.txt`.

## Failures, causes and patches

The final patch files are all under `keep/`.
They apply in filename order and the build at attempt 21 succeeded with all of them.

### Attempt 1: zlib package conflict

The error was:

```text
:: zlib-1:1.4-1.1 and zlib-ng-compat-2.3.3-3 are in conflict. Remove zlib-ng-compat? [y/N]
error: unresolvable package conflicts detected
error: failed to prepare transaction (conflicting dependencies)
```

The cause was the CachyOS image already providing zlib through `zlib-ng-compat`.
Removing `zlib` from the `pacman` package line mended it.
This was a Containerfile change,
not a source patch.
The full log is `keep/build-attempt-1-unmodified-source.log`.

### Attempt 2: GCC 16 rejects pointer and constant errors in unmodified source

The unmodified source failed with `-Wint-conversion` errors in `psynclib.c`
at lines 2588 and 2689 (`parse_os_path` receives `DELIM_SEMICOLON` or `DELIM_DIR`,
which are integer character constants,
for a `char *` parameter),
and at lines 2870,
2883 and 2913 (integer variables initialized or assigned from pointers).
GCC 16 treats these as errors;
GCC 14 already made some of them errors by default.
The smallest source patch is `keep/gcc-16-pointer-and-const-errors.patch`.
It changes the `parse_os_path` parameter to a `char`,
fixed the two async callbacks
and the sync id allocation in `psynclib.c`,
and later added the function-pointer cast in `pcallbacks.c`.
The full log is `keep/build-attempt-2-without-zlib-package.log`.

### Attempt 3: patch applied twice in the build context

The source clone already had the first patch applied when attempt 3 copied it into the image,
so `patch` printed:

```text
Reversed (or previously applied) patch detected! Assume -R? [n]
Skipping patch.
4 out of 4 hunks ignored -- saving rejects to file pCloudCC/lib/pclsync/psynclib.c.rej
```

This was the run's own copied source state,
not an upstream defect.
A `git -C <scratch>/console-client checkout -- .` attempt to clear it was refused by
`monochromatic-git-policy-cli` with `linked-worktree-only`;
the patch was reversed with `patch --reverse -p1 < keep/gcc-16-pointer-and-const-errors.patch` instead,
and attempt 4 started from clean source.
The full log is `keep/build-attempt-3-gcc16-pointer-patch.log`.

### Attempt 4: delimiter parameter was still a pointer

`parse_os_path` still failed because the first patch had made `delim` a `const char *`,
while the callers pass character constants:
`error: passing argument 3 of 'parse_os_path' makes pointer from integer without a cast`.
The fix in `keep/gcc-16-pointer-and-const-errors.patch` was changed to `char delim`.
The full log is `keep/build-attempt-4-clean-patch-apply.log`.

### Attempt 5: commit callback cast is a function pointer, not a pointer to one

`pcallbacks.c:438` failed with:

```text
error: assignment to 'data_event_callback' ... from incompatible pointer type 'void (**)(...)'
```

The cast in `psync_init_data_event` was changed from `(data_event_callback*)ptr`
to `(data_event_callback)ptr` in `keep/gcc-16-pointer-and-const-errors.patch`.
The full log is `keep/build-attempt-5-delim-char-patch.log`.

### Attempt 6: wrong argument passed as the error buffer

`pdiff.c:700` passed `res` (a `binresult *`) to `create_backend_event`,
whose last parameter is `char **err`:
`error: passing argument 9 of 'create_backend_event' from incompatible pointer type`.
`keep/wrong-error-argument-in-first-login-event.patch` adds a local `char *eventError`,
passes `&eventError` and frees it after the call.
The full log is `keep/build-attempt-6-callback-pointer-patch.log`.

### Attempt 7: stray argument to `psync_time`

`ptimer.c:167` called `psync_time(NULL)` while `psync_time` takes no parameters:
`error: too many arguments to function 'psync_time'; expected 0, have 1`.
`keep/stray-null-argument-to-psync-time.patch` removes the argument.
The full log is `keep/build-attempt-7-first-login-error-argument-patch.log`.

### Attempt 8: stray argument to `psync_sql_commit_transaction`

`pdownload.c:442` called `psync_sql_commit_transaction(sql)` while the function takes no parameters:
`error: too many arguments to function 'psync_sql_commit_transaction'; expected 0, have 1`.
`keep/stray-argument-to-sql-commit-transaction.patch` removes the argument.
The full log is `keep/build-attempt-8-psync-time-patch.log`.

### Attempt 9: RSA decrypt lock signature mismatch

`pp2p.c:629` failed with incompatible pointer types for both arguments of `psync_ssl_rsa_decrypt_symm_key_lock`.
The header and implementation declared `psync_rsa_privatekey_t *` and `const psync_encrypted_symmetric_key_t *`,
but every caller passes the key and encrypted value themselves,
not pointers to them.
`keep/rsa-decrypt-lock-signature-mismatch.patch` changes the declaration and definition to take the values.
The full log is `keep/build-attempt-9-commit-transaction-patch.log`.

### Attempt 10: missing `process_bres` prototype

`publiclinks.c:717` failed with
`error: implicit declaration of function 'process_bres' [-Wimplicit-function-declaration]`.
The function is defined later in the same file at line 1478,
after the callers.
`keep/missing-process-bres-prototype.patch` adds its prototype near the top of the file.
The full log is `keep/build-attempt-10-rsa-lock-signature-patch.log`.

### Attempt 11: timer callback signature mismatch

`pdevice_monitor.c:35` registered `void devmon_activity_timer_action()` as a `psync_timer_callback`,
whose type is `void (*)(struct _psync_timer_t *, void *)`:
`error: passing argument 1 of 'psync_timer_register' from incompatible pointer type`.
`keep/device-monitor-timer-callback-signature.patch` changes the function to take `psync_timer_t timer, void *param`.
The patch preserves the file's CRLF line endings so only one line changes.
The full log is `keep/build-attempt-11-process-bres-prototype-patch.log`.

### Attempt 12: several errors in `ptools.c`

`ptools.c` failed with:
missing `<stdio.h>` for `sprintf`,
`P_BOOL(charBuff, ...)` passing `char (*)[258]` where the macro expects a string,
`fName[k] = NULL` assigning a void pointer to a char,
and passing `char msgErr[1024]` where `backend_call` expects `char **err`.
`keep/ptools-compilation-errors.patch` includes `<stdio.h>`,
changes the `P_BOOL` argument to `charBuff[i]`,
changes `fName[k] = 0`,
replaces `msgErr` with a `char *msgErr = NULL`
and passes `&msgErr` in both calls,
freeing `msgErr` at the end.
The full log is `keep/build-attempt-12-device-monitor-callback-patch.log`.

### Attempt 13: integer event id passed as a pointer

`pfs.c:2443` passed `PEVENT_BKUP_F_DEL_DRIVE`,
an integer constant,
to `psync_run_thread1` whose third parameter is `void *`:
`error: passing argument 3 of 'psync_run_thread1' makes pointer from integer without a cast`.
`keep/event-id-passed-as-pointer.patch` changes the call to `(void *)(uintptr_t)PEVENT_BKUP_F_DEL_DRIVE`.
The callback was already changed in the first patch to cast the pointer back to `int`.
The full log is `keep/build-attempt-13-ptools-errors-patch.log`.

### Attempt 14: stray arguments to `crypto_keys_match`

`pcloudcrypto.c:1693` called `crypto_keys_match(pub, priv)` while that function takes no
parameters and uses the global keys:
`error: too many arguments to function 'crypto_keys_match'; expected 0, have 2`.
`keep/stray-arguments-to-crypto-keys-match.patch` calls `crypto_keys_match()` with no arguments.
The full log is `keep/build-attempt-14-event-id-pointer-patch.log`.

### Attempt 15: CMake 4.5 rejects `cmake_minimum_required(VERSION 2.6)`

The `pclsync` library built,
then `pCloudCC/lib/mbedtls/CMakeLists.txt` failed with:

```text
CMake Error at CMakeLists.txt:1 (cmake_minimum_required):
  Compatibility with CMake < 3.5 has been removed from CMake.
```

`keep/cmake-minimum-version-2-6-removed.patch` raises the minimum version from 2.6 to 3.5
in both `pCloudCC/CMakeLists.txt` and `pCloudCC/lib/mbedtls/CMakeLists.txt`.
CMake then prints a deprecation warning about versions below 3.10,
which does not stop the build.
The full log is `keep/build-attempt-15-crypto-keys-match-patch.log`.

### Attempt 16 and attempt 21: successful builds

Attempt 16 built `localhost/pcloudcc-attempt16` with the patches as they stood then.
The final patch set was refined afterwards:
`device-monitor-timer-callback-signature.patch` was reduced to one line without changing line endings,
and `wrong-error-argument-in-first-login-event.patch` was changed
to use a real `char *eventError` buffer instead of passing `NULL`.
Attempt 21 rebuilt with `keep/Containerfile` and the final patches and succeeded,
producing `localhost/pcloudcc-final-verify`.
The full logs are `keep/build-attempt-16-cmake-version-patch.log`,
`keep/build-attempt-20-rebuilt-with-final-minimal-patches.log` and
`keep/build-attempt-21-rebuilt-with-final-patches.log`.

### Attempts 17 to 19: git clone inside the build is refused by the host's AppArmor profile

A self-contained Containerfile that ran `git clone` inside `podman build` failed.
Attempt 17 printed:

```text
fatal: could not create leading directories of '/src/console-client': Permission denied
Error: building at STEP "RUN git clone --depth 1 https://github.com/pcloudcom/console-client.git /src/console-client": while running runtime: exit status 128
```

Attempt 18 printed:

```text
fatal: could not create work tree dir '<the home folder inside the container>/console-client': Permission denied
```

Attempt 19,
after an `mkdir -p` step,
printed:

```text
fatal: destination path '<the home folder inside the container>/console-client' already exists and is not an empty directory.
```

The cause is the host's AppArmor profile for `git`,
which attaches to `/usr/bin/git` by path inside a container as well as outside it,
and refuses `mkdir` in paths its profile has no rule for.
This is the recorded behavior in `doc/troubleshooting/git-cannot-mkdir-inside-the-container-proof.md`.
The probe logs are `keep/build-attempt-17-self-contained-containerfile.log`,
`keep/build-attempt-18-self-contained-containerfile-in-home.log`,
`keep/build-attempt-19-self-contained-containerfile-mkdir-first.log`,
`keep/build-root-write-probe.log`,
`keep/container-root-write-probe.log`,
`keep/container-mkdir-probe.log`,
`keep/build-git-clone-probe.log` and `keep/build-git-write-probe.log`.
Attempt 17's log was written at 2026-12-15T15:08:35-05:00;
attempt 18's at 2026-12-15T15:08:51-05:00;
attempt 19's at 2026-12-15T15:09:28-05:00.
The run did not widen the AppArmor profile.
The recorded `keep/Containerfile` instead copies the upstream clone made on the host into
the image and applies the patches there.
An attempted read of `/var/log/audit/audit.log` failed with `Permission denied`,
so the run could not read the audit records itself.

### Host guard refusals

A `rm -f "$S/keep/upstream-build-issue-details.jsonl"` command was refused by the
repository's deletion guard because the path used a shell variable.
The file was left in place and the full issue details were written to a different file,
`keep/upstream-build-issue-details-2026-12-15.txt`.
A `git -C <scratch>/console-client checkout -- .` command was refused by
`monochromatic-git-policy-cli` with `linked-worktree-only`;
`patch --reverse -p1` was used to undo the patch in the clone.

## What `pcloudcc --help` and `ldd` printed

Inside the container,
`localhost/pcloudcc-attempt16` printed the same output as
`localhost/pcloudcc-final-verify` in `keep/pcloudcc-help-inside-container.log` and
`keep/pcloudcc-help-from-final-verify-image.log`:

```text
pCloud console client v.2.0.1
Allowed options:
  -h [ --help ]             produce help message
  -u [ --username ] arg     pCloud account name
  -p [ --password ]         Ask pCloud account password
  -c [ --crypto ]           Ask crypto password
  -y [ --passascrypto ] arg Use user password as crypto password also.
  -d [ --daemonize ]        Daemonize the process.
  -o [ --commands  ]        Parent stays alive and processes commands. 
  -m [ --mountpoint ] arg   Mount point where drive to be mounted.
  -k [ --commands_only ]    Daemon already started pass only commands
  -n [ --newuser ]          Switch if this is a new user to be registered.
  -s [ --savepassword ]     Save password in database.
```

The exit status was 0.
On the host,
with `LD_LIBRARY_PATH=<scratch>/built` for that one command,
`ldd <scratch>/built/pcloudcc` printed:

```text
	linux-vdso.so.1 (0x00007f77668f0000)
	libpcloudcc_lib.so => <scratch>/built/libpcloudcc_lib.so (0x00007f77664be000)
	libfuse.so.2 => /usr/lib/libfuse.so.2 (0x00007f776647f000)
	libz.so.1 => /usr/lib/libz.so.1 (0x00007f7766454000)
	libudev.so.1 => /usr/lib/libudev.so.1 (0x00007f7766404000)
	libstdc++.so.6 => /usr/lib/libstdc++.so.6 (0x00007f77660d9000)
	libm.so.6 => /usr/lib/libm.so.6 (0x00007f7765fd0000)
	libgcc_s.so.1 => /usr/lib/libgcc_s.so.1 (0x00007f7765f9b000)
	libc.so.6 => /usr/lib/libc.so.6 (0x00007f7765d54000)
	/lib64/ld-linux-x86-64.so.2 => /usr/lib64/ld-linux-x86-64.so.2 (0x00007f77668f2000)
```

The host `--help` run also exited 0 and printed the same text as the container run.
The final logs are `keep/host-ldd-and-help-final.log` and `keep/copy-built-artifacts-from-final-verify.log`.
The earlier run is in `keep/host-ldd-and-help.log` and `keep/copy-built-artifacts.log`.

## Which FUSE it builds against

The source builds against FUSE 2.
`pCloudCC/CMakeLists.txt:57` links `fuse` into `pcloudcc_lib`;
`pCloudCC/lib/pclsync/pfs.c:33` includes `<fuse.h>`,
and the file uses the FUSE 2 API
(`struct fuse_chan`,
`fuse_loop_mt`,
`fuse_unmount`,
`fuse_destroy`).
The built `libpcloudcc_lib.so` resolves `libfuse.so.2` to `/usr/lib/libfuse.so.2`.
The host has `fuse2 2.9.9-6`,
which provides `/usr/lib/libfuse.so.2` and `/usr/bin/fusermount`,
so the host has the FUSE library the built binary needs.
The host also has `fuse3 3.18.3-1.1` and `/usr/bin/fusermount3`,
and `/dev/fuse` exists.
The source also contains a runtime check at `pCloudCC/lib/pclsync/pfs.c:3386` that runs `which fusermount3` and,
when `fusermount3` is present,
omits the `-ononempty` option at `pCloudCC/lib/pclsync/pfs.c:3420`.
The source was not changed for FUSE.
The host FUSE check is in `keep/host-fuse-check.log`.

## What the source says about the state database

The database path is `~/.pcloud/data.db`.
`PSYNC_DEFAULT_DB_NAME` is `data.db` and `PSYNC_DEFAULT_POSIX_DIR` is `.pcloud`
at `pCloudCC/lib/pclsync/psettings.h:137` and `:138`.
`psync_get_default_database_path` builds that path at `pCloudCC/lib/pclsync/pcompat.c:460` to `:480`.
`psync_init` calls `psync_get_default_database_path` at `pCloudCC/lib/pclsync/psynclib.c:236` and then calls
`psync_sql_connect(psync_database)` at `pCloudCC/lib/pclsync/psynclib.c:243`.
`psync_sql_connect` is at `pCloudCC/lib/pclsync/plibs.c:395`.
It checks whether the file exists at `plibs.c:411` to `:412`,
opens it with `sqlite3_open` at `plibs.c:414`,
runs the configuration pragmas from `PSYNC_DATABASE_CONFIG`
(`PRAGMA page_size=4096`,
`journal_mode=WAL`,
`synchronous=1`,
`locking_mode=EXCLUSIVE`,
`cache_size=8000`,
`foreign_keys=ON`,
defined at `pCloudCC/lib/pclsync/pdatabase.h:48` to `:56`) at `plibs.c:427`,
creates the schema only when the file did not exist at `plibs.c:428` to `:429`,
deletes the `justcheckingiflocked` setting at `plibs.c:430`,
reads `dbversion` from `setting` at `plibs.c:437`,
and for every version below `PSYNC_DATABASE_VERSION` runs `psync_db_upgrade[i]` at `plibs.c:438` to `:446`.
`PSYNC_DATABASE_VERSION` is 22 at `pCloudCC/lib/pclsync/pdatabase.h:46`.
The upgrade statements are the array at `pCloudCC/lib/pclsync/pdatabase.h:159` to `:299`;
the last one sets `dbversion` to 22 at `pdatabase.h:297`.

Whether a client built from today's source changes the format of the preserved
`data.db` at its first start depends on the stored `dbversion`.
If the preserved file has `dbversion=22`,
`psync_sql_connect` skips the upgrade loop
because `22 < 22` is false at `plibs.c:438`,
and the schema is not changed;
only the pragmas,
the `justcheckingiflocked` delete and the `UPDATE task` at `psynclib.c:248` run.
If its `dbversion` is below 22,
the upgrade loop runs the corresponding statements from
`pdatabase.h:159` to `:299` and rewrites tables and `dbversion` in place at first start.
The schema code has not changed since upstream commit `f5805f20c3dc`
(2021-11-15,
`Last electron lib version.`),
which also has `#define PSYNC_DATABASE_VERSION 22`;
`pCloudCC/main.cpp:9` still declares version `2.0.1`.
The run did not read `/mnt/encrypted/pcloud/data.db` because the brief forbids reading or
writing `/mnt/encrypted/pcloud` or `~/.pcloud`,
so it did not confirm the stored value.
The commit version history is in `keep/database-version-across-upstream-commits.txt`.

## What upstream issues and forks show

The open and closed issue list contains several build-failure reports:
[issue 208](https://github.com/pCloud/console-client/issues/208) (`'make fs' fails in lib/pclsync`,
open,
reports Ubuntu 25.10 and GCC 14 `-Wint-conversion` errors;
a comment suggests `CC="gcc -fpermissive"` or `-Wno-error=int-conversion -Wno-error=incompatible-pointer-types`),
[issue 202](https://github.com/pCloud/console-client/issues/202) (`Doesn't compile on Debian 13`,
open,
reports the same GCC flags and Boost static link errors),
[issue 203](https://github.com/pCloud/console-client/issues/203) (`FAiled to compile it on raspberry pi`,
open,
answered with a v3.0.0 preview),
[issue 207](https://github.com/pCloud/console-client/issues/207) (`Could not build on arm64 / nvidia spark`,
closed,
answered with a v3.0.0 preview),
[issue 191](https://github.com/pCloud/console-client/issues/191) (`Trouble compiling in Fedora`,
open,
with Fedora package commands),
[issue 210](https://github.com/pCloud/console-client/issues/210) (`Extra step needed to work on Fedora 44 Workstation`,
closed),
[issue 147](https://github.com/pCloud/console-client/issues/147),
[issue 141](https://github.com/pCloud/console-client/issues/141),
[issue 116](https://github.com/pCloud/console-client/issues/116),
[issue 112](https://github.com/pCloud/console-client/issues/112),
[issue 107](https://github.com/pCloud/console-client/issues/107),
[issue 102](https://github.com/pCloud/console-client/issues/102),
[issue 183](https://github.com/pCloud/console-client/issues/183),
[issue 185](https://github.com/pCloud/console-client/issues/185),
[issue 151](https://github.com/pCloud/console-client/issues/151),
[issue 155](https://github.com/pCloud/console-client/issues/155),
[issue 167](https://github.com/pCloud/console-client/issues/167),
[issue 144](https://github.com/pCloud/console-client/issues/144),
[issue 140](https://github.com/pCloud/console-client/issues/140),
[issue 121](https://github.com/pCloud/console-client/issues/121) and
[issue 91](https://github.com/pCloud/console-client/issues/91).
The login failure is [issue 211](https://github.com/pCloud/console-client/issues/211) (`Login failing in cclient`,
open,
created 2026-11-28),
whose last comment on 2026-12-14 points to
[PR 209](https://github.com/pCloud/console-client/pull/209) (`Prompt for TFA code in CLI on PSTATUS_TFA_REQUIRED.`,
open).
The issues read in full are in `keep/upstream-build-issue-details-2026-12-15.txt`.

The fork listing from `gh api repos/pcloudcom/console-client/forks` has many entries.
The ones with commits after upstream `980d2cadf670` are:
[elbrondor/console-client](https://github.com/elbrondor/console-client) (pushed 2026-12-01,
one commit `6eb574e1` `Fix modern GCC build and login fallback`,
with GCC fixes very close to the patches in `keep/` plus a digest-login fallback and a TFA/login change);
[james-duvall/pCloud-console-client](https://github.com/james-duvall/pCloud-console-client) (pushed 2026-03-22,
commits `715a2de1` adding `-std=gnu17` and warning downgrades to the pclsync Makefile,
and `b8d149f4` adding a Fedora package list);
[Sheldonari/pcloudcc](https://github.com/Sheldonari/pcloudcc) (pushed 2026-10-01,
commit `89297e82` `Fix compilation issues from mbedtls and pclsync`,
with similar source fixes,
a CMake 3.5 bump and an `$ORIGIN/../lib` install rpath,
and a debug-logging block added to `pcompat.c` that names a personal path);
[fabianonunes/console-client](https://github.com/fabianonunes/console-client) (pushed 2026-12-02,
commits including `752c8665` documenting `CMAKE_POLICY_VERSION_MINIMUM=3.5`,
`e9dfca10` adding an `$ORIGIN` install rpath,
and `84f73acf` and later login changes that disable digest login,
default to the US region
and prompt for a 2FA code);
and [xiaowan108/console-client](https://github.com/xiaowan108/console-client) (pushed 2026-12-09,
whose one code commit `cbacf6cf` `for newer system` mostly adds
checked-in CMake build artifacts and line-ending changes).
Other recently pushed forks,
such as [julienisapunk/console-client](https://github.com/julienisapunk/console-client),
[winternewt/console-client](https://github.com/winternewt/console-client),
[needleshaped/pcloud-console-client](https://github.com/needleshaped/pcloud-console-client),
[jf99/pCloud-console-client](https://github.com/jf99/pCloud-console-client),
[CarstenMertes/console-client](https://github.com/CarstenMertes/console-client) and
[gdzevo/console-client](https://github.com/gdzevo/console-client),
show no commits newer than upstream `980d2cadf670` in their default branch.
[Sheldonari/pcloudcc](https://github.com/Sheldonari/pcloudcc),
[elbrondor/console-client](https://github.com/elbrondor/console-client) and
[james-duvall/pCloud-console-client](https://github.com/james-duvall/pCloud-console-client)
are the forks with build work,
but none is a clearly maintained long-running fork;
elbrondor is the most recent build-fix fork (2026-12-01),
and fabianonunes has login and packaging work from 2026-12-02.
Older specialized forks include [jvaskonen/pcloud-console-client](https://github.com/jvaskonen/pcloud-console-client)
described as `pcloud console client with changes for fuse3`,
[alexandersprick/pcloud-console-client](https://github.com/alexandersprick/pcloud-console-client) for `allow_other`,
and [leolivier/console-client-rpi5](https://github.com/leolivier/console-client-rpi5) for Raspberry Pi 5.
The fork listing and inspected commits are in `keep/upstream-forks-inspected.txt` and
`keep/upstream-fork-build-commits.txt`.

## What could not be found out or left open

The preserved `data.db` was not read,
so whether it holds `dbversion=22` is not confirmed;
the answer in the section `What the source says about the state database` is conditional.
The client was not logged in,
started as a daemon,
mounted,
or given a pCloud account,
because the brief forbids those actions;
so login behavior,
mounting behavior and the first-start database upgrade on the real state folder were not exercised.
Only `--help` was run on the host.
The run did not test whether the built client's login succeeds on 2026-12-15;
upstream issue 211 and the forks' login commits show that login fixes are in flux.
The run did not retrieve or test PR 209,
TFA handling or the login fallback in the forks.
The full audit log could not be read because `/var/log/audit/audit.log` answered `Permission denied`,
so the AppArmor refusal of `git clone` inside the build is read
from the existing troubleshooting record and the container error,
not from this run's audit lines.
The self-contained Containerfile variant that clones inside the build is not the one kept in `keep/Containerfile`;
it failed under this host's AppArmor `git` profile.
No branch,
commit or push was made;
the coordinating session is expected to read `keep/`
and commit it.

## Files kept

The report,
Containerfile,
patches and evidence logs are under `keep/`.
The binary and its library used for the host `ldd` check are under the scratch folder's
`built/` directory and are not kept in `keep/`.
The patches are:

- `keep/gcc-16-pointer-and-const-errors.patch`
- `keep/wrong-error-argument-in-first-login-event.patch`
- `keep/stray-null-argument-to-psync-time.patch`
- `keep/stray-argument-to-sql-commit-transaction.patch`
- `keep/rsa-decrypt-lock-signature-mismatch.patch`
- `keep/missing-process-bres-prototype.patch`
- `keep/device-monitor-timer-callback-signature.patch`
- `keep/ptools-compilation-errors.patch`
- `keep/event-id-passed-as-pointer.patch`
- `keep/stray-arguments-to-crypto-keys-match.patch`
- `keep/cmake-minimum-version-2-6-removed.patch`
