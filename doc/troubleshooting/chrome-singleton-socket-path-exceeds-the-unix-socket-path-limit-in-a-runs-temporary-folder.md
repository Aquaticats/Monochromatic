# Chrome 158 and 160 abort when a run's temporary folder pushes `SingletonSocket` past the Unix socket path limit

Unapproved and non-final,
written on 2026-12-18 from issue #6696,
the package record [`a-socket-path-under-a-runs-temporary-folder-is-too-long-for-a-browser.md`][package-record],
and a container reproduction.
This page adds the missing root-level record:
the 107-byte limit Chrome enforces,
the singleton socket Chrome binds under `$TMPDIR`,
and why the subagent driver's short temporary path is the fix.
The AppArmor crash-handler context stays in [the AppArmor tuning record][apparmor-record];
the first `Socket path too long` observation and the short-`TMPDIR` workaround stay in
[Browserslist Chrome Extended Stable][browserslist-record].
Still open:
owner approval.
No upstream filing is recommended.

## Symptom

Every command that launches a browser with a long `TMPDIR` fails before a page opens.
In a Pi run on 2026-11-28,
`agent-browser open` printed
`Auto-launch failed: Chrome exited early (exit code: unknown) without writing DevToolsActivePort`,
with Chrome's own line under it:

```text
FATAL:chrome/browser/process_singleton_posix.cc:315] Socket path too long: <run folder>/temporary-files-pi-wrote/org.chromium.Chromium.3LoIQr/SingletonSocket.
```

The full symptom and the browser-side commands are in [the package record][package-record].

A second failure form is the kernel's own refusal:
a socket path of 109 bytes or more makes `bind` fail with `listen EINVAL: invalid argument`,
measured in a container on 2026-12-18.
Chrome refuses a 108-byte path itself,
one byte before the kernel's own limit on Linux,
so Chrome's maximum accepted socket path is 107 bytes.

## Root cause

Chrome on Linux holds a process singleton so a second browser for the same profile hands its command line to the first.
It keeps that singleton socket under the temporary folder it is given,
and the path is that folder plus 45 bytes:
`/org.chromium.Chromium.<six characters>/SingletonSocket`.

### The 107-byte limit

`SetupSockAddr` refuses a path whose length reaches `addr->sun_path`'s size
(`chrome/browser/process_singleton_posix.cc:286`,
[selection][ps-setup-check]):

```cc
// chrome/browser/process_singleton_posix.cc:286
  if (path.length() >= std::size(addr->sun_path))
    return false;
```

`SetupSocket` turns that refusal into a fatal error
(`chrome/browser/process_singleton_posix.cc:314` to `315`,
[selection][ps-fatal]):

```cc
// chrome/browser/process_singleton_posix.cc:314 to 315
  if (!SetupSockAddr(path, addr, socklen)) {
    LOG(FATAL) << "Socket path too long: " << path << ".";
  }
```

`sun_path` is 108 bytes on Linux,
so Chrome accepts at most 107 bytes.
A temporary folder longer than 62 bytes makes the socket path longer than 107 bytes.

### Where Chrome makes the folder and the socket

`ProcessSingleton::Create` creates `socket_dir_` under `base::GetTempDir()`
(`chrome/browser/process_singleton_posix.cc:1045`,
[selection][ps-create]):

```cc
// chrome/browser/process_singleton_posix.cc:1045
  if (!socket_dir_.CreateUniqueTempDir(/*prefix=*/FILE_PATH_LITERAL(""))) {
```

`GetTempDir` reads `TMPDIR` when it is set and falls back to `/tmp`
(`base/files/file_util_posix.cc:1111` to `1124`,
[selection][util-tempdir]):

```cc
// base/files/file_util_posix.cc:1111 to 1124
bool GetTempDir(FilePath* path) {
  const char* tmp = getenv("TMPDIR");
  if (tmp && tmp[0]) {
    *path = FilePath(tmp);
    return true;
  }

  // Android branch omitted.
  *path = FilePath("/tmp");
  return true;
}
```

`ScopedTempDir::CreateUniqueTempDir` calls `CreateNewTempDirectory`
(`base/files/scoped_temp_dir.cc:44`,
[selection][scoped-create]):

```cc
// base/files/scoped_temp_dir.cc:44
  if (!CreateNewTempDirectory(prefix, &path_)) {
```

`CreateNewTempDirectory` asks `GetTempDir` and passes `GetTempTemplate(prefix, false)`
(`base/files/file_util_posix.cc:1274` and `1278`,
[selection][util-create-new]):

```cc
// base/files/file_util_posix.cc:1274 to 1279
  if (!GetTempDir(&tmpdir)) {
    return false;
  }

  return CreateTemporaryDirInDirImpl(tmpdir, GetTempTemplate(prefix, false),
                                     new_temp_path);
```

`GetTempTemplate` gives `FormatTemporaryFileName` the `XXXXXX` that `mkdtemp` replaces
(`base/files/file_util_posix.cc:127` to `130`,
[selection][util-template]):

```cc
// base/files/file_util_posix.cc:127 to 130
base::FilePath GetTempTemplate(FilePath::StringViewType prefix, bool hidden) {
  return FormatTemporaryFileName(
      StrCat({prefix, prefix.empty() ? "" : ".", "XXXXXX"}), hidden);
}
```

With an empty prefix,
`FormatTemporaryFileName` supplies `org.chromium.Chromium`
(`base/files/file_util_posix.cc:1219`,
[selection][util-prefix]):

```cc
// base/files/file_util_posix.cc:1219
  std::string_view prefix = "org.chromium.Chromium";
```

and joins it to the identifier with a dot
(`base/files/file_util_posix.cc:1221`,
[selection][util-format]):

```cc
// base/files/file_util_posix.cc:1221
  return FilePath(StrCat({hidden ? "." : "", prefix, ".", identifier}));
```

Finally `ProcessSingleton::Create` appends `kSingletonSocketFilename` to that folder
(`chrome/browser/process_singleton_posix.cc:1059` to `1060`,
[selection][ps-socket-path]):

```cc
// chrome/browser/process_singleton_posix.cc:1059 to 1060
  base::FilePath socket_target_path =
      socket_dir_.GetPath().Append(chrome::kSingletonSocketFilename);
```

`kSingletonSocketFilename` is `SingletonSocket`
(`chrome/common/chrome_constants.h:119` to `120`,
[selection][constants-socket]):

```cc
// chrome/common/chrome_constants.h:119 to 120
inline constexpr base::FilePath::CharType kSingletonSocketFilename[] =
    FILE_PATH_LITERAL("SingletonSocket");
```

The folder name is therefore `org.chromium.Chromium.<six characters>`,
28 bytes,
and the socket path is the temporary folder plus `/` (one byte),
that folder name (28 bytes),
`/` (one byte),
and `SingletonSocket` (15 bytes),
45 bytes in all.

The package record cites `mkdtemp_template.append("XXXXXX")` at
`base/files/file_util_posix.cc:1265` to `1266` for this template.
That line is in `CreateTemporaryDirInDir`,
which `ScopedTempDir::CreateUniqueTempDir` does not call.
The call path above uses `GetTempTemplate` at `base/files/file_util_posix.cc:127` to `130`
([the earlier line][util-mkdtemp]).
The correction changes no conclusion:
`GetTempTemplate` also appends `XXXXXX` and the folder name is the same 28 bytes.

### Why the driver's short temporary path is the fix

A run's temporary folder is `<run folder>/temporary-files-pi-wrote`.
A run folder is named for its round,
and the package record measured the longest run folder path at 178 bytes on 2026-11-28,
so the folder the driver used to give `TMPDIR` was 203 bytes and the socket path 248 bytes.

The driver keeps that folder in place and gives `TMPDIR`,
`TMP`,
and `TEMP` a symlink of 57 bytes on this machine:
`<scratch root>/temporary-folder-links/<12 hexadecimal characters of the folder path's SHA-256>`
(`package/pi-shared/subagent-driver/src/short-path-to-the-temporary-folder-of-a-run.ts:47`,
`:63`,
and `:268` to `:330`;
`package/pi-shared/subagent-driver/src/temporary-folder-of-a-run.ts:212` to `:239`).
Chrome reads `TMPDIR` through `GetTempDir`,
so its singleton folder is made under the 57-byte path and its socket is 102 bytes,
under Chrome's 107-byte limit,
while the files still land in the run's own `temporary-files-pi-wrote` folder through the link.
The driver also binds a socket at Chrome's depth under the link before Pi starts
and puts a refusal on the run's feed as `temporaryFolder.socketProblem` instead of refusing the start
(`package/pi-shared/subagent-driver/src/socket-under-the-temporary-folder-of-a-run.ts:136` to `:190`;
`package/pi-shared/subagent-driver/src/short-path-to-the-temporary-folder-of-a-run.ts:316` to `:330`).

The package's own account is
[the README section "Why a run is handed a short path to its temporary folder"][package-readme].

## Verification

Versions under test:
`Google Chrome for Testing 160.0.8195.19` in `localhost/monochromatic-playwright:latest`
(Chromium 1259) on 2026-12-18;
`node:26-slim` with Node 26.15.1 for the kernel bind probe on 2026-12-18;
and the package record's `agent-browser` 0.45.0 with Helium 0.22.5.1 (Chromium 158.0.8127.88)
and Chromium 158.0.8127.36 on 2026-11-28.
This run also has `agent-browser` 0.45.1 with Chrome 158.0.8127.36,
and its `TMPDIR` measured 57 bytes and the socket path under it 102 bytes on 2026-12-18.

### Kernel bind limit

Run in a disposable `node:26-slim` container on 2026-12-18:

```sh
# doc/troubleshooting/chrome-singleton-socket-path-exceeds-the-unix-socket-path-limit-in-a-runs-temporary-folder.md
podman run --rm --cpus=1 --memory=256m --pids-limit=64 --network=none -i \
  docker.io/library/node:26-slim node --input-type=module -e "
import fs from 'node:fs';
import net from 'node:net';
const base = '/tmp/s';
fs.mkdirSync(base);
for (const length of [106, 107, 108, 109]) {
  const path = base + '/' + 's'.repeat(length - base.length - 1);
  const server = net.createServer();
  try {
    await new Promise((resolve, reject) => {
      server.once('error', reject);
      server.listen(path, resolve);
    });
    console.log('length=' + path.length + ' bound');
    server.close();
  } catch (error) {
    console.log('length=' + path.length + ' refused ' + error.code + ' ' + error.message);
  }
}
"
```

Working catalog:

- `length=106 bound`
- `length=107 bound`
- `length=108 bound`

Failing catalog:

- `length=109 refused EINVAL listen EINVAL: invalid argument /tmp/s/ssss...`

### Chrome with a long and a short `TMPDIR`

Run in a disposable `localhost/monochromatic-playwright:latest` container on 2026-12-18:

```sh
# doc/troubleshooting/chrome-singleton-socket-path-exceeds-the-unix-socket-path-limit-in-a-runs-temporary-folder.md
podman run --rm --cpus=1 --memory=1g --pids-limit=256 --network=none \
  localhost/monochromatic-playwright:latest /bin/bash -c '
CHROME=/ms-playwright/chromium-1259/chrome-linux64/chrome
LONG=/tmp/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
SHORT=/tmp/short
mkdir -p "$LONG" "$SHORT"
echo "long TMPDIR"
TMPDIR="$LONG" timeout 20 "$CHROME" --headless=new --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/profile-long --dump-dom "data:text/html,<h1>x</h1>" 2>&1
echo "long exit=$?"
echo "short TMPDIR"
TMPDIR="$SHORT" timeout 20 "$CHROME" --headless=new --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/profile-short --dump-dom "data:text/html,<h1>x</h1>" 2>&1
echo "short exit=$?"
'
```

Failing catalog:

- `TMPDIR` was 75 bytes and the socket path 120 bytes.
- Chrome exited 134 (SIGABRT) with the `Socket path too long` fatal line quoted under "Symptom",
  naming `/tmp/aaaa.../org.chromium.Chromium.<six characters>/SingletonSocket`.

Working catalogs:

- `TMPDIR` was 10 bytes (`/tmp/short`) and the socket path 55 bytes.
  Chrome exited 0 and printed `<html><head></head><body><h1>x</h1></body></html>`;
  D-Bus connection errors appeared on stderr and the page still loaded.
- This run's `agent-browser` opened and read the Chromium source pages on 2026-12-18
  while `TMPDIR` was the 57-byte driver link.

The package's regression test passed on 2026-12-18 after this build:
`task-run //package/pi-shared/subagent-driver:build`.
The socket test is:
`src/a-socket-bound-under-the-temporary-folder-of-a-run-fits-its-path.unit.test.ts`.
It passed its suite of three checks:
a socket at Chrome's depth binds under the short path for the longest measured run folder,
the folder inside the run folder cannot bind,
and the platform limit measurement binds at the limit and is refused one byte later.

## Verified workarounds

The driver-side fix is built and tested;
its full account and tradeoffs are in [the package record][package-record].
In short,
`TMPDIR`,
`TMP`,
and `TEMP` name a link under the scratch root while the files stay in the run folder.
Tradeoffs:

- The links folder keeps one entry per run and the driver does not prune it.
- The key is 48 bits,
  and a name already naming another folder stops the start rather than being followed.
- A `HOME` deep enough that the 57-byte path is still too long for a socket does not stop the run;
  the driver notes the socket problem on the feed and starts Pi,
  because programs that do not bind a socket under `$TMPDIR` still work.
- The links live under `~/temp`,
  so the daily expiry can remove an old link while the files stay in the run folder.

A browser-side workaround is a short `TMPDIR` for the command,
such as `TMPDIR=/tmp/short` or a folder under `/run/user/<uid>`.
The container harness under "Verification" shows the `/tmp/short` arm working.
Tradeoffs:
a `/run/user` folder loses the files at logout or reboot,
and moving scratch there conflicts with rule `ATH`;
a per-command variable also changes every program the command starts.
A folder under `/run/user` was not run in this investigation;
the package record states the same length arithmetic for it.

## What does not work

[The package record][package-record] lists the rejected approaches with their reasons:

- A shorter name for `temporary-files-pi-wrote` changes nothing because the run folder's own name is the long part.
- Setting only `TMP` or `TEMP` leaves `TMPDIR` first.
- A relative `TMPDIR` binds a short path only while every program keeps its working directory,
  and it puts files inside the worktree.
- `/run/user/<uid>` is short enough for the socket but loses files at reboot and logout.
- `agent-browser` has no option that names a temporary folder.

Not measured here:
Chrome's `--profile` or `--user-data-dir` as a way to move the socket folder,
a temporary folder of intermediate length,
and `--headed` against a long path.

## Upstream filing decision

Nothing is filed.
The default is not to file,
and constraints 1 and 2 already read no.
`.out-of-scope/` was read on 2026-12-18;
it holds no Chromium entry,
so no exemption applies.

1.  **Is it really upstream's fault?**
    No.
    `sun_path` is the platform's socket address and Chrome's check reports the length clearly before `bind`.
    A temporary folder of 203 bytes is the path this repository handed Chrome.
2.  **Can upstream fix it?**
    It could move the socket out of the temporary folder or shorten the folder name,
    but the code puts the socket in a sticky temporary folder to protect a profile from another session,
    so a fix changes a security property and is not needed for this use case.
3.  **Are they supporting this use case?**
    No documented use case puts a 200-byte temporary folder under Chrome.
4.  **Would the repo welcome our contribution?**
    Not assessed;
    constraints 1 and 2 already read no,
    and no filing is proposed.
5.  **Would they likely fix it?**
    No signal;
    the searches on 2026-12-18 found no Chromium issue or change for this failure.
6.  **Have we prototyped a minimal fix?**
    Not for Chromium.
    The fix belongs at our boundary and is built and tested there.
    The automatic prototype condition does not hold because constraints 1 and 2 read no.

### Searches on 2026-12-18

- `gh search issues --repo chromium/chromium "Socket path too long SingletonSocket" --limit 20`:
  no matches.
- `gh search prs --repo chromium/chromium "Socket path too long SingletonSocket" --limit 20`:
  no matches.
- `gh search issues "Socket path too long SingletonSocket" --limit 20`:
  two unrelated GitHub repositories,
  neither Chromium.
- `gh search prs "Socket path too long SingletonSocket" --limit 20`:
  unrelated merged changes in other projects,
  none touching Chromium.
- Web search for `site:issues.chromium.org "Socket path too long" OR "SingletonSocket"`:
  old unrelated Chromium issues about an IME daemon and flaky tests,
  no long-path report.
- Web search for `site:bugs.chromium.org "Socket path too long" process_singleton_posix`:
  no results.

No work in progress on Chromium's files,
branch,
or tracker was found by these searches.

### Readiness check on 2026-12-18

The draft is not fileable,
so this records the check as far as it ran,
not a recommendation to file.

1.  Latest release and other maintained lines:
    Chrome 160.0.8195.19 was run in the container;
    Chrome 158.0.8127.36 and Chromium 158.0.8127.88 are the versions in the package record.
    Other maintained lines were not tested.
2.  Prior art:
    the searches above found no Chromium issue or change that moves the singleton socket
    or shortens its path for a long temporary folder.
3.  Target intake:
    not read,
    because the draft is not fileable and no issue or pull request is to be opened.
4.  Automation and trust system:
    not read for the same reason;
    no repository trust-list search was run.
5.  Duplicate,
    work-in-progress,
    and trust searches on the day:
    duplicate and work-in-progress searches are the list under "Searches on 2026-12-18";
    trust-system search was not run.
6.  The draft's own reproduction:
    the container harness under "Verification" was run exactly as written on 2026-12-18,
    and produced the abort and the success arm.
7.  A runnable reproduction repository:
    not created,
    because nothing is published and the reproduction stays in this page.
8.  Verdict:
    not ready to file,
    and not recommended for filing;
    the blocker is constraints 1 and 2,
    not missing work.

### Risk and draft status

Filing this upstream is the poster's decision.
The Chromium issue tracker is public and tied to the filer's account,
so a report is attributable to a real person;
no filing is recommended here.
The draft stays for a future session and is **do not file as-is**.

~~~md
# Chrome aborts with "Socket path too long" when TMPDIR leaves less than 62 bytes before Chrome's 107-byte socket limit

Labels: none chosen

## Symptom

Starting Chrome or Chromium with a long `TMPDIR` exits with SIGABRT before opening a page:

```text
FATAL:chrome/browser/process_singleton_posix.cc:315] Socket path too long: /tmp/aaaaaaaa.../org.chromium.Chromium.<six characters>/SingletonSocket.
```

Chrome accepts at most 107 bytes for the socket path,
so a temporary folder longer than 62 bytes fails.
The Linux kernel bind accepts 108 bytes and refuses 109 with `EINVAL`
(measured in Node 26.15.1 in `node:26-slim`).

## Reproduction

The same disposable container harness as "Verification" in the page this draft comes from:

```sh
# draft reproduction: disposable Playwright container, long then short TMPDIR
podman run --rm --cpus=1 --memory=1g --pids-limit=256 --network=none \
  localhost/monochromatic-playwright:latest /bin/bash -c '
CHROME=/ms-playwright/chromium-1259/chrome-linux64/chrome
LONG=/tmp/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
SHORT=/tmp/short
mkdir -p "$LONG" "$SHORT"
echo "long TMPDIR"
TMPDIR="$LONG" timeout 20 "$CHROME" --headless=new --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/profile-long --dump-dom "data:text/html,<h1>x</h1>" 2>&1
echo "long exit=$?"
echo "short TMPDIR"
TMPDIR="$SHORT" timeout 20 "$CHROME" --headless=new --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/profile-short --dump-dom "data:text/html,<h1>x</h1>" 2>&1
echo "short exit=$?"
'
```

The long arm exits 134 with `FATAL:chrome/browser/process_singleton_posix.cc:315] Socket path too long`.
The short arm exits 0 and prints the page HTML.

## Root cause

`ProcessSingleton::Create` calls `socket_dir_.CreateUniqueTempDir` with an empty prefix
([selection][d-ps-create]).
`ScopedTempDir::CreateUniqueTempDir` calls `CreateNewTempDirectory`
([selection][d-scoped-create]).
`CreateNewTempDirectory` asks `GetTempDir` and `GetTempTemplate`
([selection][d-util-create-new]).
`GetTempDir` reads `TMPDIR`
([selection][d-util-tempdir]),
`GetTempTemplate` builds `prefix + "." + "XXXXXX"`
([selection][d-util-template]),
`FormatTemporaryFileName` uses `org.chromium.Chromium`
([selection][d-util-prefix])
and joins it to the identifier
([selection][d-util-format]),
and `ProcessSingleton::Create` appends `SingletonSocket`
([selection][d-ps-socket-path]),
whose name is `kSingletonSocketFilename`
([selection][d-constants-socket]).
The suffix is 45 bytes.
`SetupSockAddr` rejects `path.length() >= std::size(addr->sun_path)`
([selection][d-ps-setup-check]),
and `SetupSocket` logs the fatal line
([selection][d-ps-fatal]).

## Suggested fix

No Chromium change is requested here.
Callers should keep `TMPDIR` at 62 bytes or less,
or shorten the folder that chooses it;
the subagent driver that met this problem now points `TMPDIR` at a 57-byte symlink to the run folder.
If Chromium changed anything,
documenting the socket-path budget in `ProcessSingleton::Create`
(`chrome/browser/process_singleton_posix.cc:1042` to `1060`) would help callers;
moving the socket out of the sticky temporary folder would change a security property.

[d-ps-create]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=socket_dir_.CreateUniqueTempDir
[d-scoped-create]: https://chromium.googlesource.com/chromium/src/+/9e99f5a70fe686c819d0c354ac580c3aaf5efd9e/base/files/scoped_temp_dir.cc#:~:text=CreateNewTempDirectory%28prefix
[d-util-create-new]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=CreateTemporaryDirInDirImpl%28tmpdir
[d-util-tempdir]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=getenv%28%22TMPDIR%22%29
[d-util-template]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=GetTempTemplate
[d-util-prefix]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=org.chromium.Chromium
[d-util-format]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=return%20FilePath%28StrCat
[d-ps-socket-path]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=socket_dir_.GetPath%28%29.Append
[d-constants-socket]: https://chromium.googlesource.com/chromium/src/+/7d5039db17511234c1a0ec5bf1d46e59996420a7/chrome/common/chrome_constants.h#:~:text=kSingletonSocketFilename
[d-ps-setup-check]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=path.length()%20%3E%3D%20std
[d-ps-fatal]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=Socket%20path%20too%20long
~~~

[package-record]: ../../package/pi-shared/subagent-driver/doc/troubleshooting/a-socket-path-under-a-runs-temporary-folder-is-too-long-for-a-browser.md
[package-readme]: ../../package/pi-shared/subagent-driver/README.md
[apparmor-record]: cachyos-apparmor-enforcement-workload-tuning.md
[browserslist-record]: browserslist-chrome-extended-stable.md
[ps-setup-check]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=path.length()%20%3E%3D%20std
[ps-fatal]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=Socket%20path%20too%20long
[ps-create]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=socket_dir_.CreateUniqueTempDir
[ps-socket-path]: https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=socket_dir_.GetPath%28%29.Append
[util-tempdir]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=getenv%28%22TMPDIR%22%29
[util-create-new]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=CreateTemporaryDirInDirImpl%28tmpdir
[util-template]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=GetTempTemplate
[util-prefix]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=org.chromium.Chromium
[util-format]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=return%20FilePath%28StrCat
[util-mkdtemp]: https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=mkdtemp_template.append(%22XXXXXX%22)
[scoped-create]: https://chromium.googlesource.com/chromium/src/+/9e99f5a70fe686c819d0c354ac580c3aaf5efd9e/base/files/scoped_temp_dir.cc#:~:text=CreateNewTempDirectory%28prefix
[constants-socket]: https://chromium.googlesource.com/chromium/src/+/7d5039db17511234c1a0ec5bf1d46e59996420a7/chrome/common/chrome_constants.h#:~:text=kSingletonSocketFilename
