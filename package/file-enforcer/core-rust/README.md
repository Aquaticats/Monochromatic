# monochromatic-file-enforcer

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The rule engine behind the `file-enforcer` command.
It reads `file-enforcer.config.jsonc`,
plans every rule against a virtual view of the worktree,
validates the whole run,
revalidates the files it read,
and publishes generated files one by one.
A per-worktree server serializes every write over an owner-only Unix socket.
The command line lives in [`package/file-enforcer/cli`](../cli/README.md);
this crate has no command-line parsing so that other tools (meow) can link it.
The accepted design is [`doc/decision/file-enforcer-rust-rewrite.md`](../../../doc/decision/file-enforcer-rust-rewrite.md).

## How a run works

1. The config is parsed with `monochromatic-jsonc-edit` (`parse_jsonc_with_spans`),
   converted to plain JSON (duplicate keys and unpaired surrogates are rejected),
   and decoded by hand into `Config`.
   Every problem is reported as `file:line:col: /json/pointer: message`,
   with the position of the offending value
   (or of the key,
   for an unknown key);
   a syntax error has no pointer and reads `file:line:col: message`.
2. `RuleRegistry::build` turns each entry into a `Rule`.
3. `plan_run` runs the rules in config order against a `View`:
   the real files plus what earlier rules planned.
   Rule failures,
   two writers of one path that do not compose,
   and a rule reading a later rule's output are all collected,
   and a failing run writes nothing.
4. `compute_drift` compares the plan with the real files.
   `select_drifts` (`output_scope.rs`) then keeps the part the request's `OutputScope` names
   (`All` by default,
   `Committed`,
   or `Local`;
   see "Committed and local outputs").
   `check` reports what is left,
   `write` publishes it,
   `check --expected-dir` renders it as paired trees for `diff -ru`.
5. For `write`,
   every real path the plan read is re-observed;
   if any changed,
   the plan is discarded and redone
   (three tries).
   Writers that do not use the server can still race this check;
   that is documented,
   not denied.
6. `publish` replaces each file atomically:
   write a hidden sibling named `.<name>.fe-staging-<pid>` with its final mode,
   `fsync`,
   rename.
   Before writing it removes only abandoned staging files named for the drifted targets it is about to publish,
   never any other hidden file.
   Atomicity is per file;
   a partial run reconverges on the next run.
   Symlinks are never followed,
   and every ancestor is rechecked with `lstat` at mutation time.

Exit codes:
0 clean,
1 drift (within the selected output scope) or rule failure,
2 bad config or command line.
Every line written is one JSON object:
`schemaVersion`,
`sequence`,
`type`,
`code`,
`message`,
optional `hint`,
then extra members such as `path` and `rule`.

## Committed and local outputs

`RunRequest::outputs` (an `OutputScope`) limits a `write` or `check` to the outputs that the repository's `.gitignore`
files do not match (`Committed`) or do match (`Local`).
The server takes it as the optional `outputs` member of a `run` request (`all`,
`committed`,
`local`;
absent means `all`,
an unknown word is an error response,
and the per-user server refuses anything but `all`,
because a home directory has no ignore policy).

- Derived,
  not declared.
  `output_scope.rs` evaluates git's rules with the `ignore` crate's single-file matcher
  (`ignore::gitignore::Gitignore`,
  a dependency already in `rust-catalog.toml`):
  for each drifted path it walks the path components from the root,
  asks the `.gitignore` files of the enclosing directories deepest first,
  and stops at the first ignored component,
  since a negation cannot reopen a path below an ignored directory.
  A per-rule config field was rejected:
  it would repeat the ignore file,
  could not split a rule with outputs on both sides,
  and would change the config schema the retired TypeScript tool still reads.
- No `git` process,
  no `.git` directory and no index.
  `.git/info/exclude` and the global excludes file are not consulted,
  so every clone and CI classify alike.
  A tracked file that a pattern matches counts as local.
- The ignore files are read through the `View`,
  after the drift is computed and before `write` revalidates,
  so a changed ignore file replans the run and `watch` watches it.
  `explain` and `outputs` ignore the scope.
- The filter acts on drift only.
  Planning,
  rule failures and warnings are unaffected;
  the drift events,
  the `--expected-dir` trees,
  what `write` publishes and the exit code use only the selected drift.
  A `.gitignore` line the matcher cannot compile fails a scoped run with `gitignore-invalid`.
- The final `result` event of a scoped run carries `outputs` and names the side in its message;
  the default scope prints exactly the documented lines.

## The rule-kind interface

Other crates (the dependency-catalog library,
the in-repo browserslist crate,
the JetBrains XML crate) plug in by implementing two traits and registering a builder.
The engine never names them.

```text
// package/file-enforcer/core-rust/src/rule.rs
pub trait Rule: Send + Sync {
    fn id(&self) -> &str;
    fn kind(&self) -> &str;
    fn composes(&self) -> bool { false }
    fn plan(&self, view: &mut View) -> Result<RulePlan, Diagnostic>;
}
pub trait RuleBuilder: Send + Sync {
    fn build(&self, config: &RuleConfig) -> Result<Box<dyn Rule>, Diagnostic>;
}
// Register over the placeholder; the CLI and the server take a `RuleRegistry` by value.
registry.register("browserslist", Box::new(MyBuilder));
```

- `plan` reads only through the `View`:
  `read_text`,
  `read_bytes`,
  `mode_of`,
  `list`,
  and `expand_glob` from `view_glob`.
  Reads of planned paths see earlier rules' output.
  Every read is recorded,
  which is what revalidation,
  `watch` and `explain` use,
  so a rule cannot hide an input and does not declare its inputs.
- `plan` returns `RulePlan { changes, outputs, warnings, errors }`.
  `outputs` names every path the rule owns,
  whether or not a change was planned,
  so `outputs` lists conforming and missing files.
  The rule's `whole_file` method says whether it writes the whole content of those paths.
  `Change` is `Write { path, content, mode }` (a `mode` of `None` keeps an existing file's mode),
  `Remove { path }`,
  `SetMode { path, mode }` or `RemoveDirectory { path }`.
  Paths are repo-relative with `/` separators and no `.` or `..` segments.
- `composes` is `true` for a rule that transforms a file other rules also transform,
  reading it through the view and writing the changed text (the `toml-keys` and `rust-catalog` kinds).
  Two rules writing one path fail the run unless both compose.
  A rule that reads a path must come after every rule that writes it,
  unless it writes that path itself
  or both rules compose
  (a composing reader that plans no change to a file still precedes a composing rule that does).
- Return `Err(Diagnostic)` for a failure that stops the run (exit 1).
  Put non-fatal notices in `warnings`;
  they are printed as `warning` events and are not drift.
- The config entry is a variant of `RuleConfig` (in `config_types.rs`) decoded and schema-checked by this crate,
  so a new field means editing `config_types.rs`,
  `config_decode_rules.rs`,
  the corpus in `fixtures/config-corpus.jsonc`,
  and rewriting the committed schema (`pants --no-pantsd export-codegen //package/file-enforcer/core-rust:schema.write`).

### Kinds that other crates implement

Until a builder is registered,
the default registry installs `NotWiredBuilder`,
whose rule plans no changes and emits a `kind-not-wired` warning naming the rule and the library to link.
That is deliberately a warning with exit code 0:
the run stays usable,
and the warning says the rule's outputs are neither written nor checked.

- `rust-catalog` (dependency-catalog library):
  fields `catalog` (the `rust-catalog.toml` path) and `manifests` (globs).
  It must compose,
  read each `Cargo.toml` through the view after the `toml-keys` rules,
  and plan both the catalog and every `[workspace.dependencies]` change in one pass so a failure writes nothing.
- `browserslist` (browserslist crate):
  fields `source` (`.browserslistrc`),
  `output`
  (`.browserslistrc.resolved.local.json`),
  `lock` (`browserslist-data.lock.json`,
  the repository-root data lock) and optional `environment`.
  It owns its output outright (`composes` stays `false`) and must write the JSON array the rolldown consumer reads.
- `jetbrains-harper` (XML edit crate),
  only in the per-user config:
  fields `productPrefixes`,
  `disabledLinters`,
  `excludePatterns` and `scopedServers`.
  The view's root is the home directory in that config,
  so the rule plans paths such as `.config/JetBrains/...`.

## Built-in kinds

- `concat`:
  one file from `{"file": ...}`,
  `{"var": ...}`,
  `{"concat": [...]}` and literal parts,
  with an optional mode.
- `mode-only`:
  sets a mode on a file that exists and never creates it.
- `package-licenses`:
  writes or checks the license texts each package's `LICENSES` directory needs according to the manifest's license
  expression and prunes only the texts the rule owns.
  An id under `texts` names one repository-wide source file,
  a repo-relative path inside the worktree,
  which is copied into every package that needs it.
  An id under `packageTexts` names a path inside each package directory,
  a template whose `{{copyright}}` placeholder is replaced,
  and a table from each package directory to that package's copyright line:
  the rule renders the text per package,
  so an MIT text names the upstream author of the crate that package forked,
  and a wrong text is drift that `check` reports.
  The copyright table owns only the package directories it names:
  a text naming another author,
  such as a package directory absent from `copyrights`,
  stays byte for byte,
  and only an owned text is removed when the expression drops the id.
  A package that needs the id and has neither a copyright line nor a text of its own fails the run with
  `license-text-missing`,
  a missing template fails with `input-missing`,
  and a template without the placeholder fails with `license-template-placeholder`.
  A requirement with `operand` names one whole SPDX id of the expression,
  so `AGPL-3.0-or-later` never pulls the `GPL-3.0-or-later` text;
  the legacy `contains` field keeps the substring match the configuration on `main` uses.
  A manifest without a license expression is not managed.
- `mirror`:
  makes a directory an exact copy of another and owns the target outright.
  Source symlinks and special files are rejected;
  target links are removed as links,
  and a target link at a path the source holds as a file is replaced by that file.
- `toml-keys`:
  guarded key assignments and append-if-absent blocks in `Cargo.toml`,
  through `toml_edit`,
  so comments,
  order and unowned keys survive and a conforming file is not rewritten.
  An edit whose `path` is empty is refused at config decode with that path's pointer,
  rather than silently setting nothing.
  A path whose last key already holds a table,
  an array of tables or an inline table is a `toml-key-shape` finding naming the file,
  the key and what stands there:
  `check` fails and `write` writes nothing into that file,
  with the hint to name the keys inside the table in the configuration or take the key out.
  A block whose text is not valid TOML fails the run with `manifest-invalid` and writes nothing.
- `json-keys`:
  guarded member assignments in JSON manifests,
  through the bytes of the one member an edit owns,
  so member order,
  indentation and unowned members survive and a conforming file is not rewritten.
  An edit whose `path` is empty is refused at config decode with that path's pointer,
  rather than silently setting nothing.
  A member the manifest does not have is added as the last member of the object its path addresses;
  the added line takes the file's own line ending (CRLF when the file holds one) and the indentation unit of
  its first indented line,
  so a CRLF or tab-indented manifest keeps its layout.
  A member whose parent the manifest does not have is left alone.
  A parent that is there and is not an object (a `repository` written as a string,
  `null` or an array) is a `manifest-shape` finding that names the file and the value it holds:
  `check` fails and no other member of that manifest is added,
  because the rule would otherwise append a `homepage` beside a repository it never made current
  (issue 1124).
  A repeated key answers as its last occurrence for every path below it,
  so an edit never lands in a copy an earlier duplicate shadows.
  A manifest the rule cannot read or parse is a finding of its own
  (`manifest-invalid`,
  `file-too-large`,
  `not-utf8`,
  `io-failure`),
  naming the file,
  and the run keeps planning the other manifests and the other rules;
  a run with any finding publishes nothing.
  The `manifest-invalid` message says what the parser accepts:
  `//` and `/* */` comments,
  trailing commas,
  and one UTF-8 byte-order mark at the start of the file,
  which the rule keeps outside the parsed text and puts back before a write.
  A manifest over 64 KiB is refused by name rather than read:
  the largest of this repository's 245 matched manifests on 2026-11-26 is 4324 bytes,
  and the rule parses a manifest once per edit.
- `publish-exports`:
  keeps each published package manifest's `publishConfig.exports` equal to its `exports` map without
  the `./ts` and `./ts/*` source subpaths,
  so a published package offers only its built artifact (`doc/decision/npm-publishing.md`).
  A package whose `private` member is `true`,
  a manifest without a `./ts` export,
  and one that already carries the wanted value are left untouched;
  a `publishConfig` that is not an object is a `manifest-shape` finding.
- `directory-path-list`:
  a JSON array listing the existing non-empty directories matching the globs,
  one path per line in sorted order.
  Each path is quoted as a JSON string,
  with quotes,
  backslashes and control characters escaped.
- `shell-path`:
  writes two files an interactive shell loads to place the checkout's tool directories on `PATH`.
  `declaration` names the launcher's `repository-declaration.json`,
  whose `pathEntries` are the fixed folders,
  read through the view so the declaration has one owner and watch follows it.
  `directories` names package bin globs such as `package/*/*/node_modules/.bin`,
  and `bashOutput` and `fishOutput` name the two repo-relative output files.
  Every declaration entry is listed first in declared order,
  then each package bin folder derived from the committed `package.json` of every package folder matching a glob,
  sorted as `directory-path-list` sorts its own,
  whether or not pnpm created that folder.
  Every entry is repo-relative and quoted for its shell at the point it is written;
  each generated file finds the checkout root from its own location when sourced,
  so both files have the same content in every checkout of one commit.
  Bash puts each existing folder on `PATH` once with a `[ -d ]` test and a `case ":$PATH:" in` guard,
  then exports `PATH`;
  fish uses `fish_add_path`,
  which skips missing folders.
  The optional `shellPathPrepend` array in the declaration names `pathEntries` that stand ahead of the inherited `PATH` in agent shells only
  (marked by `CLAUDECODE`,
  `CLAUDE_CODE_ENTRYPOINT`,
  `MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`,
  `PI_CODING_AGENT` or `CODEX_THREAD_ID`),
  each once (Bash filters an existing copy from the rest of `PATH`;
  fish uses `--move --prepend`);
  in a person's shell they stand behind the inherited `PATH` with the remaining declaration entries and package bin folders.
  The generated code holds no regular expression and calls no other program.
  A directory whose name holds `:` or a line break is refused with `path-entry-unrepresentable` naming it;
  a missing or malformed declaration fails with `input-missing` or `declaration-invalid`.
- `split-lines`:
  splits one UTF-8 text file on line boundaries (preferring blank-line breaks outside fenced code blocks)
  into byte-bounded files `<directory>/<prefix><number><suffix>` whose total size including an optional `header`
  (binding `part` and `total`) stays within `maxBytes`.
  When `skipBytes` is set,
  the rule starts at the paragraph boundary containing the `skipBytes` line cut
  (or writes zero files when the source fits within `skipBytes`),
  and prunes only stale files matching `<prefix><digits><suffix>` under `directory`.

## The server

`serve` binds `<runtime dir>/<16 hex digits of sha256(worktree root)>.sock` with mode 0600 inside a 0700 directory.
The runtime directory is `$XDG_RUNTIME_DIR/file-enforcer` when that directory is owned by the user with no group or
other access,
else `<cache dir>/file-enforcer/run`,
created 0700 and verified.
A socket path over 100 bytes fails with `socket-path-too-long`.

- Election:
  a client that finds no server takes `<key>.lock` (`File::try_lock`);
  only the holder probes the socket,
  removes it when the probe is refused (verified stale),
  and spawns the server detached (`setsid`,
  null standard streams).
  Others wait and reconnect.
- Handshake:
  the first request is `handshake` with the protocol version,
  the build identity (version,
  size and mtime of the executable) and the worktree identity (canonical path,
  device,
  inode).
  A mismatch gets error `-32001` and the server drains and exits;
  the client waits for the socket to disappear and starts a new one.
- Requests are JSON-RPC 2.0 lines.
  `run` takes `mode` (`write`,
  `check`,
  `explain`,
  `outputs`),
  `configPath`,
  and `expectedDir` or `path`;
  an `explain` run requires a string `path`,
  and a request without one is refused with an error line before any run starts.
  events stream back as `event` notifications,
  then the response carries `exitCode`.
  A connection lost before the response is reported and never replayed.
  `watch` streams events until the client leaves;
  it always covers all outputs,
  so a watch request carrying an `outputs` member is refused with `-32002` like any bad request;
  `shutdown` stops the server.
- All runs execute one at a time under one lock.
- The server exits after its idle time with no connection,
  when its worktree root disappears or is replaced (its identity is checked once a second,
  not on every wake of the accept loop),
  and after a handshake mismatch.
- `watch` watches every path the last run read (files,
  listed directories,
  absent paths through their nearest existing ancestor,
  the config),
  re-checks when something changes,
  warns with `generated-file-edited` when a drifted file was itself among the changed paths
  and no longer holds the state this watch last wrote there,
  and then writes.
  After it reverts such a hand edit on Linux,
  a notification titled `file-enforcer: write protected` tells the desktop which file was put back,
  at normal urgency,
  so the desktop takes it away by itself.
  It is posted with [`monochromatic-desktop-notification`](../../desktop-notification/core-rust/README.md)
  on the channel `monochromatic-generated-file-put-back`,
  which System Settings lists as "Generated file put back",
  so a person can set it apart from other notifications;
  it pops up,
  and Plasma keeps it in its history.
  One that could not be shown is reported as a `notification-not-shown` warning naming the file and the reason,
  and never fails the watch run.
  That crate is not on crates.io,
  so while this crate names it,
  alphas go to GitHub releases only
  ([the owner's answer](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md)).
  Read access events are ignored,
  because the run reads files;
  a close after writing settles a whole source,
  and an open write waits for its close.

## Running watch all day

A trial of the night from 2026-12-16T19:04:00-05:00 to 2026-12-17T08:31:00-05:00
ran `watch` on the main copy for 13.5 hours.
Thirteen hand edits of a generated file were each undone with one notification,
every source change arrived,
and no false report was seen.
Most answers took 2 to 8 s;
six of 39 answers took longer (15.8,
19.4,
45.9,
51.3 and 58.0 s,
and one took more than 60 s and counted as a fault).
The slow answers came in minutes with many agents starting and a busy disk.

A second trial,
from 2026-12-18T14:30:09-05:00 to 2026-12-19T08:31:32-05:00,
ran `watch` of 0.1.4-alpha.7 for 18 hours over a worktree that took `main`'s newest commit every five minutes:
209 rounds,
143 of them bringing new commits,
and none left a changed file or a notification.
Every hour it met four cases,
18 times each,
and got every one right:
a hand edit of a generated file was undone in 1.56 to 3.31 s with one notification;
a source change was followed in 2.11 to 3.17 s with none;
a source held half-written with its write open left the copy as it was until the close,
then was followed in 1.46 to 2.22 s;
and a source holding a Git conflict marker block left the copy as it was until the markers went.
Those last two are the defects the first trial showed.
The 4,084 kB resident memory peak measured only the `file-enforcer watch` parent process,
not the `file-enforcer serve` child it starts;
the whole cgroup's measurement is in `package/file-enforcer/cli/README.md`,
section "Running watch at login".
The trial reported 1.41 s of user and 0.79 s of system processor time over the night.
The owner chose on 2026-12-19 to start `file-enforcer watch` over the main checkout as a systemd user
service at login,
with the session-start hook and the push checks' file check as backstops
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "file-enforcer's watch at login").
The command line installs it and records its limits,
stop and removal in
`package/file-enforcer/cli/README.md`,
section "Running watch at login".

### Whole sources and waiting

`watch` tells a whole source from a half-written one by the file-system events it observed,
not by a quiet period.
An open write (`Modify(Data)` or a created regular file) waits for the descriptor to close
after writing (`Close(Write)`);
a rename into place and a removal are whole at once;
a write that closes with no bytes is a whole empty source and is copied as empty.
On this machine Vim,
Neovim,
Helix,
KWrite and rustfmt wrote their target in place with a truncate,
a write and a close;
`sed -i` and this tool's own publish wrote beside the target and renamed into place;
Git 2.56.1 at a checkout or a merge unlinked the old file and created the new one with a write and close.
While a write is open the cycle waits and emits `waiting` events with code `source-unsettled`
and a `path` field naming the file.
The open write stays pending through a wakeup,
a newly armed watch and a watched folder removed,
created or renamed;
only a lost-event flag drops it,
because its close may have been lost.
A pending path whose watched directory was replaced is dropped,
and so is one that no longer exists.
Only an open write to the config,
a file the last run read or an entry under a listed directory holds the cycle;
a dot-file swap or a backup ending in `~` does not.
A source whose text holds a complete Git conflict marker block
(the seven-character `<`,
`=` and `>` marker lines in order,
with an optional diff3 `|||||||` base line) is unsettled too:
`watch` leaves every generated file as it was,
emits `source-unsettled` naming each such source,
and writes the resolved copy on the cycle after the markers are removed and saved.
A source document that quotes such a marker block waits the same way until it changes.

### Configuration going and coming back

`watch` started where no `file-enforcer.config.jsonc` is found above the directory exits 2 before a server starts,
with error code `config-missing`.
With `--config` naming a path whose file is absent,
or when a running watch's config disappears,
becomes unreadable or becomes invalid,
the running watch stays alive,
reports `config-unreadable` or `config-syntax`,
leaves generated files untouched and keeps watching the config's directory.
When the config comes back fixed the change is noticed and the next cycle uses it;
a source change after the restore updates the copies again.
The server's idle exit is 120 s by default (`FILE_ENFORCER_IDLE_SECONDS`) after the last client leaves;
a live `watch` keeps its connection open,
so the server stays up with it.

### A merge

During a clean merge or checkout Git's unlink,
create,
write and close are seen as one closed whole file,
so copies and mirrors follow the merged sources;
a changed committed generated file is written in the working tree and not committed.
During a conflicted merge the conflicted source is written whole but holds conflict markers,
so `watch` writes nothing in that cycle,
leaves every generated file at its previous bytes,
and emits `waiting`/`source-unsettled` naming the conflicted source;
after the conflict is resolved and saved without markers the next cycle writes the resolved copies.
The markers check reads no Git index or state:
it is the marker block in the source text that is observed.

### The watch's own write

A round can hold both the watch's own write of a generated file and a change of its source:
the write puts the generated path in the changed set,
and the source change makes the file drift.
The watch remembers the content digest and mode its last successful write left at each changed path,
and does not report `generated-file-edited` when the path on disk still holds that state.
A hand edit right after the watch's write leaves another state and is reported and reverted;
a hand edit beside a source change in one round is reported too.
The comparison is by content and mode,
not by a time window.

### A round after one change

A watch connection keeps a cache between rounds;
while a watch is attached,
a client `check`,
`write`,
`explain` or `outputs` request shares that cache under the run lock,
so a no-op write validates stamps instead of replanning every rule.
In the repository's main checkout on 2026-12-21,
with the watch attached,
a no-op `file-enforcer write --outputs local` took 0.050 to 0.153 s over five rounds with `0.1.4-alpha.11`,
against 1.680 to 2.207 s over three rounds with `0.1.4-alpha.10`,
while a `file-enforcer --version` control took 0.002 to 0.006 s.
With no watch attached,
a request builds no cache between requests,
but one view answers repeated reads and listings of the same path with the first snapshot it took,
so each input is read and each directory listed once per run.
The cache holds per-path copies of real files and directory listings,
and the rule plans that used them.
A kept copy still holds only while its metadata stamp matches the stamp recorded when it was read:
device,
inode,
raw mode,
size,
modification time and change time,
with nanoseconds.
A read is cached only when the opened handle's metadata before and after the read are equal;
a directory listing is cached only when its metadata before and after the listing are equal.
Every cached rule is replayed only while each real file and directory stamp it recorded,
each overlay value's digest and mode,
and each overlay listing digest still matches;
otherwise the rule plans again.
Drift compares a planned output against the cached digest and mode without reading unchanged bytes,
and `write` revalidates every recorded stamp before publishing,
so a watch round never publishes from a stale copy.

A changed metadata stamp invalidates its copy and rule dependency.
A path named by a watch event also drops its cached copy,
its own listing and its parent directory listing,
because a same-size write inside the filesystem's timestamp tick can keep the same stamp.
The notify queue overflow flag (`Flag::Rescan`,
`Event::need_rescan`)
clears the whole cache and forgets every watch registration,
because a lost event may have hidden a folder replacement;
the next sync re-registers the watches.
A watched directory that is removed,
created or renamed clears the whole cache and forgets only that directory's registration,
leaving every other watch armed so a close event beside it is not lost;
the next sync re-registers that directory;
a registration whose folder is already gone stays until its event is read,
so the sync cannot hide the rename from that rescan.
A wall-clock jump of more than 5 s against monotonic time,
which means the machine slept or the clock stepped,
clears the whole cache and keeps every registration armed.
A full round then reads everything again,
unless an open write is still pending,
which holds it back like any other cycle.

### Cost at rest

Measured on 2026-12-16 with the release binary (`file-enforcer 0.1.4-alpha.3`) in a disposable fixture:
one config,
six source files and three generated files in one directory (one inotify watch),
after the initial write and one second of settle,
over 60 s with no changes.
The watch client held about 4.2 MiB RSS,
used no measurable CPU (0 ticks,
0.0% of one core),
and made about 2 voluntary context switches per second for its 500 ms keepalive.
The server held about 4.5 MiB RSS,
used 0.16 s of CPU (0.27% of one core),
made about 49 voluntary context switches per second for its 20 ms accept-loop sleep,
and had 11 open descriptors and one inotify watch.
Both processes exit after the watch client ends and the server's idle time passes.
These figures are for that fixture and one watched directory;
each watched directory adds an inotify watch and its own kernel events.

Measured again on 2026-12-17 with the release binary (`file-enforcer 0.1.4-alpha.5`)
on the repository fixture under host load average 74 to 82:
with the server running and no client for 3 s,
the server used 0.00 to 0.01 s of CPU and read 0 bytes,
holding about 4 MiB RSS.
One `check` through that server still read 25,294,759 bytes of characters in 3,901 to 3,902 read calls,
used 0.81 to 1.00 s of CPU,
held 18 to 20 MiB RSS,
and answered in 0.9 to 2.0 s.
That measurement predates cache sharing:
a `check` or `write` with no watch attached now reads each directory and file once per run,
and one with a watch attached validates the watch's cached stamps instead of reading the whole tree again.

## Tests

```sh
pants --no-pantsd export-codegen //package/file-enforcer/core-rust:test
pants --no-pantsd export-codegen //package/file-enforcer/core-rust:lint.types
```

`src/schema_tests.rs` holds the golden test (the committed `file-enforcer.schema.json` equals the derived schema) and the
corpus check:
every sample in `fixtures/config-corpus.jsonc` is decoded by hand and validated by `jsonschema`,
and the test names every disagreement.
`decoderStricter` samples list what JSON Schema cannot express,
each with its reason.
The server tests use sockets under a short directory,
never `$XDG_RUNTIME_DIR`.

## Known limits

- A directory entry whose name is not valid UTF-8 cannot be named in a plan:
  listing its directory fails with `name-not-utf8` naming the directory and the entry's bytes,
  instead of skipping the entry.
- Columns count Unicode scalar values and only LF ends a line,
  the rule `monochromatic-jsonc-edit` documents for its spans.
- `check` of `directory-path-list` depends on installed `node_modules`,
  as the accepted design says;
  `shell-path` derives its package bin folders from committed `package.json` manifests instead.
- The `JsonSchema` derive and `serde_json::json!` trip the repository's `disallowed_methods` lint;
  see
  [`doc/troubleshooting/schemars-derive-trips-disallowed-methods.md`](../../../doc/troubleshooting/schemars-derive-trips-disallowed-methods.md).
- `json-keys` adds a member on a line of its own,
  so a member written on the same line as its object's last member (an inline or minified manifest) gains one
  line break:
  the added member takes the object's indentation plus one unit,
  or two spaces when no line of the file is indented.
- `json-keys` adds the member after the last one,
  so a comment between that member's value and the closing brace moves to the added member's line.
  The owned manifests are strict JSON,
  which carries no comments.
- `json-keys` inserts a member before a closing brace that has a space in front of it (`{ }` gains `{ ` plus a
  new line),
  because every byte outside an owned member is kept as it is.
- `json-keys` parses a manifest once per edit,
  so a manifest at the 64 KiB bound costs that many parses of its own size.
