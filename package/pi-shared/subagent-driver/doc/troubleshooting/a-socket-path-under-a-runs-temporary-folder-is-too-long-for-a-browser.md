# A socket Chrome keeps under a run's temporary folder does not fit its path, so `agent-browser` exits before it opens a page

Observed on 2026-11-28 with `agent-browser` 0.45.0,
Helium 0.22.5.1 (Chromium 158.0.8127.88) and Chromium 158.0.8127.36,
inside a Pi run of this repository's subagent driver:
`agent-browser open` printed
`Auto-launch failed: Chrome exited early (exit code: unknown) without writing DevToolsActivePort`
and Chrome's own message under it read
`FATAL:chrome/browser/process_singleton_posix.cc:315] Socket path too long: <run folder>/temporary-files-pi-wrote/org.chromium.Chromium.3LoIQr/SingletonSocket.`

This document is unapproved and non-final,
written by the round that fixed the driver's side of it (issue 6696).
The owner declares it complete.

## Symptom

Every browser command in a run fails,
whatever the URL:
`agent-browser open data:text/html,<h1>x</h1>` failed inside a run on 2026-11-28,
and the round that met it tried no other URL before reporting it.
The whole exit takes about a second:
Chrome never draws a page,
so a round cannot take a screenshot,
read rendered text,
or check a link it cites.
The same command works outside a run,
where `TMPDIR` is unset.
Issue 6696 records that the crash handler's AppArmor profile refused to read the crashed Chrome nine times that evening,
which is how a coordinating session saw it happen in more than one round;

## Root cause

Chrome holds a process singleton so that a second `chrome` started for the same profile hands its command line to the first.
On Linux it binds a unix socket for that,
and the socket's path is the temporary folder plus one folder of its own plus a fixed name.

Chrome makes its socket folder under the temporary folder it is given
(`chrome/browser/process_singleton_posix.cc:1045`,
in `ProcessSingleton::Create`):

```cc
  if (!socket_dir_.CreateUniqueTempDir(/*prefix=*/FILE_PATH_LITERAL(""))) {
```

`socket_dir_` is a `ScopedTempDir`,
and `CreateUniqueTempDir` asks for a directory under `base::GetTempDir()`
(`base/files/scoped_temp_dir.cc:38`):

```cc
bool ScopedTempDir::CreateUniqueTempDir(FilePath::StringViewType prefix) {
```

That path is `$TMPDIR` when `TMPDIR` is set,
and `/tmp` when it is not
(`base/files/file_util_posix.cc`,
`GetTempDir`).
With an empty prefix,
`FormatTemporaryFileName` supplies the build's own product prefix
(`base/files/file_util_posix.cc:1219`):

```cc
  std::string_view prefix = "org.chromium.Chromium";
```

and `GetTempTemplate` appends the `XXXXXX` that `mkdtemp` replaces with six characters
(`base/files/file_util_posix.cc:1265`):

```cc
  mkdtemp_template.append("XXXXXX");
```

So the folder is `org.chromium.Chromium.<six characters>`,
28 bytes,
and the socket inside it is `SingletonSocket`
(`chrome/common/chrome_constants.h:119`):

```cc
inline constexpr base::FilePath::CharType kSingletonSocketFilename[] =
    FILE_PATH_LITERAL("SingletonSocket");
```

The path it binds is therefore the temporary folder plus 45 bytes.

It refuses a path longer than the platform's socket address holds,
before `bind` is even called
(`chrome/browser/process_singleton_posix.cc:286`,
in `SetupSockAddr`):

```cc
  if (path.length() >= std::size(addr->sun_path))
```

and reports it as a fatal error
(`chrome/browser/process_singleton_posix.cc:314`):

```cc
  if (!SetupSockAddr(path, addr, socklen)) {
    LOG(FATAL) << "Socket path too long: " << path << ".";
```

`sun_path` is 108 bytes on Linux,
so the longest path Chrome accepts is 107 and the longest temporary folder it can be given is 62.

A run's temporary folder was `<run folder>/temporary-files-pi-wrote`,
and a run folder is named for its round.
On 2026-11-28 the longest run folder path under `${HOME}/temp/agent/pi-runs` was 178 bytes over 3081 run folders
(`find ${HOME}/temp/agent/pi-runs -mindepth 1 -maxdepth 1 -type d -printf '%p\n' | awk '{print length($0)}' | sort --numeric-sort | tail --lines=1`),
so the temporary folder was 203 bytes and the socket path 248.

## Verification

Measured on this machine on 2026-11-28,
Node 26.13.1,
Linux.

The platform's own limit,
taken at run time by binding sockets of growing length under a folder of the probe's own:
a path of 108 bytes bound,
and 109 bytes was refused with `listen EINVAL: invalid argument`.
Chrome is one byte stricter than the kernel here:
it refuses at 108,
so its limit is 107.

The reproduction is one command,
run in a shell whose `TMPDIR` names a folder as long as a run's:

```sh
# TMPDIR is the folder a run hands its programs; the number is the longest socket path Chrome accepts, 107.
TMPDIR=/home/user/temp/agent/pi-runs/<a long round name>-1/temporary-files-pi-wrote agent-browser open 'data:text/html,<h1>x</h1>'
```

Failing catalogs,
each run on 2026-11-28:

- One round's own run:
  `TMPDIR` of 152 bytes and a socket path of 197,
  which printed the message the round reported.
- The longest run folder measured,
  padded to 178 bytes in a test,
  whose socket path is 248 bytes:
  `listen EINVAL: invalid argument` from a bind at that path (`package/pi-shared/subagent-driver/src/a-socket-bound-under-the-temporary-folder-of-a-run-fits-its-path.unit.test.ts`,
  `cannot bind under the folder inside the run folder, which is why the run is handed a short path to it`).

Working catalogs:

- The platform's own limit,
  taken at run time:
  a bind at 108 bytes bound,
  one at 109 was refused.
- The link the driver now hands a run:
  57 bytes,
  so a socket path of 102,
  and `agent-browser open 'data:text/html,<title>a page inside a run</title><h1>opened inside a run</h1>'` printed `✓`,
  `agent-browser eval 'document.title'` answered `"a page inside a run"`,
  and `agent-browser close` printed `✓ Browser closed`.
  Run on 2026-11-28 inside a run of this driver whose run folder path was 249 bytes.
- The same session opened `https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc` and read the code at the line it anchored,
  which is what a round needs the browser for in the first place.

## Verified workarounds

This package's own answer,
built and tested (`package/pi-shared/subagent-driver/src/short-path-to-the-temporary-folder-of-a-run.ts`):
the run keeps its folder inside the run folder at `<run folder>/temporary-files-pi-wrote`,
and `TMPDIR`,
`TMP` and `TEMP` name a link to it at
`${HOME}/temp/agent/temporary-folder-links/<12 hex characters of the folder's SHA-256>`,
which is 57 bytes with `${HOME}` at `/home/user`.

Tradeoffs,
stated:

- The link is a second name for the folder,
  and it is kept after the run.
  The folder of links is under `~/temp`,
  whose daily expiry can take an old link while the files stay in the run folder.
- The key is 48 bits,
  so two different run folders can in principle share one.
  The driver reads the link before using it and refuses a start whose name already points at another folder,
  rather than writing through it.
- A `HOME` deep enough that even 57 bytes does not fit leaves no room for the socket.
  The driver then starts the run and notes the problem on the feed instead of refusing,
  because everything but socket-binding programs works there.
- Two things a round is not fixed by,
  named so nobody tries them:
  a shorter name for `temporary-files-pi-wrote` changes nothing
  (the run folder's own name is the long part),
  and pointing `TMPDIR` at a relative path binds a short socket path only while every program keeps its working directory,
  and it puts the files in the worktree,
  which is removed when the run ends.

A browser-side workaround,
if the driver could not be changed:
`TMPDIR=$(mktemp --directory /run/user/$(id -u)/ab.XXXXXX) agent-browser open ...`
(not run here;
it follows from the working catalog,
where the short path is what made the difference).
It puts a run's temporary files in a tmpfs that a reboot wipes,
which is the rule `ATH` keeps scratch out of in the first place.

## What does not work

- Sorting the length out from the round's side:
  `agent-browser` has no option that names a temporary folder,
  and the folder Chrome makes is under whatever `os.tmpdir()` answers in the process that launches it.
- Setting `TMP` or `TEMP` only:
  `TMPDIR` is read first when it is set,
  and the driver sets all three,
  so a round cannot shorten the path that way while `TMPDIR` is long.
  (The order was measured on 2026-11-19 with this machine's Node 26.13.1 and is stated in the package README.)
- A shorter `temporary-files-pi-wrote` name:
  the run folder's name dominates the path.
- `/run/user/<uid>` as the run's temporary folder:
  it is short enough for the socket and loses the files at reboot and logout.

Not run,
and so not claimed here:
`--headed` against a long path,
a temporary folder of an intermediate length,
and `--profile` or `--user-data-dir` as a way to move the socket folder.

## Upstream filing decision

Nothing is filed,
and the default is the reason:
the length is the platform's socket address,
and the folder is Chrome's own choice under the temporary folder it is given.
Walking the six constraints:

1. **Upstream's fault?**
   Not really.
   `sun_path[108]` is the kernel's structure,
   and Chrome's `SetupSockAddr` refuses what the kernel would refuse with `EINVAL` anyway,
   only earlier and with a message that says why.
   The behaviour we met is a consequence of the path we handed Chrome.
2. **Could upstream fix it?**
   It could,
   by not using `mkdtemp` under the temporary folder,
   but that would break the cookie check the code documents (a socket in a sticky folder is what protects a profile from another session).
   Not our call,
   and not needed for us.
3. **Do they support this use case?**
   A temporary folder of 203 bytes is not a case Chrome's documentation discusses.
4. **Would the repository welcome our contribution?**
   Not checked,
   because 1 and 2 already read no.
5. **Would they likely fix it?**
   No signal,
   and no reason to expect one.
6. **Have we prototyped a minimal fix?**
   Not for Chromium.
   The fix belongs at our boundary,
   and it is built and tested there.

`.out-of-scope/` was read on 2026-11-28:
it holds no Chromium entry
(`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`),
so no exemption applies and none was needed.

## The source lines this page cites

Each was opened in `agent-browser` on 2026-11-28 and the quoted text was found on the page it lands on:

- `SetupSockAddr`'s length check:
  [chromium/src@5b773aea/chrome/browser/process_singleton_posix.cc](https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=std%3A%3Asize(addr-%3Esun_path))
- the fatal message:
  [the same file](https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=%22Socket%20path%20too%20long%3A%20%22)
- the socket folder made under the temporary folder:
  [the same file](https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=socket_dir_.CreateUniqueTempDir)
- the socket's name appended to it:
  [the same file](https://chromium.googlesource.com/chromium/src/+/5b773aea42654c51dc99445a38b523ffb16206a1/chrome/browser/process_singleton_posix.cc#:~:text=Append(chrome%3A%3AkSingletonSocketFilename))
- `ScopedTempDir::CreateUniqueTempDir`:
  [chromium/src@9e99f5a7/base/files/scoped_temp_dir.cc](https://chromium.googlesource.com/chromium/src/+/9e99f5a70fe686c819d0c354ac580c3aaf5efd9e/base/files/scoped_temp_dir.cc#:~:text=ScopedTempDir%3A%3ACreateUniqueTempDir)
- the product prefix:
  [chromium/src@d045e019/base/files/file_util_posix.cc](https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=std%3A%3Astring_view%20prefix%20%3D%20%22org.chromium.Chromium%22)
- the `XXXXXX` template:
  [the same file](https://chromium.googlesource.com/chromium/src/+/d045e019c8ae9179f0d9df45fb3e2a8bd823d49c/base/files/file_util_posix.cc#:~:text=mkdtemp_template.append(%22XXXXXX%22))
- the socket's fixed name:
  [chromium/src@7d5039db/chrome/common/chrome_constants.h](https://chromium.googlesource.com/chromium/src/+/7d5039db17511234c1a0ec5bf1d46e59996420a7/chrome/common/chrome_constants.h#:~:text=kSingletonSocketFilename)
