# Node.js 26.15.0 under its permission model clears fs.watch filenames, so Chokidar 6 misses writes to existing files

Written 2026-12-16T11:52:06-05:00 by a Pi run for the watch-restart suite.
This record is unapproved and non-final.
Checked:
Node.js 26.15.0 and Chokidar 6.0.1 source,
live probes on this machine,
and the watch-restart package tests.
Open:
upstream issue not searched or filed,
and no test outside watch-restart pins the behavior.

## Symptom

Under `NODE_OPTIONS=--permission-audit`,
`fs.watch` on a directory reports a `change` event with a `null` filename when an existing file is modified.
The kernel's inotify event carries the filename,
and Node's C++ callback nulls it.
Chokidar's native per-directory backend then re-lists the directory without re-statting files it already tracks,
so `change` never fires for a modification to an existing file.
Add and unlink still fire.
`watch-restart`'s tests reported no change event for a modified file and no restart for a byte-identical write:

```text
[error] [Watcher] [emits a `change` event when an existing file is modified] AssertionError: expected +0 to be at least 1
[error] [startWatchRestart] [no-content-changed lets byte-identical writes through] AssertionError: expected +0 to equal 1
```

## Root cause

Node enables the permission model when either `--permission` or `--permission-audit` is given:

```cpp
// src/env.cc:1110-1115
if (options_->permission || options_->permission_audit) {
  permission()->EnablePermissions();
  static const std::array args = {std::string("*")};
  if (options_->permission_audit) {
    permission()->EnableWarningOnly();
  }
```

Audit mode keeps the process running and publishes denials,
but the permission model still answers the grant check as false for a resource it was not explicitly allowed:

```cpp
// src/permission/permission.h:91-98
FORCE_INLINE bool is_granted(Environment* env,
                             PermissionScope permission,
                             std::string_view res = "") const {
  if (!enabled_) [[likely]] {
    return true;
  }
  return is_scope_granted(env, permission, res);
}
```

`FSEventWrap::OnEvent` calls that check for every event filename when the model is enabled,
and replaces a denied filename with `nullptr`:

```cpp
// src/fs_event_wrap.cc:226-238
// When the permission model is enabled, a recursive watch can report
// descendants that fall outside the granted read scope (for example a nested
// path under an exact, non-wildcard grant). Do not leak those names; report
// the event without a filename instead.
if (filename != nullptr && env->permission()->enabled()) {
  std::string full_path = wrap->watched_path_;
  full_path += kPathSeparator;
  full_path += filename;
  if (!env->permission()->is_granted(
          env, permission::PermissionScope::kFileSystemRead, full_path)) {
    filename = nullptr;
  }
}
```

Chokidar's native per-directory backend routes a nameless invalidation at the root to `readDirectory`:

```ts
// src/reconcile.ts:958-967
if (candidate === root) {
  if (!stats.isDirectory()) return;
  // A nameless invalidation of a recursive root can stand for any change in the tree.
  if (rootHelper.recursiveRoot === root) {
    await this.rescanRecursiveTree(root, helper(), baseDepth);
  } else {
    await this.readDirectory(root, false, helper(), undefined, root, baseDepth);
  }
  return;
}
```

`readDirectory` returns early for a tracked file:

```ts
// src/reconcile.ts:621-623
const shouldAdd = item === target || (!target && !previous.has(item));
if (target === undefined && !stats.isSymbolicLink() && !stats.isDirectory()) {
  if (!shouldAdd) return;
```

So the invalidation never compares the file's size or mtime with its recorded fact,
and no `change` event reaches `Watcher`.

An earlier hypothesis blamed ZFS mtime resolution or the test's clock waits.
Raw inotify through `strace` showed the kernel event carried `edit.txt`,
a private tmpfs mount under `unshare --user --map-root-user --mount` produced the same null filename,
and `env -u NODE_OPTIONS node` produced the filename.
ZFS was not the cause.

## Verification

Version under test:
Node.js `v26.15.0`,
peeled tag commit `d818f1a89471e73fe9d139b743784b7a9d24224c`.
Chokidar `6.0.1`,
peeled tag commit `21f5a565bf7311bc6b1ab094c968ebceecc6f94b`.

Source citations:
[src/env.cc:1110-1115](https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/env.cc#L1110-L1115),
[src/permission/permission.h:91-98](https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/permission/permission.h#L91-L98),
[src/fs_event_wrap.cc:226-238](https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/fs_event_wrap.cc#L226-L238),
[Chokidar src/reconcile.ts:621-623](https://github.com/paulmillr/chokidar/blob/21f5a565bf7311bc6b1ab094c968ebceecc6f94b/src/reconcile.ts#L621-L623),
and [Chokidar src/reconcile.ts:958-967](https://github.com/paulmillr/chokidar/blob/21f5a565bf7311bc6b1ab094c968ebceecc6f94b/src/reconcile.ts#L958-L967).

Harness,
run from a folder holding `edit.txt` with content `v1`:

```sh
node --input-type=module -e '
import { watch } from "node:fs";
import { writeFile } from "node:fs/promises";
const watcher = watch(process.argv[1], (event, filename) => console.log(JSON.stringify([event, filename])));
setTimeout(() => writeFile(`${process.argv[1]}/edit.txt`, "v2"), 200);
setTimeout(() => watcher.close(), 800);
' "$PWD"
```

Patterns that fail:

```sh
env -u NODE_OPTIONS node --permission-audit probe.mjs "$PWD"
NODE_OPTIONS=--permission-audit node probe.mjs "$PWD"
```

Both print `["change",null]` for the modification of `edit.txt`.

Patterns that work cleanly:

```sh
env -u NODE_OPTIONS node probe.mjs "$PWD"
```

Prints `["change","edit.txt"]`.

`node --permission-audit` with `fs.watch(dir, { recursive: true })` emitted no callback at all for the modification,
so the recursive backend does not avoid the defect.
`strace -e trace=inotify_add_watch,read` showed the kernel event reading `"\1\0\0\0\2\0\0\0\0\0\0\0\20\0\0\0edit.txt\0..."`,
which carries `IN_MODIFY` with the child name.

Package check before and after the fix:

```sh
mise run //package/watch-restart/cli:build
mise run //package/watch-restart/cli:test:unit
```

Before:
the two named tests failed.
After:
the whole package unit suite passed.

## Verified workarounds

### Poll when Node's permission model is active

`package/watch-restart/cli/src/watcher.ts` passes chokidar `backend: 'polling'` when `Object.hasOwn(process, 'permission')`
is true,
and uses `pollingInterval` when the caller passed `poll`.
Chokidar's polling backend compares file stat observations and emits `change` for the modified file.
Tradeoff:
polling walks and stats watched files at the polling interval (chokidar default 100 ms),
so CPU use is higher and a change is observed later than a native event.
The fallback is limited to processes whose Node permission model is active.
Verified by the child-process tests in `src/watcher.unit.test.ts`
and by the package suite above.

### Run Node without the permission flag

```sh
env -u NODE_OPTIONS node probe.mjs "$PWD"
```

Tradeoff:
removes every flag in `NODE_OPTIONS`,
not only `--permission-audit`,
and removes the audit itself.
It applies to one command's process tree only.

## What does not work

- ZFS mtime tuning or waiting longer:
  the event never arrives once Chokidar skips the tracked file.
- Chokidar `backend: 'native-recursive'`:
  under `--permission-audit`,
  Node's recursive watch emitted no callback for the modification.
- Chokidar native backend with `atomic`,
  `awaitWriteFinish`,
  or both:
  all three miss the modification because the trigger has no filename.
- Chokidar polling backend without the fallback:
  works,
  but leaving native events off for every process costs CPU on unaffected runs.

## Upstream filing decision

Nothing is posted,
and this run's brief forbids posting on GitHub.

1. Is it really upstream's fault?
   Node's `FSEventWrap::OnEvent` nulls filenames under audit mode even though reads are permitted,
   and Chokidar's `readDirectory` does not re-stat tracked files on a nameless invalidation.
   Both are upstream behavior;
   the first is an undocumented audit-mode side effect.
2. Can upstream fix it?
   Yes:
   Node can skip the filename check in warning-only mode,
   and Chokidar can compare recorded stats for tracked files during a nameless rescan.
3. Are they supporting this use case?
   Node documents `--permission-audit` as a mode of the permission model and documents the filename caveat,
   but not the audit-mode interaction;
   Chokidar documents native directory watching.
4. Would the repo welcome our contribution?
   Not examined;
   no upstream filing is attempted by this run.
5. Will they likely fix it?
   Not examined;
   no signal gathered.
6. Have we prototyped a minimal fix compatible with their architecture?
   A consumer-side workaround in watch-restart is verified;
   no Node or Chokidar patch was prototyped.

Draft issue,
do not file as-is:

~~~md
### Node.js 26.15.0 `fs.watch` clears filenames under `--permission-audit`

Under `NODE_OPTIONS=--permission-audit`,
`fs.watch` reports `change` with a `null` filename for a modified existing file.
The kernel inotify event carries the name (`strace` shows `edit.txt`),
and `src/fs_event_wrap.cc:230-238` nulls it through the permission check,
even though audit mode only publishes warnings (`src/env.cc:1110-1115`,
`src/permission/permission.h:91-98`).
Chokidar 6.0.1 then receives a nameless invalidation and `readDirectory`
(`src/reconcile.ts:621-623`) skips tracked files without comparing stats,
so no `change` event fires.

Reproduce in a folder containing `edit.txt` with content `v1`:

```sh
env -u NODE_OPTIONS node --permission-audit --input-type=module -e '
import { watch } from "node:fs";
import { writeFile } from "node:fs/promises";
const watcher = watch(process.argv[1], (event, filename) => console.log(JSON.stringify([event, filename])));
setTimeout(() => writeFile(`${process.argv[1]}/edit.txt`, "v2"), 200);
setTimeout(() => watcher.close(), 800);
' "$PWD"
```

Prints `["change",null]`;
the same command without `--permission-audit` prints `["change","edit.txt"]`.
Expected:
audit mode should not alter filenames because it denies nothing.
~~~
