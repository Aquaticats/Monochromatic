# Pi 1.8.0 opens `--session` at a path that is not there as a new, empty session, so a start that resumes a lost session begins a new conversation with no error

Read on 2026-12-08 against the installed `@earendil-works/pi-coding-agent` 1.8.0,
which is `node_modules/@earendil-works/pi-coding-agent` under this package,
the version the workspace's lockfile pins.

## Symptom

A client starts Pi with `--session <path>` and the path holds no file.
Pi starts and answers `get_state` by giving back that same path as `sessionFile`,
with a session of its own and no message in it.
Nothing fails and nothing is printed,
and no file appears at the path yet.
A client that meant to continue an earlier conversation reads the answer as a resumed session,
and sends a prompt into a conversation that holds nothing of the one it meant to continue.

The first message Pi keeps is what creates the file,
so a path that was never there looks exactly like a session Pi has just begun.

## Root cause

`SessionManager.open` reads the file only when it is there
(`dist/core/session-manager.js:1367` and `:1371`):

```js
    static open(path, sessionDir, cwdOverride) {
        const resolvedPath = resolvePath(path);
        let header = null;
        let preloadedFileEntries;
        if (cwdOverride === undefined && existsSync(resolvedPath)) {
```

It then builds the manager with `resolvedPath` as its session file either way
(`:1386`):

```js
        return new SessionManager(cwd, sessionDir, resolvedPath, true, undefined, preloadedFileEntries);
```

With nothing to load,
the constructor takes the branch a fresh session takes and then puts the explicit path back
(`:708-710`):

```js
            const explicitPath = this.sessionFile;
            this.newSession();
            this.sessionFile = explicitPath; // preserve explicit path from --session flag
```

`newSession` makes a session identifier of its own (`:713-737`),
so the manager holds a new session whose file is the missing path,
and `_persist` writes nothing until a user or assistant message exists
(`:820-830`):

```js
    _hasConversation() {
        return this.fileEntries.some((e) => e.type === "message" && (e.message.role === "user" || e.message.role === "assistant"));
    }
    _persist(entry) {
        if (!this.persist || !this.sessionFile)
            return;
        if (!this.flushed) {
            if (!this._hasConversation())
                return;
            mkdirSync(dirname(this.sessionFile), { recursive: true });
            const fd = openSync(this.sessionFile, "wx");
```

`get_state` answers what the manager holds,
so the answer's `sessionFile` is the missing path and its `messageCount` is zero
(`dist/modes/rpc/rpc-mode.js:365-378`).

A working directory that is gone is the one thing Pi does refuse,
and it is a different state.
A session file whose own `cwd` no longer exists ends Pi with status 1,
and the words it prints are these:

```text
Stored session working directory does not exist: <path>
```

`dist/core/session-cwd.js:19` builds that sentence,
and `main.js:611-629` is where it ends the process.

## Verification

The harness is one `get_state` asked of the installed `cli.js` in RPC mode,
with the session path it is given.
It was run on 2026-12-08 once for each of the two arms,
and both arms' answers are quoted here,
so a reader needs nothing of the machine that ran them.

The arm that fails is the one whose path holds no file:

```sh
# in this package, with a home of its own so no configuration of the machine is read
printf '%s\n' '{"type":"get_state","id":"probe-1"}' | env -i \
  PATH=<the toolchain's bin>:/usr/bin:/bin \
  HOME=<a folder of the probe> \
  <node> node_modules/@earendil-works/pi-coding-agent/dist/cli.js --mode rpc \
  --session <a folder of the probe>/a-session-that-is-not-there.jsonl
```

It answered `"success":true` with
`"sessionFile":"<a folder of the probe>/a-session-that-is-not-there.jsonl"` and `"messageCount":0`.
Its standard error held only `Warning: No models available`,
and no file was made at that path.

The control is the same command whose path holds a session of one user message.
It answers `"messageCount":1`,
so the ask is able to show the difference between the two states.

## Verified workaround

This package refuses to hand Pi a path it cannot show is an ordinary file.
`sessionFileOfRun` (`src/session-file-of-a-run.ts`) reads the session file an earlier run named,
and `stat`s it before a start goes on.
So a start whose session file is gone ends in one sentence naming the run and the path it looked for,
with exit status 1 and no request.

A session whose worktree is gone can go on in another folder:
make a copy of the session file in which the `cwd` of the first line names the folder that is there,
and pass the copy with `--session`.
The commit service removes the worktree of a merged branch,
so this is the usual state when a round is sent back to its author after the merge.
Done on 2026-12-23 with a session of 858 lines:

```sh
# run from anywhere; the first line of the file is the only one that is changed
sed '1s#<the folder that is gone>#<the folder that is there>#' <session file> > <copy>
```

What it gives up:
older messages in the session still speak of the old folder,
so the new prompt has to name the new one.

A path that exists and holds a file Pi cannot read is refused later by Pi's own exit.
This check proves only that an ordinary file is there.
A session file removed between this check and Pi's start is still opened as a new session,
and no check on this side can close that window.

## What does not work

- Passing the path anyway and reading `get_state` afterwards to see whether the session was there.
  The answer names the path whether the file existed or not,
  and its `messageCount` is no test either,
  because a session file that is there may legitimately hold no message.
- Relying on Pi's exit status,
  which is zero in the state this page is about.
- Trusting the session header instead of the file's presence.
  A file that is not there has no header to read,
  which is what makes the state silent.

## Upstream filing decision

Nothing is filed.
The six constraints are walked one by one:

1. Whether it is upstream's fault.
   It is a design choice of Pi's,
   taken in the open in `open` and `newSession`,
   and not a defect.
   This page records the behaviour so a client can refuse the state.
2. Whether upstream could change it.
   It could,
   and the choice is deliberate:
   a client naming a path that is not there is a client starting a session at that path.
3. Whether upstream supports this use case.
   The installed docs describe `--session` as the word that resumes a session,
   and say nothing about a path that is not there.
4. Whether the repository would welcome a contribution.
   Not read,
   because nothing is filed.
5. Whether upstream would likely fix it.
   No signal either way was searched for beyond the duplicate search below.
6. Whether a minimal fix was prototyped.
   None,
   because nothing is filed.

The duplicate search ran on 2026-12-08 with `gh search issues` and `gh search prs` against `earendil-works/pi`.
`session file does not exist new session` and `resume session missing file` each answered no result,
and the positive control `session` answered five issues,
so the search ran and found no report of this state.

No risk reaches the poster,
because nothing is posted.

This record is unapproved and non-final.
It holds what was read and run,
and the owner declares the work complete.
