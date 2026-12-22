# `at-spi2-registryd` 2.62.2 under its AppArmor profile survives the parent process that set `PR_SET_PDEATHSIG`

## Symptom

A parent starts the host's `/usr/lib/at-spi2-registryd` with `PR_SET_PDEATHSIG` set to `SIGKILL`
and is then killed with `SIGKILL`.
The registry daemon keeps running.
A helper started the same way whose executable has no AppArmor profile,
such as `dbus-daemon`,
ends with the parent.
The difference is measurable in `/proc/<pid>/attr/current`:

```text
profile <dbus-daemon pid> unconfined
profile <at-spi2-registryd pid> at-spi2-registryd (enforce)
before kill alive <dbus-daemon pid> True <at-spi2-registryd pid> True
after kill alive <dbus-daemon pid> False <at-spi2-registryd pid> True
```

This is the helper lifetime needed by `--accessibility`:
the session must not leave `at-spi2-registryd` behind when the compositor is killed.

## Root cause

`/etc/apparmor.d/at-spi2-registryd` (installed by `apparmor` 5.0.2-2) attaches a path-based profile to the helper:

```text
    10	@{exec_path} = @{lib}/{,at-spi2{,-core}/}at-spi2-registryd
    11	@{att} = /att/at-spi2-registryd/
    12	profile at-spi2-registryd /{,usr/}lib{,exec,32,64}/{,at-spi2{,-core}/}at-spi2-registryd flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

`exec` of `/usr/lib/at-spi2-registryd` enters that profile.
AppArmor clears the task's parent-death signal at a profile transition,
which is the kernel rule recorded with its source citations in
[`pdeathsig-is-cleared-by-a-confined-exec.md`](pdeathsig-is-cleared-by-a-confined-exec.md).
The child therefore has no parent-death signal once `exec` returns,
even though `prctl(PR_SET_PDEATHSIG, SIGKILL)` succeeded before `exec`
and `prctl(PR_GET_PDEATHSIG)` read `SIGKILL` back in an unconfined child.

## Verification

Measured on 2026-12-22 with `at-spi2-core` 2.62.2-1.1 and `apparmor` 5.0.2-2.
The failing pattern is a direct start with the parent-death signal set.
The working pattern is `dbus-daemon` under the same call,
and the shipped supervisor in `src/helper_process_lifetime.rs`
and `src/registry_daemon.rs` for `at-spi2-registryd`.

A self-contained probe is:

```python
# probe_parent_death.py, run from the run's scratch folder
import os, signal, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
CONFIG = """<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <keep_umask/>
  <listen>unix:path=/dev/null/replaced</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
"""

if "--middle" in sys.argv:
    def set_parent_death_signal():
        import ctypes
        libc = ctypes.CDLL("libc.so.6", use_errno=True)
        if libc.prctl(1, 9, 0, 0, 0) != 0:
            os._exit(127)
    child = subprocess.Popen(
        ["/usr/lib/at-spi2-registryd"],
        preexec_fn=set_parent_death_signal,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    print(child.pid, flush=True)
    time.sleep(60)
    sys.exit(0)

config_path = os.path.join(HERE, "probe_bus.conf")
socket_path = os.path.join(HERE, "probe_bus")
with open(config_path, "w") as config:
    config.write(CONFIG)
daemon = subprocess.Popen(
    ["dbus-daemon", f"--config-file={config_path}", "--nofork", "--nopidfile", "--nosyslog", "--print-address=1", f"--address=unix:path={socket_path}"],
    stdout=subprocess.PIPE,
    text=True,
)
address = daemon.stdout.readline().strip()
try:
    middle = subprocess.Popen(
        [sys.executable, os.path.abspath(__file__), "--middle"],
        stdout=subprocess.PIPE,
        text=True,
        env=dict(os.environ, AT_SPI_BUS_ADDRESS=address),
    )
    pid = int(middle.stdout.readline())
    print("helper profile:", open(f"/proc/{pid}/attr/current").read().strip())
    middle.send_signal(signal.SIGKILL)
    middle.wait()
    time.sleep(0.5)
    print("alive after parent SIGKILL:", os.path.exists(f"/proc/{pid}"))
    if os.path.exists(f"/proc/{pid}"):
        os.kill(pid, signal.SIGKILL)
finally:
    daemon.terminate()
    daemon.wait()
    if os.path.exists(socket_path):
        os.remove(socket_path)
```

On this host its last two lines read:

```text
helper profile: at-spi2-registryd (enforce)
alive after parent SIGKILL: True
```

The probe starts a disposable private `dbus-daemon` because the registry daemon exits at once when no bus address resolves.
The shipped regression test runs the whole session path:

```sh
pants --no-pantsd export-codegen //package/nested-wayland-session/cli:test
```

Its `a11y_service::tests::helpers_do_not_outlive_the_session_process_when_it_is_killed` case kills the child session process with `SIGKILL`
and checks that both private daemons,
the registry daemon,
and its supervisor are gone.
The direct probe above is the failing pattern without the supervisor.

## Verified workarounds

The session starts `at-spi2-registryd` under a supervisor process of the same binary:

- `RegistryDaemon` gives the supervisor the read end of a close-on-exec pipe and keeps the write end.
- The supervisor starts the helper and prints its process number to the session.
- The supervisor polls the pipe and its child with `poll(2)` and `waitpid(2)`;
  when the pipe reaches end of file,
  it kills the helper with `SIGKILL` and reaps it.
- The session process's death,
  including `SIGKILL`,
  closes every descriptor it owns,
  so the kernel closes the write end and the supervisor sees end of file.
- `RegistryDaemon` reaps the supervisor on normal drop,
  and kills the helper directly by its reported process number if the supervisor fails to exit in time.

The session's own private `dbus-daemon` processes remain unconfined on this host and use `PR_SET_PDEATHSIG` directly.
Tradeoffs:
the supervisor is one extra process per supervised helper.
The supervisor is a hidden mode of the main binary,
so it is found beside the running executable and is not a separate program.
A supervisor killed with `SIGKILL` by anything other than its session would leave its helper,
a window the direct helper kill by process number does not cover.
No host AppArmor policy was changed.

## What does not work

- `PR_SET_PDEATHSIG` on the confined helper alone:
  the profile transition clears it and the helper survives the parent.
- Relying on `Drop` in the session:
  destructors do not run on `SIGKILL`.
- Sending a stop signal during ordinary session shutdown:
  that path is not reached when the compositor is killed.
- Re-setting the parent-death signal from the parent after `exec`:
  the signal is per-task and only the child's `prctl` before `exec` sets it.

## Upstream filing decision

Nothing to file.

1. Is it really upstream's fault?
   No. AppArmor's clearing of the parent-death signal at a profile transition is documented kernel behavior with a stated security reason,
   and the profile is local host policy.
   This is not blocked by an upstream defect.
2. Can upstream fix it?
   No defect exists for upstream to fix;
   the supervisor is consumer-side code at our boundary.
3. Are they supporting this use case?
   The registry daemon is started by our private session;
   the host profile is maintained by the host AppArmor package,
   not by at-spi2-core.
4. Would the repo welcome our contribution?
   No contribution is needed;
   no upstream policy check is applicable.
5. Will they likely fix it?
   No change was requested;
   the behavior is intentional.
6. Have we prototyped a minimal fix compatible with their architecture?
   No upstream patch exists or is needed;
   the working supervisor is in this repository.

No `.out-of-scope/` entry for `at-spi2-core` was found.
No upstream issue or comment is drafted,
and filing is not recommended.
