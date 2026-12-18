# cargo-shadow 0.1.5-alpha.30 on Ubuntu 26.04: old systemd-run refuses RuntimeMaxSec=, dash rejects descriptor 200

Unapproved and non-final.
Written 2026-12-18T14:39:04-05:00 by a Pi writer run for issue 6875,
from the records of issue 6849 and the matched check of 2026-12-13.
Checked:
systemd v259 and v243 source,
the dash 0.5.12-12 parser,
the Ubuntu 26.04 captures,
and the marker line in a local Debian container.
Open:
no pre-244 manager or mixed-version host was run by this writing run,
and nothing was filed upstream.

## Symptom

On a host whose `systemd-run` or user manager is older than systemd 244,
`cargo-shadow` starts a bounded call in a scope with `--property=RuntimeMaxSec=...`.
The scope start is refused,
and the run takes its process-group fallback.
The warning the released `0.1.5-alpha.46` printed began with
`cargo-shadow: no delegated control group (systemd-run refused the scope deadline before the command started.`,
quoted `Unknown assignment: RuntimeMaxSec=1810s`,
and named `cargo-shadow acknowledge` as the way a later recovery is cleared.
The command still ran once,
the offline check updated the lock once,
and the run exited 0.
A process that leaves that process group cannot be stopped or found.

The current source,
after commit `102bb50bcd`,
formats a confirmed refusal as one line built from
`package/cargo-shadow/cli/src/bounded_run_fallback.rs:257-263`,
`package/cargo-shadow/cli/src/bounded_run_deadline_refusal.rs:217-219`,
and `package/cargo-shadow/cli/src/bounded_run_containment.rs:376-380`:

```text
# current source format for a confirmed DidNotRun start on a refused deadline
cargo-shadow: no delegated control group (systemd-run refused the scope deadline before the command started. Scopes support RuntimeMaxSec= from systemd 244 (systemd.scope(5)). The error output included "Unknown assignment: RuntimeMaxSec=1810s"); a process that leaves the process group cannot be stopped or found, so quiescence is not shown and a recovery of this run waits for `cargo-shadow acknowledge`
```

On Ubuntu 26.04,
where `/bin/sh` is dash 0.5.12-12ubuntu3,
the same released version run over a stale lockfile printed the red capture
before the descriptor change in `d3b3e0d611`:

```text
# red run of cargo-shadow 0.1.5-alpha.30 from fdd5066663,
# cargo-check-before-and-after-the-dash-fix-on-ubuntu-2026-12-13.json
sh: 1: Syntax error: Bad fd number
...
cargo-shadow: warning: the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock
error: cannot update the lock file /home/ubuntu/cargo-shadow-check/session/fixture/package/sample/fixture/Cargo.lock because --locked was passed to prevent this
help: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.
exit 101
```

The stale lockfile stayed unchanged,
and every bounded call failed before its program started.
The matched green run from `d3b3e0d611`,
and the published `0.1.5-alpha.46`,
finished with exit 0 and changed only the lockfile's version from `0.1.0` to `0.1.1`.
The [matched-check record][matched-check] holds the full capture,
and the [capture JSON][dash-capture] holds the commands,
binary hashes,
input hashes,
outputs,
statuses and diff.

A detached container ending when an accepted scope's own `RuntimeMaxSec` fires
is a separate failure,
covered by [the detached-container record][detached-container].

## Root cause

### The refusal is a systemd version and launcher boundary

`cargo-shadow` sends `RuntimeMaxSec=` on every scope it starts.
The property name is one constant,
and the launcher argument is built from it:

```rust
// package/cargo-shadow/cli/src/control_group.rs:259,279-315 (excerpt)
pub(crate) const THE_DEADLINE_PROPERTY: &str = "RuntimeMaxSec";

pub(crate) fn runtime_max_property(runtime_max: std::time::Duration) -> String {
    let parsed: std::time::Duration = runtime_max.min(LARGEST_RUNTIME_MAX);
    let seconds: u64 = parsed.as_secs();
    let micros: u32 = parsed.subsec_micros();
    if micros == 0 {
        return format!("--property={THE_DEADLINE_PROPERTY}={seconds}s");
    }
    return format!("--property={THE_DEADLINE_PROPERTY}={seconds}.{micros:06}s");
}
```

`ControlGroup::launcher` adds that argument to `systemd-run --user --scope`
(`package/cargo-shadow/cli/src/control_group.rs:474-490`):

```rust
// package/cargo-shadow/cli/src/control_group.rs:474-487 (excerpt)
let mut launch: Command = Command::new(&route.systemd_run);
launch.args([
    "--user",
    "--scope",
    "--quiet",
    "--collect",
    "--property=Delegate=yes",
]);
for property in route.limits.properties() {
    launch.arg(format!("--property={property}"));
}
launch.arg(runtime_max_property(runtime_max));
```

The [systemd v259 scope manual][systemd-v259-scope-manual]
documents `RuntimeMaxSec=` for scopes from systemd 244:

```xml
<!-- systemd v259, man/systemd.scope.xml:116-123, commit 9ca43348 -->
<varlistentry>
  <term><varname>RuntimeMaxSec=</varname></term>

  <listitem><para>Configures a maximum time for the scope to run. If this is used and the scope has been
  active for longer than the specified time it is terminated and put into a failure state. Pass
  <literal>infinity</literal> (the default) to configure no runtime limit.</para>

  <xi:include href="version-info.xml" xpointer="v244"/></listitem>
</varlistentry>
```

In systemd v259 both sides accept the property.
[systemd v259's scope properties][systemd-v259-scope-properties]
map the scope assignment to the bus property:

```c
/* systemd v259, src/shared/bus-unit-util.c:2599-2601, commit 9ca43348 */
static const BusProperty scope_properties[] = {
        { "RuntimeMaxSec",                         bus_append_parse_sec_rename                   },
```

and [the scope's D-Bus vtable][systemd-v259-scope-vtable]
and [transient setter][systemd-v259-scope-setter] accept `RuntimeMaxUSec`:

```c
/* systemd v259, src/core/dbus-scope.c:47-52, commit 9ca43348 */
const sd_bus_vtable bus_scope_vtable[] = {
        SD_BUS_VTABLE_START(0),
        SD_BUS_PROPERTY("Controller", "s", NULL, offsetof(Scope, controller), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        SD_BUS_PROPERTY("TimeoutStopUSec", "t", bus_property_get_usec, offsetof(Scope, timeout_stop_usec), SD_BUS_VTABLE_PROPERTY_CONST),
        SD_BUS_PROPERTY("Result", "s", property_get_result, offsetof(Scope, result), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        SD_BUS_PROPERTY("RuntimeMaxUSec", "t", bus_property_get_usec, offsetof(Scope, runtime_max_usec), SD_BUS_VTABLE_PROPERTY_CONST),
```

```c
/* systemd v259, src/core/dbus-scope.c:79-80, commit 9ca43348 */
        if (streq(name, "RuntimeMaxUSec"))
                return bus_set_transient_usec(u, name, &s->runtime_max_usec, message, flags, reterr_error);
```

In systemd v243 a scope knows no such property.
The launcher's [`UNIT_SCOPE` branch][systemd-v243-scope-branch]
handles only `TimeoutStopSec`,
cgroup settings and kill settings:

```c
/* systemd v243, src/shared/bus-unit-util.c:1797-1806, commit efb536d0 */
        case UNIT_SCOPE:

                if (streq(field, "TimeoutStopSec"))
                        return bus_append_parse_sec_rename(m, field, eq);

                r = bus_append_cgroup_property(m, field, eq);
                if (r != 0)
                        return r;

                r = bus_append_kill_property(m, field, eq);
                if (r != 0)
                        return r;
                break;
```

It falls through to [the launcher's own unknown-assignment error][systemd-v243-unknown-assignment]:

```c
/* systemd v243, src/shared/bus-unit-util.c:1852-1853, commit efb536d0 */
        return log_error_errno(SYNTHETIC_ERRNO(EINVAL),
                               "Unknown assignment: %s", assignment);
```

A v243 scope's [D-Bus vtable][systemd-v243-scope-vtable] has no `RuntimeMaxUSec` entry:

```c
/* systemd v243, src/core/dbus-scope.c:45-52, commit efb536d0 */
const sd_bus_vtable bus_scope_vtable[] = {
        SD_BUS_VTABLE_START(0),
        SD_BUS_PROPERTY("Controller", "s", NULL, offsetof(Scope, controller), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        SD_BUS_PROPERTY("TimeoutStopUSec", "t", bus_property_get_usec, offsetof(Scope, timeout_stop_usec), SD_BUS_VTABLE_PROPERTY_CONST),
        SD_BUS_PROPERTY("Result", "s", property_get_result, offsetof(Scope, result), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        SD_BUS_SIGNAL("RequestStop", NULL, 0),
        SD_BUS_METHOD("Abandon", NULL, NULL, bus_scope_method_abandon, SD_BUS_VTABLE_UNPRIVILEGED),
```

The launcher builds its property list in `transient_scope_set_properties`
before the bus call,
so its own unknown-assignment error is returned without
a manager reply;
a newer launcher reaches a manager of that version and is
answered with [the unknown-property error][systemd-v243-unknown-property]:

```c
/* systemd v243, src/core/dbus-unit.c:2091-2092, commit efb536d0 */
                if (r == 0)
                        return sd_bus_error_setf(error, SD_BUS_ERROR_PROPERTY_READ_ONLY, "Cannot set property %s, or unknown property.", name);
```

and [`systemd-run` prefixes that manager answer][systemd-v243-launcher-prefix]
as it builds its property list before the bus call:

```c
/* systemd v243, src/run/run.c:1392-1394,1407-1409, commit efb536d0 */
        r = transient_scope_set_properties(m);
        if (r < 0)
                return r;
...
        r = sd_bus_call(bus, m, 0, &error, &reply);
        if (r < 0)
                return log_error_errno(r, "Failed to start transient scope unit: %s", bus_error_message(&error, -r));
```

The test host for systemd v259 in this page is **not** a manager refusal.
The Ubuntu 26.04 guest with systemd `259.5-0ubuntu3` read back
`RuntimeMaxUSec=30min 10s` for the launcher's `1810s`,
and its 30 s arm was ended by the manager with
`Scope reached runtime time limit. Stopping.` and `Failed with result 'timeout'.`
([the guest record][scope-deadline-guest]).
The Ubuntu 26.04 host of the matched check with systemd `259.5-0ubuntu3.4`
accepted `systemd-run --user --scope --property=RuntimeMaxSec=30s -- /bin/true` with status 0,
and a 500 ms scope ended `sleep 10` with status 143
([the matched check][matched-check]).

The refusal observed on Ubuntu 26.04 came from a second launcher,
Ubuntu's `systemd-run` from `237-3ubuntu10`,
talking to the same `259.5-0ubuntu3.4` manager.
Without the property that launcher started a delegated scope with `/bin/true` and exited 0;
adding only `RuntimeMaxSec=30s` gave
`Unknown assignment: RuntimeMaxSec=30s` and exit 1.
The old launcher refuses its own assignment before asking the manager,
which is why the sentence names no manager.
A pre-244 manager would answer over the bus with
`Failed to start transient scope unit: Cannot set property RuntimeMaxUSec, or unknown property.`
No machine with a manager older than 244 ran here;
that wording rests on the v243 source quoted in this section and on the
[bogus-property capture][refusal-words] from a systemd 262 host.

The reading in
[the scope-start record][scope-start-record]
that Ubuntu 26.04's user manager refused `RuntimeMaxSec=`,
and that the two failing mark tests there proved it,
was wrong.
The record [`what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md`][matched-check]
states:

```text
# what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md
Both managers accepted a scope with `RuntimeMaxSec=30s`.
...
Neither run reproduced the two reported test failures.
```

Both means `259.5-0ubuntu3` and `259.5-0ubuntu3.4`,
and the selected 15 tests passed on the patch release
([the matched check][matched-check]).
The two tests named in that round,
`a_command_that_prints_the_launchers_words_runs_once` and
`a_start_whose_mark_cannot_be_read_runs_once_and_says_so`
(`package/cargo-shadow/cli/src/scope_start_mark_tests.rs:140,306`),
deliberately print those two refusal sentences.
No preserved trace identifies who emitted the old lines.

### The dash refusal is the marker line's descriptor number

The start mark is one byte written by `/bin/sh` before the command starts,
on a descriptor the run made:

```rust
// package/cargo-shadow/cli/src/scope_start_mark.rs:144,222,235,489-500 (excerpt)
pub(crate) const THE_MARKERS_PROGRAM: &str = "/bin/sh";
...
pub(crate) const THE_MARKERS_LOWEST_DESCRIPTOR_NUMBER: i32 = 3;
...
pub(crate) const THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER: i32 = 9;

pub(crate) fn the_marker_script(descriptor: i32) -> String {
    return format!("printf x 1>&{descriptor} || exit 1; exec {descriptor}>&-; exec \"$@\"");
}
```

Before `d3b3e0d611` the number was 200,
so the line was
`printf x 1>&200 || exit 1; exec 200>&-; exec "$@"`.
Dash's parser accepts only a one-digit file descriptor in a redirection
([dash `fixredir`][dash-parser]):

```c
/* dash 0.5.12-12, src/parser.c:605-622, commit 057cd650 */
void fixredir(union node *n, const char *text, int err)
        {
        TRACE(("Fix redir %s %d\n", text, err));
        if (!err)
                n->ndup.vname = NULL;

        if (is_digit(text[0]) && text[1] == '\0')
                n->ndup.dupfd = digit_val(text[0]);
        else if (text[0] == '-' && text[1] == '\0')
                n->ndup.dupfd = -1;
        else {

                if (err)
                        synerror("Bad fd number");
                else
                        n->ndup.vname = makename();
        }
}
```

The text `200` is not one digit,
so dash prints `sh: 1: Syntax error: Bad fd number` and exits 2
before writing a byte.
Bash accepts the multi-digit descriptor,
so the failure belongs to the shell dash,
not to systemd.
The manager passes an inherited descriptor through a scope start
(measured on systemd 239,
255 and 259 in
[the descriptor record][descriptor-200-record]).

The fix keeps a one-digit number but takes the lowest number from 3 to 9
that the process does not hold:

```rust
// package/cargo-shadow/cli/src/scope_start_mark.rs:405-454 (excerpt)
let reading_above: OwnedFd = match rustix::io::fcntl_dupfd_cloexec(
    &reading,
    THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER + 1,
) {
    Ok(descriptor) => descriptor,
    Err(_) => return (ScopeStartMark::unwritten(), None),
};
drop(reading);
let marked: OwnedFd =
    match rustix::io::fcntl_dupfd_cloexec(&writing, THE_MARKERS_LOWEST_DESCRIPTOR_NUMBER) {
        Ok(descriptor) => descriptor,
        Err(_) => return (ScopeStartMark::unwritten(), None),
    };
let number: i32 = <OwnedFd as AsRawFd>::as_raw_fd(&marked);
if number > THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER {
    return (ScopeStartMark::unwritten(), None);
}
```

The reading end sits at 10 or more so it takes no number from the range,
and if every number from 3 to 9 is held the start gets no mark (`Unknown`)
instead of a line dash would refuse.
[The descriptor-choice record][descriptor-choice-record]
records the issue 6879 consequence:
on a host whose manager refuses the deadline,
a start with no mark runs the command no time.

### The warning could blame the host for words the command printed

The launcher and the command share standard error.
`the_deadlines_refusal` reads any whole line equal to either refusal sentence:

```rust
// package/cargo-shadow/cli/src/bounded_run_deadline_refusal.rs:191-209 (excerpt)
let sentences: [String; 2] = [
    format!("Failed to start transient scope unit: {REFUSED_BY_THE_MANAGER}"),
    the_words_of_a_launcher_that_knows_no_assignment(the_property_the_launcher_carried),
];
let said: &str = answered.lines().map(str::trim).find(|line| {
    return sentences.iter().any(|one| {
        return one == line;
    });
})?;
```

Before `102bb50bcd` that function also returned a sentence asserting
that this host refused the deadline,
and the caller printed it whatever the start mark showed.
A command that printed the launcher's words itself,
or a start whose mark could not be read,
therefore got a warning that blamed the host.
The current code returns only a neutral fact:

```rust
// package/cargo-shadow/cli/src/bounded_run_deadline_refusal.rs:217-219
return Some(format!(
    "Scopes support RuntimeMaxSec= from systemd 244 (systemd.scope(5)). The error output included {said:?}"
));
```

`run_bounded` names the refusal and retries in a process group only when the mark
ended without a byte (`StartVerdict::DidNotRun`):

```rust
// package/cargo-shadow/cli/src/bounded_run_fallback.rs:230-263 (excerpt)
if attempt.start != StartVerdict::DidNotRun {
    let line: String = crate::scope_start_mark::the_line_of_a_start_not_run_again(
        attempt.start,
        &matched,
        &bound.rerun,
    );
    eprintln!("{line}");
    return Ok(attempt.output);
}
let reason: String =
    format!("systemd-run refused the scope deadline before the command started. {matched}");
crate::bounded_run_deadline_refusal::remember_the_deadline_refusal(&reason);
let fallback: Containment = weaker(GroupUnavailable {
    reason,
    stops_the_call: false,
});
```

For the other two verdicts,
`the_line_of_a_start_not_run_again`
(`package/cargo-shadow/cli/src/scope_start_mark.rs:519-547`)
says the command itself printed the words when a byte arrived,
and says no retry was made and asks the person to check for effects when the mark was `Unknown`.
The owner record at
[`doc/handover/questions-for-the-owner.md:2781`](../../doc/handover/questions-for-the-owner.md)
states:
"The Ubuntu runs for issue 6875 exposed a misleading warning.
Codex corrected it in `102bb50bcd` and verified the refusal paths at 2026-12-13T07:15:07+00:00."

## Verification

### Version under test

The Ubuntu 26.04 evidence carries:

- Ubuntu 26.04 LTS,
  kernel `7.0.0-28-generic`,
  systemd `259.5-0ubuntu3` in the guest record and `259.5-0ubuntu3.4` in the matched check,
  dash `0.5.12-12ubuntu3`.
- `cargo-shadow` `0.1.5-alpha.30` binaries built from `fdd5066663` (red)
  and `d3b3e0d611` (fixed),
  plus published `0.1.5-alpha.46` and `0.1.5-alpha.47`,
  cargo `1.102.0-nightly (17f7fa48a 2026-12-05)`,
  rustc `1.102.0-nightly (e25a27c33 2026-12-10)`
  ([the capture JSON][dash-capture]).
- systemd source at tag `v259`
  (`9ca433482f2281d71718718705ca8cd3bf562ad6`)
  and tag `v243`
  (`efb536d0cbe2e58f80e501d19999928c75e08f6a`),
  read through GitHub.
- dash `0.5.12-12` source (`src/parser.c:605-622`),
  and the local writing run's container `docker.io/library/node:26-slim`
  with dash `0.5.12-12` inside `/bin/sh`.

The external source links in `Root cause` were opened in `agent-browser`
on 2026-12-18 and each showed its quoted text except the Launchpad link,
which answered 403 and is not cited here;
[Debian bug 590920][debian-590920] showed the dash report and its title.
The Debian source page for `dash` `0.5.12-12` was downloaded and its
`src/parser.c:605-622` matches the quoted `fixredir`.

### Harness

The marker line runs under dash in a capped container:

```sh
# inside docker.io/library/node:26-slim, whose /bin/sh is dash 0.5.12-12
exec 9>/tmp/mark
/bin/sh -c 'printf x 1>&9 || exit 1; exec 9>&-; exec "$@"' sh /bin/echo ok
wc --bytes < /tmp/mark
/bin/sh -c 'printf x 1>&200 || exit 1; exec 200>&-; exec "$@"' sh /bin/echo ok
```

A scope deadline is asked of the Ubuntu 26.04 user manager and read back:

```sh
# on Ubuntu 26.04 as the ordinary account
systemd-run --user --scope --quiet --collect --property=Delegate=yes \
  --property=RuntimeMaxSec=30s --unit=<name> --slice=app.slice -- /bin/true
systemctl --user --no-ask-password show <name>.scope \
  --property=LoadState,ActiveState,RuntimeMaxUSec
```

The full guest script that read back `RuntimeMaxUSec=30min 10s`
and ended a lost-notification scope at its 30 s deadline is in
[the guest record][scope-deadline-guest].

The matched shadow check uses the same fixture and path for both commits:

```sh
# fixture: edition 2024 library dash-control 0.1.0, empty [workspace],
# Cargo.lock generated offline, committed, then manifest changed to 0.1.1;
# restore the same starting tree before each run.
cargo check --offline --manifest-path package/sample/fixture/Cargo.toml
```

Each binary was placed on `PATH` as `cargo` ahead of the same Rust installation,
and the complete command,
hashes,
output,
status and diff are in
[the capture JSON][dash-capture]
and [the matched-check record][matched-check].

### Patterns that work cleanly

- systemd `259.5-0ubuntu3` accepts a scope with `RuntimeMaxSec=1810s`
  and holds `RuntimeMaxUSec=30min 10s`;
  its 30 s scope ends `sleep 10` at the deadline with status 143 and the journal line
  `Scope reached runtime time limit. Stopping.`
- systemd `259.5-0ubuntu3.4` accepts
  `systemd-run --user --scope --property=RuntimeMaxSec=30s -- /bin/true` with status 0.
- dash accepts descriptor 9 when that descriptor is open:
  the marker line wrote one byte,
  ran `/bin/echo ok`,
  and answered status 0.
- The fixed binary from `d3b3e0d611` over the stale lockfile exited 0,
  updated only `version = "0.1.0"` to `version = "0.1.1"`,
  and printed
  `cargo-shadow: package/sample/fixture/Cargo.lock did not satisfy its manifests and was updated offline`.
  Published `0.1.5-alpha.46` produced the same lockfile bytes.
- The recorded Ubuntu test runs passed all 15 selected scope-start tests after
  `102bb50bcd`,
  including the dash control and the controls that feed the two refusal
  sentences from a command and from a stand-in launcher
  ([the matched check][matched-check]).

### Patterns that fail

- Under dash,
  the line naming descriptor 200 answers
  `sh: 1: Syntax error: Bad fd number` and status 2,
  and writes no byte.
  The pre-fix `0.1.5-alpha.30` binary over the stale lockfile therefore failed the
  install step,
  fell back to `--locked`,
  and Cargo exited 101 with
  `cannot update the lock file ... because --locked was passed to prevent this`.
- An Ubuntu `systemd-run` `237-3ubuntu10` talking to the
  `259.5-0ubuntu3.4` manager accepted neither the property nor the scope:
  `Unknown assignment: RuntimeMaxSec=30s`,
  exit 1.
  Without the property the same launcher exited 0.
- A manager older than systemd 244 is read from v243 source:
  its D-Bus vtable has no scope `RuntimeMaxUSec` and answers
  `Cannot set property RuntimeMaxUSec, or unknown property.`
  No pre-244 manager ran on a machine here.
- The original Ubuntu 26.04 round's two failing mark tests were not reproduced
  by the 15-test runs of 2026-12-13 and remain unexplained.
  The tests themselves print both refusal lines even when passing,
  and no preserved trace identifies the emitter.

## Verified workarounds

- **Let `cargo-shadow` take its process-group fallback.**
  On a host whose launcher or manager refuses the property,
  `run_bounded` remembers the refusal for the rest of the process and runs the
  command once in a process group of its own.
  Tradeoff:
  the manager enforces no deadline on that group;
  a process that calls `setsid` or leaves the group escapes cleanup;
  and the weaker-path journal makes a later recovery wait for
  `cargo-shadow acknowledge <journal directory>`.
- **Use a `systemd-run` and a user manager that both know scope `RuntimeMaxSec=`.**
  Version 244 or later on both sides accepts the scope and its deadline.
  Tradeoff:
  the launcher must match a systemd new enough to know the assignment;
  a version 237 launcher with a version 259 manager still refuses,
  and a host with an older manager has no scope deadline to give.
- **Write the start mark on a descriptor from 3 to 9 chosen at run time.**
  The fix in `d3b3e0d611`,
  published in `0.1.5-alpha.46`,
  moves the reading end to 10 or more and takes the lowest free descriptor from 3 to 9
  with `F_DUPFD_CLOEXEC`,
  so dash reads both redirections.
  Tradeoff:
  if the caller holds every number from 3 to 9 the start has no mark (`Unknown`);
  where the manager refuses the deadline,
  that state runs the command no time
  (issue 6879);
  a process limit of fewer than 11 open files also loses the mark;
  and the mark's number now sits inside the range a command's first descriptors use,
  which the `F_DUPFD` selection keeps free for the command.

## What does not work

- **Blaming Ubuntu 26.04's user manager for the `RuntimeMaxSec=` refusal.**
  Both tested systemd 259 managers accepted the scope deadline and ended scopes at it.
  The observed `Unknown assignment:` came from a version 237 launcher.
- **Using the copied red transcript as a like-for-like control.**
  The original red invocation used a different fixture and ended on Cargo's
  `duplicate key` error;
  the merge note's lock-error reading did not match the capture.
  The matched check of 2026-12-13 is the red-and-green evidence.
- **Treating a refusal line in standard error as proof the host refused it.**
  The command writes on the same standard error;
  a command that prints the launcher's words itself runs once and its own result stands.
  Only a start whose mark ended without a byte is retried.
- **Keeping descriptor 200 with another form.**
  `1>&200`,
  `1>&10` and `eval "printf x 1>&$n"` all fail under dash with status 2;
  `exec 200>&-` fails too,
  and writing through `/dev/fd/200` does not solve the required close.
- **Assuming an older manager ignores an unknown property and still starts the scope.**
  It refuses the transient scope with the unknown-property error,
  so every command the run tried to start in that scope would fail.
- **Changing `/bin/sh` to bash as the fix.**
  It changes every script on the host and is outside the tool's boundary;
  the launcher and manager version mismatch remains separately.

## Upstream filing decision

Nothing was filed or posted.
The task forbade upstream filing,
and this record makes no recommendation to file.

The files in `.out-of-scope/` were searched on 2026-12-18;
none names systemd,
dash or cargo-shadow.

### Duplicate and work-in-progress searches on 2026-12-18

- `gh search issues --repo systemd/systemd 'RuntimeMaxSec scope'`
  returned no issues.
- `gh search issues --repo systemd/systemd 'Unknown assignment RuntimeMaxSec'`
  returned no issues.
- `gh search issues --repo systemd/systemd 'Cannot set property RuntimeMaxUSec'`
  returned no issues.
- `gh search prs --repo systemd/systemd 'RuntimeMaxSec scope'`
  returned only PR 43359,
  `test: drop forgotten set +e`,
  unrelated to this path.
- `gh search prs --repo systemd/systemd 'Unknown assignment scope'`
  returned no matching pull requests.
- The dash tracker search found [Debian bug 590920][debian-590920],
  `dash does not support multi-digit file descriptors`,
  reported 2010-07-30,
  severity wishlist,
  tagged `upstream`,
  merged with bugs 646848 and 754169.
  Its report already shows the dash failure and the one-digit workaround.
  A 2011 reply quotes POSIX XCU 2.7 requiring at least descriptors 0 to 9,
  and says extending dash is not simple and the seven free numbers suffice.
  Launchpad bug 249620 was named by that thread but answered 403 to
  `agent-browser` on 2026-12-18 and is not cited.

### Six constraints

1.  **Is it really upstream's fault?**
   No for systemd:
   `RuntimeMaxSec=` on a scope is documented from version 244,
   the systemd 259 manager and launcher accept it,
   and a mixed version 237 launcher refuses its own assignment.
   No systemd defect was found.
   For dash,
   single-digit redirection is an existing recorded limitation and bug
   (Debian bug 590920) in the parser's `fixredir`,
   not a new fault of systemd or of cargo-shadow's file layout.
2.  **Can upstream fix it?**
   Systemd needs no fix for the 259 path;
   an already released 237 launcher cannot be changed.
   Dash could change `fixredir` to accept multi-digit descriptors,
   but the consumer-side fix in `d3b3e0d611` already avoids the failure.
3.  **Are they supporting this use case?**
   Systemd supports scope deadlines from 244 onward,
   and its manual states the version.
   Debian's dash bug is open as a wishlist item tagged `upstream`;
   no support for multi-digit redirection is shown.
4.  **Would the repo welcome our contribution?**
   Not assessed for systemd because no filing is proposed.
   No contribution is proposed for dash;
   posting is forbidden by this task.
5.  **Will they likely fix it?**
   Not reached for systemd.
   For dash the 2010 report is merged with later duplicates,
   and no recent signal was read;
    no filing is proposed.
6.  **Have we prototyped a minimal fix?**
   No upstream patch is needed or proposed.
   The two fixes that address the symptoms already live at this repository's boundary:
   the descriptor choice in `d3b3e0d611` and the refusal attribution in `102bb50bcd`.

No recommendation to file is made;
filing is the poster's decision and carries the risk a project's trust or
blocklist system turns an outsider's report into a lasting flag.
No trust or blocklist system was searched because no filing is recommended.

### Filing readiness

1.  **Latest release and other maintained lines:**
   not run by this writing run.
   The recorded versions are Ubuntu 26.04 with systemd `259.5-0ubuntu3(.4)`,
   dash `0.5.12-12ubuntu3`,
    and `cargo-shadow` `0.1.5-alpha.30`,
    `.46` and `.47`;
   no newer release was checked.
2.  **Prior art in the code:**
   read systemd v243 and v259 source and dash `src/parser.c:605-622`;
   read the Debian bug 590920 thread.
3.  **Target intake:**
   systemd's `.github/ISSUE_TEMPLATE/` holds `bug_report.yml` and `feature_request.yml`;
   their fields were not read because no filing is proposed.
4.  **Automation on a new filing:**
   not checked because no filing is proposed.
5.  **Duplicate,
    work-in-progress and trust search on the day:**
   duplicate and pull-request searches are recorded in this section;
   no trust-system search was run because no filing is recommended.
6.  **Reproduction exact as written:**
   the marker-line harness ran in the capped Debian container;
   the Ubuntu 26.04 and matched shadow runs are the recorded captures of 2026-11-30 and 2026-12-13,
   not rerun by this writing run.
7.  **Runnable reproduction repository for others:**
   not created;
    the task forbids publishing.
8.  **Verdict:**
   not ready to file and not recommended.
   The open blocker is that there is no upstream defect to fix in the systemd path,
   and the dash path has an existing bug report with no new content needed.

### Draft kept for audit only (do not file as-is)

This is a draft of a comment on Debian bug 590920,
not a new-issue draft.
It repeats the existing report's behavior and adds the cargo-shadow impact.
It is not fileable as-is because no filing is recommended and posting is forbidden.

~~~md
Subject: Re: dash does not support multi-digit file descriptors (#590920)

A tool that writes a start mark with `printf x 1>&200 || exit 1; exec 200>&-; exec "$@"`
fails under dash 0.5.12-12ubuntu3 on Ubuntu 26.04 with
`sh: 1: Syntax error: Bad fd number` and exit 2, before its program starts.
`fixredir` in [`src/parser.c`](https://github.com/tklauser/dash/blob/057cd650a4edd5856213d431a974ff35c6594489/src/parser.c#L605-L622)
accepts only a one-digit descriptor after `>&`,
so `200` gives `synerror("Bad fd number")`.

The consumer-side fix chooses the lowest free descriptor from 3 to 9 with
`F_DUPFD_CLOEXEC` and writes `printf x 1>&<n> || exit 1; exec <n>&-; exec "$@"`.
With descriptor 9 open, dash wrote the byte and ran the command with status 0.
This confirms the one-digit workaround in the existing thread;
no dash change is required for that consumer.
~~~

[matched-check]: ../../package/cargo-shadow/cli/doc/what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md
[dash-capture]: ../../package/cargo-shadow/cli/doc/cargo-check-before-and-after-the-dash-fix-on-ubuntu-2026-12-13.json
[detached-container]: ./a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md
[scope-deadline-guest]: ../../package/cargo-shadow/cli/doc/the-scope-deadline-shown-in-a-guest-under-a-user-manager.md
[refusal-words]: ../../package/cargo-shadow/cli/doc/the-words-a-refused-scope-deadline-is-answered-with-2026-12-01.md
[scope-start-record]: ../../package/cargo-shadow/cli/doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md
[descriptor-200-record]: ../../package/cargo-shadow/cli/doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md
[descriptor-choice-record]: ../../package/cargo-shadow/cli/doc/the-mark-takes-a-descriptor-the-process-does-not-hold-2026-12-02.md
[debian-590920]: https://bugs.debian.org/590920
[systemd-v259-scope-manual]: https://github.com/systemd/systemd/blob/9ca433482f2281d71718718705ca8cd3bf562ad6/man/systemd.scope.xml#L116-L123
[systemd-v259-scope-properties]: https://github.com/systemd/systemd/blob/9ca433482f2281d71718718705ca8cd3bf562ad6/src/shared/bus-unit-util.c#L2599-L2601
[systemd-v259-scope-vtable]: https://github.com/systemd/systemd/blob/9ca433482f2281d71718718705ca8cd3bf562ad6/src/core/dbus-scope.c#L47-L52
[systemd-v259-scope-setter]: https://github.com/systemd/systemd/blob/9ca433482f2281d71718718705ca8cd3bf562ad6/src/core/dbus-scope.c#L79-L80
[systemd-v243-scope-branch]: https://github.com/systemd/systemd/blob/efb536d0cbe2e58f80e501d19999928c75e08f6a/src/shared/bus-unit-util.c#L1797-L1806
[systemd-v243-unknown-assignment]: https://github.com/systemd/systemd/blob/efb536d0cbe2e58f80e501d19999928c75e08f6a/src/shared/bus-unit-util.c#L1852-L1853
[systemd-v243-scope-vtable]: https://github.com/systemd/systemd/blob/efb536d0cbe2e58f80e501d19999928c75e08f6a/src/core/dbus-scope.c#L45-L52
[systemd-v243-unknown-property]: https://github.com/systemd/systemd/blob/efb536d0cbe2e58f80e501d19999928c75e08f6a/src/core/dbus-unit.c#L2091-L2092
[systemd-v243-launcher-prefix]: https://github.com/systemd/systemd/blob/efb536d0cbe2e58f80e501d19999928c75e08f6a/src/run/run.c#L1392-L1409
[dash-parser]: https://github.com/tklauser/dash/blob/057cd650a4edd5856213d431a974ff35c6594489/src/parser.c#L605-L622
