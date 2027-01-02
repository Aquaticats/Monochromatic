# marksman 2026-12-18 does not answer LSP initialize while loading this repository in the main checkout

Status:
unapproved and non-final.
A Pi round wrote this on 2027-01-02.
What is done:
the time from `marksman server` start to its `initialize` answer was measured on copies of the tracked files,
the synchronous workspace load was traced through the `marksman` source,
and `marksman`,
`markdown-oxide` and `rumdl` were asked the same LSP requests on real repository files.
What is checked:
the source trace was compared with the main branch at commit `051d1b3b95f43aa82f50362a44a7971f6bc45c9d`,
the main checkout failure was reproduced for 140 seconds,
and each source citation was opened in `agent-browser`.
What is open:
no program code or configuration was changed;
the proposed server switch is not applied;
the newest `marksman` main branch was read from its source diff,
not built or run,
because no .NET SDK is installed on this machine;
no upstream issue or comment was filed.

## Symptom

`marksman server` started by the Slint IDE for a Markdown file in `/home/user/Monochromatic`
never answers the LSP `initialize` request within the IDE's 60 second start deadline.
The server logs its start and the start of the workspace load,
then writes nothing more before it is killed.
On 2027-01-02 the owner's probe recorded no answer within 150 seconds;
a probe of this round recorded no answer within 140.100 seconds.

```text
# standard error of marksman server for /home/user/Monochromatic
[08:04:17 INF] <LSP Entry> Starting Marksman LSP server: {"arch": "X64", "os": "CachyOS", "version": "2026-12-18"}
[08:04:18 INF] <Folder> Loading folder documents: {"uri": "file:///home/user/Monochromatic"}
```

The same `marksman` binary in the Git worktree
`/home/user/Monochromatic/.claude/worktrees/pi-why-marksman-never-finishes-loading-this-repository`
answers `initialize` after 1.005 seconds.
Its verbose log says:
`[WRN] <Folder> Workspace folder is bogus` and
`[DBG] <MarksmanServer> Completed reading workspace folders: {"numNotes": 0, "numFolders": 0}`.

`markdown-oxide` 0.25.12 answered `initialize` on the main checkout after 31.5 seconds in the owner's measurement;
a run of this round did not answer within 55 seconds.
`rumdl` 0.5.0 answered after 0.2 seconds in the owner's measurement
and after 0.199 seconds in this round.

## Root cause

### Why only the main checkout loads a workspace

The worktree's `.git` is a file.
`Folder.isRealWorkspaceFolder` accepts a folder only when a marker file exists
or when `Directory.Exists` finds one of `.git`,
`.hg`,
`.svn` or `.jj`:

- [`Marksman/Folder.fs:247-262`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Folder.fs#L247-L262)
  has `markerDirs = [| ".git"; ".hg"; ".svn"; ".jj" |]` and `Directory.Exists(Path.Join(root, marker))`.
- The main checkout's `.git` is a directory,
  so `marksman` enters multi-file workspace mode.
- The worktree's `.git` is a file,
  so the folder is rejected as bogus
  and only opened single files are served.
  The 1.005 second answer comes from that single-file mode,
  not from loading this repository faster.

### What Initialize does before answering

`Initialize` loads every workspace folder synchronously before it returns its result:

- [`Marksman/Server.fs:528-578`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Server.fs#L528-L578)
  calls `let folders = ServerUtil.readWorkspace userConfig workspaceFolders`
  at line 537 and builds `initResult` at line 574.
- [`Marksman/Folder.fs:503-521`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Folder.fs#L503-L521)
  calls `let documents = loadDocs parserSettings folderId`
  at line 519 and then `multiFile name folderId documents folderConfig`.
- [`Marksman/Folder.fs:341-401`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Folder.fs#L341-L401)
  walks the tree recursively with `let files = di.GetFiles()` and `let dirs = di.GetDirectories()`.
  Every directory is checked against the ignore matchers;
  every markdown file is read and parsed through `Doc.tryLoad`;
  every non-markdown or ignored file is sent to `logger.trace "Skipping ignored file"`.
- [`Marksman/Doc.fs:103-112`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Doc.fs#L103-L112)
  reads the whole file with `new StreamReader` and builds the parsed document.
- [`Marksman/Folder.fs:475-490`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Folder.fs#L475-L490)
  turns the document sequence into a `Map`
  and calls `Conn.Conn.mk (Oracle.oracle data lookup)`.
- [`Marksman/Conn.fs:769-778`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Conn.fs#L769-L778)
  walks every document symbol and calls `evaluateReference` for every reference.
- [`Marksman/GitIgnore.fs:49-73`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/GitIgnore.fs#L49-L73)
  checks each path against the compiled ignore globs.
  `Folder.fs:245` reads `.ignore`,
  `.gitignore` and `.hgignore` in every directory.

### Where the measured time goes

The time grows with the number of files and directories,
not with one file and not with the links between documents.
The measurements used copies in this run's scratch folder,
with hard links to the same files between cases.

- The main checkout has 65,113 tracked files from `git ls-files`,
  of which 5,939 end in `.md` from `git ls-files '*.md'`.
  The other 59,174 tracked files are not markdown.
- A copy of only the 5,939 tracked markdown files,
  the root `.gitignore` and a `.git` directory as workspace marker,
  answered `initialize` after 19.6 seconds wall time and 9.8 seconds of CPU time.
- The same 5,939 files with empty contents answered after 8.5 seconds wall time
  and 2.0 seconds of CPU time.
  The markdown text parse and reference graph therefore add about 7.8 seconds of CPU time.
- Six groups of 990 files each cost 2.83 to 3.40 seconds of CPU time per group.
  No group contained the cost.
- The largest tracked markdown file,
  `package/git-policy/cli/SPEC.md` (1,875,371 bytes),
  alone cost 1.07 seconds of CPU time against 0.84 seconds for the one-file baseline.
  No single file or line accounts for the failure.
- Adding 59,174 empty files at the tracked non-markdown paths to the 5,939 markdown copies,
  with the original `.gitignore`,
  raised `initialize` to 83.5 seconds wall time,
  with 10.2 seconds of user CPU time and 2.5 seconds of system CPU time.
  `marksman` does not read non-markdown contents;
  the added wall time is the synchronous enumeration and logging of the extra files.
- A 20 second `--verbose 5` trace on the main checkout logged 17,258 filesystem entries
  and was still in `package/ide/app/design/screenshots` when it was killed.
  It showed `.claude`,
  `.git`,
  `.cache` and `node_modules` skipped as ignored directories,
  while non-markdown files were still enumerated and logged.
  The main checkout also holds untracked local files,
  so its real tree is larger than the 65,113 tracked paths.
- An empty `.gitignore` in the 5,939 markdown copy gave 9.93 seconds of CPU time
  against 9.77 seconds with the original `.gitignore`.
  The size of the ignore file is not the cause.

The newest code does not change this:

- The installed binary reports version `2026-12-18`.
  The latest GitHub release is `2026-12-18`,
  commit `80470b0bec81967b1ff5cb9486cbb07b61fc38e5`.
- `main` at commit `051d1b3b95f43aa82f50362a44a7971f6bc45c9d` is 48 commits ahead according to the GitHub compare page.
- Among the loading files,
  `Marksman/Folder.fs`,
  `Marksman/GitIgnore.fs`,
  `Marksman/Conn.fs`,
  `Marksman/Workspace.fs` and `Marksman/Config.fs` are identical between the release tag and `main`;
  only `Marksman/Doc.fs` and `Marksman/Server.fs` differ.
- `main` still calls `ServerUtil.readWorkspace` in `Initialize` before returning.
  It was not built or run because `dotnet` is not installed on this machine.

## Verification

Versions under test:

- `marksman`:
  `2026-12-18`,
  installed at `~/.cache/chromapm-bin/marksman` through the repository launcher.
- `markdown-oxide`:
  0.25.12.
- `rumdl`:
  0.5.0.
- Host:
  Linux 7.4.0-6-cachyos x86_64.

A minimal initialize probe over stdio,
saved as a Python file and run with a timeout:

```python
# doc/troubleshooting/marksman-never-finishes-loading-a-repository-of-five-thousand-markdown-files.md
import json, subprocess, sys, time
root = sys.argv[1]
def frame(obj):
    body = json.dumps(obj).encode()
    return b"Content-Length: " + str(len(body)).encode() + b"\r\n\r\n" + body
p = subprocess.Popen(["marksman", "server"], stdin=subprocess.PIPE,
                     stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
start = time.monotonic()
p.stdin.write(frame({"jsonrpc": "2.0", "id": 1, "method": "initialize",
    "params": {"processId": None, "rootUri": "file://" + root,
      "workspaceFolders": [{"uri": "file://" + root, "name": "repo"}],
      "capabilities": {"workspace": {"workspaceFolders": True}}}}))
p.stdin.flush()
print(round(time.monotonic() - start, 3), p.stdout.readline())
p.kill()
```

Patterns that work cleanly:

- A small workspace of seven real repository markdown files
  with a `.git` directory answers `initialize` in 1.096 seconds
  and answers every request listed in section "Feature answers on real repository files".
- A worktree whose `.git` is a file answers `initialize` in 1.005 seconds
  and logs `Workspace folder is bogus` with `numFolders: 0`.
- `rumdl server` on the main checkout answers `initialize` in 0.199 seconds.
- `markdown-oxide` on the main checkout answered in 31.5 seconds in the owner's run
  and did not answer within 55 seconds in this run.

Patterns that fail:

- `marksman` on the main checkout as workspace folder gives no answer in 150 seconds
  (owner's run) or 140.100 seconds (this run).
- `marksman` on the copy of all 65,113 tracked paths gives no answer within 60 seconds;
  it took 83.5 seconds wall time with the 59,174 non-markdown stand-ins.
- `marksman` on the same copy with `.ignore` patterns `**/src/`,
  `**/tests/` and `**/screenshots/` still took 69.3 seconds wall time,
  over the 60 second deadline.

### Feature answers on real repository files

Each server was asked LSP requests on byte-identical copies of these repository files:
`README.md`,
`doc/philosophy/README.md`,
`doc/runbook/publish-npm-package-first-time.md`,
`package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md`,
and the targets of their links.
All files were opened with `textDocument/didOpen` before the requests.

- Relative link hover and definition:
  `doc/philosophy/README.md:9` links to `portability.md`.
  All three servers answer hover and definition.
  `marksman` returns the target document text and the definition at `doc/philosophy/portability.md:1`.
- Relative link with heading anchor:
  `doc/runbook/publish-npm-package-first-time.md:40` links to `../../README.md#initial-setup`.
  `marksman` and `rumdl` resolve the definition to `README.md:241`
  (`## Initial setup`).
  `markdown-oxide` returns an empty result list.
- References on a heading:
  at `README.md:241` (`## Initial setup`) with `includeDeclaration: true`,
  `marksman` returns four locations:
  `README.md:241`,
  the table-of-contents link at `README.md:9`,
  and the two links in `doc/runbook/publish-npm-package-first-time.md` at lines 40 and 82.
  `markdown-oxide` returns only `README.md:9`,
  missing both cross-file links.
  `rumdl` returns `null`.
  Cross-file references on a heading are the feature that `marksman` answers
  and both other servers do not.
- Reference-style link:
  `package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md:114` uses `[beam-file-transfer-measurements]`,
  defined at line 116.
  `marksman` and `markdown-oxide` return the definition line 116 for `textDocument/definition`;
  `rumdl` resolves the target file
  `package/mvm/cli/doc/what-makes-moving-files-to-and-from-a-beam-machine-faster.md:1`.
  All three answer hover:
  `marksman` returns the definition line,
  `markdown-oxide` returns a preview and backlinks,
  and `rumdl` returns the target title and excerpt.
- Intra-file heading anchor:
  `package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md:20` links to `#guest-agent`.
  All three resolve the definition to the heading at line 62.
  For references on the heading at line 62,
  `marksman` returns the link at line 20 and the heading declaration,
  `markdown-oxide` returns only the link at line 20,
  and `rumdl` returns `null`.

## Verified workarounds

### Start `rumdl server` instead of `marksman`

`rumdl` 0.5.0 is already installed and already started by the IDE for Markdown files.
It answers `initialize` on the main checkout in 0.199 seconds,
and it answers hover,
relative link definition,
heading anchor definition,
reference-style link definition and intra-file anchor definition on real files.
The smallest change at the IDE's boundary is to stop listing `marksman server`
for Markdown and let `rumdl server` serve navigation.
Tradeoffs:
`textDocument/references` on headings returns `null`,
so cross-file heading references disappear;
reference-style link definitions jump to the target file rather than the link definition line;
wiki links were not tested because the repository's real Markdown files contain none.
If `markdown-oxide` also stalls the IDE under load,
it should be dropped with `marksman`,
because its main-checkout run exceeded 55 seconds in this round
and it fails `file.md#heading` definitions.

### Upstream change to `marksman`

An upstream fix could make `Folder.loadDocs` enumerate only Markdown candidates,
skip the per-file trace logging for non-markdown entries,
and load workspace documents off the `Initialize` thread or lazily.
That changes when workspace documents become visible to requests,
so it is a design change in `marksman`,
not a configuration.
No prototype was built because the .NET SDK 10 required by `Marksman.fsproj`
is not installed (`dotnet: command not found`),
and the task forbids changing upstream code or filing upstream.

## What does not work

- Blaming one file,
  one kind of content or the link graph:
  six 990-file groups cost 2.83 to 3.40 seconds of CPU time each,
  empty contents cost 2.0 seconds of CPU time for all 5,939 files,
  and the largest file added 0.23 seconds of CPU time over the one-file baseline.
- Blaming `.gitignore` pattern matching:
  an empty `.gitignore` gave 9.93 seconds of CPU time against 9.77 seconds for the full file.
- `.marksman.toml` configuration:
  [`Marksman/Config.fs:146-172`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Config.fs#L146-L172)
  and the parser at
  [`Marksman/Config.fs:258-273`](https://github.com/artempyanykh/marksman/blob/051d1b3b95f43aa82f50362a44a7971f6bc45c9d/Marksman/Config.fs#L258-L273)
  list only code actions,
  markdown extensions,
  text sync,
  title handling,
  incremental references,
  paranoid mode and wiki completion.
  No option excludes paths or defers workspace loading.
  Setting `core.markdown.file_extensions = ["mdx"]` on the 5,939 markdown copy
  made `initialize` return in 1.55 seconds on a warm run by skipping all markdown documents,
  while every directory and file was still enumerated;
  on the main checkout this removes all Markdown features while still walking 65,113 paths.
- Pruning directories with `.ignore`:
  `**/src/`,
  `**/tests/` and `**/screenshots/` cut the 65,113-path copy from 83.5 seconds to 69.3 seconds wall time,
  still over the 60 second IDE deadline,
  and hid 7 markdown files under `src` and 1 under `tests` from `marksman`.
  `.ignore` is also read by ripgrep,
  so those paths would disappear from repository searches.
- Replacing `marksman` with `markdown-oxide` alone:
  it did not answer within 55 seconds on the main checkout in this round,
  returns an empty result for `file.md#heading` definitions,
  and misses cross-file references on headings.
- Using the worktree's 1.0 second answer as a repair:
  the worktree only enters single-file mode because its `.git` is a file,
  which loads zero workspace documents and gives no cross-file navigation.
- Raising the IDE timeout:
  the main checkout did not answer within 140 seconds,
  so a timeout under that still fails,
  and the synchronous load still runs on the language worker thread.

## Upstream filing decision

Nothing was filed or commented,
as the task requires.
The audit trail follows the six constraints without a filing.

- Is it really upstream's fault?
  Yes.
  The synchronous full-workspace enumeration and parse before `initialize` returns
  is in `marksman`'s `Server.fs` and `Folder.fs`,
  not in this repository's configuration.
- Can upstream fix it?
  Yes.
  Skipping non-markdown enumeration and deferring or parallelizing document loading
  are changes inside `Marksman/Folder.fs` and `Marksman/Server.fs`.
- Are they supporting this use case?
  The project's issue 197,
  "Slow performance with large workspaces (~3k files)",
  was closed after performance work;
  issue 301,
  "Marksman eats cpu for breakfast by just typing on a large repository on helix",
  is open.
  Neither states a workspace size limit.
- Would the repo welcome our contribution?
  No `CONTRIBUTING.md`,
  issue template or contribution ban was found in the cloned repository;
  `.github/workflows` holds only build and release workflows.
  No ban was found,
  and the tracker was not searched for AI-assistance policies.
- Will they likely fix it?
  No maintainer statement declining a fix was found;
  issue 197 records the maintainer asking for and accepting performance patches.
  This is absence of a refusal,
  not a promise.
- Have we prototyped a minimal fix compatible with their architecture?
  No.
  The .NET SDK 10 is absent (`dotnet: command not found`),
  so no build or test ran on the main branch.
  The draft in section `Upstream filing decision` is therefore marked do not file as-is.

~~~markdown
Title: LSP initialize never answers while loading a workspace with 65k files

Labels: bug

Description:
`marksman server` does not answer LSP `initialize` within 140 seconds when the
workspace folder is a checkout with 65,113 tracked files, 5,939 of them Markdown.
A workspace with the same 5,939 Markdown files alone answers in 19.6 seconds wall
and 9.8 seconds CPU; adding 59,174 empty non-Markdown files at their tracked paths
raises it to 83.5 seconds wall (10.2 s user, 2.5 s system CPU).
The worktree answers in 1.0 second only because its `.git` is a file and
`Folder.isRealWorkspaceFolder` rejects it as a workspace.

Cause:
`Initialize` calls `ServerUtil.readWorkspace` before returning
(Server.fs L528-L578).
`Folder.loadDocs` recurses with `DirectoryInfo.GetFiles()` and `GetDirectories()`
(Folder.fs L341-L401), enumerating and trace-logging every non-Markdown file,
reads and parses every Markdown file (Doc.fs L103-L112),
then builds `Map` and `Conn.mk` over every symbol and reference
(Folder.fs L475-L490, Conn.fs L769-L778).

Reproduction:
Create a workspace folder with the tracked files of a large repository or
5,939 Markdown files plus about 59,174 non-Markdown files,
send LSP `initialize` with `rootUri` and `workspaceFolders`,
and time the first response with a 150 second timeout.
The reproduction with 65,113 paths took 83.5 seconds on a busy host;
the real checkout took more than 140 seconds.

Suggested fix:
Avoid enumerating and trace-logging non-Markdown files in `loadDocs`,
for example by filtering file enumeration before building log events,
and do not block the `initialize` response on loading every workspace document.
Measure the new response time on the 65,113-path fixture before and after.
~~~

Duplicate search performed on 2027-01-02:
`gh search issues --repo artempyanykh/marksman 'slow'` returned issues 105,
80 and 197;
`gh search issues --repo artempyanykh/marksman 'performance'` returned issues 301,
197,
99,
54 and 179.
No issue with this exact `initialize` failure was found.
`gh search prs --repo artempyanykh/marksman 'performance OR loading OR initialize'` returned no pull requests.
No work-in-progress check was run beyond that search because nothing was filed.
