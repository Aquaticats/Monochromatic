# Read of the documentation issues of round 055 of 098

This file reads the open `documentation` issues 4177 to 4197,
the first 20 issues of the round,
against the tree of `origin/main` at commit `79495d57c7`,
each state checked on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
no independent reviewer and no owner has checked it,
and the coordinating session reads it and commits it.
Each entry states the verdict,
the evidence in the present tree,
whether a real run met the state,
and what is lost while the issue stays open.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4177

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nano-spawn-final-newline.md:24` still reads
"`node_modules/.pnpm/nano-spawn@2.1.0/node_modules/nano-spawn/source/index.d.ts:123-126` says a final newline is"
and line 25 completes it.
In the installed nano-spawn 2.1.0 copy of `source/index.d.ts`
(the pnpm store link for `nano-spawn@2.1.0`),
line 123 closes the `durationMs` documentation and line 124 is `durationMs: number;`,
while the stripping sentence is at line 90 for stdout and line 101 for stderr.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the claim must search the type definition for the stripping sentences,
because the cited range says nothing about output.

### Issue 4178

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nano-spawn-final-newline.md:28` still cites `source/result.js:72-75`,
and its fence at lines 30 to 34 prints three lines,
`const getOutput` through `: output;`.
In the installed nano-spawn 2.1.0 `source/result.js`,
line 72 is blank and the function occupies lines 73 to 75.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The quoted function sits wholly inside the cited range and only the leading blank line is unprinted,
so no reader is misled and nothing must be searched;
the excerpt-versus-range rule alone is broken.

### Issue 4179

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nano-spawn-timeout-is-not-a-hard-deadline.md:22` still cites `readme.md:86-88` at `[nano-readme]`,
the fence at lines 24 to 28 shows the heading ending at `options.killSignal`,
while the installed nano-spawn 2.1.0 `readme.md:86` continues through `options.argv0` with seven more names,
and the fence prints the sentence of `readme.md:88` with both links reduced to code spans.
Neither the lead-in nor the fence marks the quote abridged.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record's point that `timeout`,
`signal` and `killSignal` are forwarded spawn options stands,
and the omitted names only add options,
so the fence breaks the abridged-marker rule without leading a reader to a wrong action.

### Issue 4180

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nano-spawn-timeout-is-not-a-hard-deadline.md:55` cites `source/result.js:10-21`,
and the fence at lines 58 to 71 ends with a line reading `}` at line 71.
In the installed nano-spawn 2.1.0 `source/result.js`,
the throw is line 21 and line 22,
outside the cited range,
is `};`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The extra row is the end of the same block and changes no reading of the excerpt;
only the excerpt-versus-range rule is broken.

### Issue 4182

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/napi-loader-bundled-out-of-package.md:244` still reads
"`pnpm-workspace.yaml` carries exactly one such entry,"
and line 245 names `mitata` reaching for `@mitata/counters`.
`pnpm-workspace.yaml` at `origin/main` has `packageExtensions` at line 521,
with four entries starting at lines 530,
537,
555 and 575:
`mitata` declares `optionalDependencies` at line 531
and `'@deepseek-ai/dsh-llm-pi-ai'` declares `dependencies` at line 556.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants the true count must open `pnpm-workspace.yaml` and count the entries,
because the document's count is stale;
the argument against `packageExtensions` still holds.

### Issue 4183

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/napi-loader-bundled-out-of-package.md:349` still says
"and the six that `supportedArchitectures` installs",
and lines 350 to 356 print `x64`,
`arm64`,
`current` across glibc and musl,
and `current` on darwin and linux,
the three axes of `pnpm-workspace.yaml:641-653` (cpu at 642,
libc at 646,
os at 650),
nine values from which six bindings cannot be recovered.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the 23M total cannot identify the measured arms from the parenthetical
and must derive them from `pnpm-workspace.yaml`.

### Issue 4184

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-client-shutdown-order.md:19` is `## Cause`
and line 30 is `## Fix`,
where the skill requires `## Root cause` and `## Verified workarounds`
(`.agents/skills/troubleshooting-doc/SKILL.md:98-154`).
The record has no `## What does not work` and no filing subsection,
and its `## Verification` at line 45 is the instruction "Run a real hosted GUI client,"
with no version under test,
no command and no catalogs.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants to reproduce the shutdown behavior has no version,
harness or catalog in the record
and must search the repository for a test or run to repeat.

### Issue 4185

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-client-shutdown-order.md:21` and line 32 name
`package/nested-wayland-session/cli/src/control.rs` without a line number,
and every source path in the record is likewise unlined.
`package/nested-wayland-session/cli/src/control.rs:581-585` now only delegates:
its quit arm calls `child::request_hosted_client_shutdown(state);` at line 583.
The loop,
deadline and close live in `package/nested-wayland-session/cli/src/child.rs:204-220`:
`pub fn request_hosted_client_shutdown` at line 204,
the deadline at line 211,
the warn when no toplevel is hosted at line 213,
and `toplevel.send_close();` at line 217.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the record's only source path reaches a delegate
and must search `child.rs` for the loop and deadline.

### Issue 4186

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-gui-test-footguns.md:165-167` still says
"It lists a toplevel only once its client has committed a buffer in the next release of the compositor
(the change is on the branch `worktree-agent-a763037d1a881724e`;
0.6.1 still lists it early)."
No ref carries that branch name.
`package/nested-wayland-session/cli/Cargo.toml:3` reads `version = "0.6.3"`,
`package/nested-wayland-session/cli/src/window_list.rs:230` defines `pub fn is_mapped(window: &Window) -> bool`,
and line 250 filters the listing with it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the current tree is told to wait for a release they already run
and is pointed at a branch that is not there.

### Issue 4187

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-gui-test-footguns.md:215-228` holds `## Upstream filing decision`.
Lines 217 to 218 read "`.out-of-scope/` was checked:
no matching exemption.",
lines 219 to 221 resolve the question on constraint 1 alone,
and the subsection names no file from `.out-of-scope/`,
walks none of constraints 2 to 6 and records no duplicate search,
where `.agents/skills/troubleshooting-doc/SKILL.md:156-162` asks each constraint to be walked explicitly
and line 154 names the duplicate search.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A future session auditing the decision must repeat the constraint walk and the duplicate search
that the record left out.

### Issue 4188

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-headless-gpu-choice.md:59` cites
`smithay-0.7.0/src/backend/egl/native.rs:264-271` for the surfaceless impl,
and the fence at lines 60 to 66 prints seven lines skipping a comment.
In the installed smithay 0.7.0 copy,
line 267 inside that range is
`// see: https://www.khronos.org/registry/EGL/extensions/MESA/EGL_MESA_platform_surfaceless.txt`,
and the device fence at doc lines 72 to 80 reproduces its range 236 to 243 line for line with its comment.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
One comment line inside the same block is omitted and the quoted code is otherwise faithful,
so no reader is misled and nothing must be searched;
the excerpt-versus-range rule alone is broken.

### Issue 4189

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-protocol-delivery.md:22` still says
"The inspected wayland-server 0.31.13 `src/display.rs:28` documents that applications must regularly call"
and line 23 adds "`flush_clients()` to write outgoing event buffers to sockets."
In the installed wayland-server 0.31.14 copy of `src/display.rs`,
line 28 ends the `dispatch_clients()` sentence and the `flush_clients()` sentence is at lines 30 to 32,
while the quoted declarations are at lines 58 and 63.
The pinned 0.31.13 copy is not on disk;
the issue recorded the same layout in it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who follows line 28 reads about `dispatch_clients` and must look at lines 30 to 32 for the flush requirement.

### Issue 4190

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-recording-previous-resize-step.md:164` still says
"`ui/app.slint:408` (`changed width`) reports the layout width of the source `Flickable`".
`package/ide/app/ui/app.slint:408` reads `alignment: center;` inside an unrelated `Rectangle`,
and the handler is at line 489:
`changed width => { root.viewport-changed(-self.content-y / 1px, root.text-area-width / 1px, self.height / 1px); }`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the median's source handler lands on an alignment property
and must search the file for the `changed width` handler.

### Issue 4191

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-recording-previous-resize-step.md:51` names `src/render.rs:114`
for the early return,
line 81 names `src/render.rs:80` for the clear color,
and the note at line 71 repeats the 114 pointer.
In `package/nested-wayland-session/cli/src/render.rs`,
line 80 is `/// ```ts`,
`pub const CLEAR_COLOR` is declared at line 88,
line 114 is `///`,
`pub fn redraw` is at line 119,
and the early return is at lines 127 to 128.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following either pointer lands on TSDoc lines
and must search the file for the declaration and the early return.

### Issue 4192

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-screenshot-stale-frame.md:41` carries
`// package/nested-wayland-session/cli/src/screenshot.rs:174` above a fence quoting `pub fn capture`,
while `package/nested-wayland-session/cli/src/screenshot.rs:285` declares `capture`
and line 174 of that file is a `// Why:` comment.
Doc line 107 carries `// package/nested-wayland-session/cli/src/app.rs:245` above `WinitEvent::Redraw`,
while `package/nested-wayland-session/cli/src/app.rs:415` is that arm
and line 245 is a closing-parenthesis line in the private-bus launcher code.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following either pointer comment must search the file for the quoted declaration or arm.

### Issue 4193

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/netavark-masquerade-mask-exempt-mark.md:45-46` still states as a distinguishing property
"- IPv6 loopback is unaffected:
the same probe over `::1` reports `::1`."
The printed harness builds both sockets as `AF_INET`
at line 201 (`srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)`)
and line 216 (`cli = socket.socket(socket.AF_INET, socket.SOCK_STREAM)`),
and the two catalogs at lines 229 to 250 hold only `127.0.0.1` output;
no other line of the 424-line file names `::1` or `AF_INET6`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who applies the printed harness to `::1` gets an `AF_INET` socket failure,
and no recorded run supports the IPv6 property the record lists as distinguishing.

### Issue 4194

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/neuralwatt-rejects-developer-role.md:124-130` still lists as a clean pattern
"Leaving the flag unset on a host the URL auto-detection classifies correctly"
and cites in the same bullet the generated pi-ai catalogs "pin `supportsDeveloperRole: false` explicitly"
for `nvidia.json`,
`zai.json`,
`together.json` and `deepseek.json`.
The record names no host,
command or run for the unset variant,
and the landed fix at line 141 is the `compat: { supportsDeveloperRole: false }` pin.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot tell from the record whether leaving the flag unset was ever measured
and must check the catalogs or search for an unset run.

### Issue 4195

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nextest-owning-task-scheduler-arguments.md:1` is
`# Preserving authored Nextest scheduler arguments`,
naming no tool version,
trigger or failure mode.
Its only headings are `## Observed pre-body rejection` at line 3,
`## Qualified continuation` at line 20 and `## Resolve executable paths directly` at line 37,
so none of the six required sections of `.agents/skills/troubleshooting-doc/SKILL.md:98-154` appears,
while the duplicate-argument diagnostic at lines 7 to 9,
the `mise.toml` owner at lines 11 to 13 and the parser reproduction at lines 32 to 35 stay scattered.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader arriving from the index must read the whole record to find which nextest release rejects the flag
and what reproduces it.

### Issue 4196

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/niri-mise-cargo-install.md:232-235` still gives the workaround
`rpm-ostree install --apply-live --assumeyes --idempotent niri` followed by bare `niri --version`.
The same record's Symptom recipe at lines 18 to 21 installs `cargo:niri@latest` through mise,
its failure catalog entry at lines 211 to 212 records that `niri --version` exits with the sentinel message,
and its working catalog entry at line 224 carries no output at all.
Real run:
`met by a run`.
The issue's evidence measured `command -v niri` returning a mise shim whose invocation exits with a mise error,
and `/usr/bin/niri` absent.
Lost while it stays:
`a wrong result`.
A reader who followed the symptom recipe and then runs the workaround sees a mise error
instead of the packaged niri version and cannot tell whether the overlay succeeded.

### Issue 4197

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-abort-signal-owned-observation.md:116-125` prints a fence
that jumps from `} else {` at line 119 to `signal.addEventListener('abort', listener, abortListenerOptions);`
at line 120 with no elision marker,
dropping the two assignments the next paragraph depends on;
line 127 says "Its frozen options at line 40 include `once: true`".
In the pinned Node source the issue quoted,
`abortListenerOptions ??= ObjectFreeze(...)` is on line 39
and line 40 is a TODO comment.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot see the once-only option in the fence
and must search the source for the assignment the pointer misses by one line.
