# Ubuntu 26.04 AppArmor profile for `wg`: `fopen: Permission denied` on configuration files outside `/etc/wireguard`, and on a pipe `wg` does not own

Recorded 2026-12-25T05:56:34-05:00 from GitHub Actions `ubuntu-latest` and the
Ubuntu 26.04 `apparmor` package.
Unapproved and non-final;
the owner declares completion.
The fix in `wg-quicker` passed `package-tests` on `ubuntu-26.04` in run
`51773131605`.

## Symptom

`wg addconf <interface> <path>` as root fails with:

```console
# GitHub Actions ubuntu-latest, wg addconf from a private temp directory
$ sudo wg addconf wg0 /home/runner/.cache/monochromatic-dev/wg-quicker/wg-quicker-XXXX/addconf.conf
fopen: Permission denied
```

A rented Ubuntu 24.04 machine,
which has no `/etc/apparmor.d/wg`,
passes the same call.
The failure is not a Unix permission problem:
the process is root and the file is mode `0600` in a root-owned private directory.

The same error appears when `wg addconf <interface> /dev/stdin` runs on
Ubuntu 26.04 while `/dev/stdin` points at a pipe created by another account,
and with `/dev/fd/63` process substitution when the pipe belongs to the caller
rather than to root.
Public reports of that second shape include
[stunmesh-go pull request 323](https://github.com/tjjh89017/stunmesh-go/pull/323),
which quotes the same `fopen: Permission denied` and the
`dac_override` and `dac_read_search` denials,
and
[orb pull request 2404](https://github.com/Th0rgal/orb/pull/2404).

## Root cause

### What `wg` does with the path

`wg` maps `addconf` to `setconf_main` in
[`src/wg.c` line 24](https://github.com/WireGuard/wireguard-tools/blob/ba8556ce45c230906041a1a04450b7b638057917/src/wg.c#L24).
`setconf_main` opens the path with `fopen` and reads it with `getline`,
with no seek:

```c
// wireguard-tools src/setconf.c:130-139
config_input = fopen(argv[2], "r");
if (!config_input) {
    perror("fopen");
    return 1;
}
...
while (getline(&config_buffer, &config_buffer_len, config_input) >= 0) {
```

The deleted comment in `package/wg/cli-quicker/src/tunnel.ts` said a
`/dev/stdin` pipe from a spawned child
"is not seekable as a config file and fails with `fopen`".
That reading is wrong in its reason:
`wg` never seeks,
and a real pipe opened by path works.
What fails with `fopen` is either an AppArmor path denial or a socket:
a child standard input made by Node's `child_process` with `stdio: 'pipe'` is a
socket pair,
and opening `/dev/stdin` of a socket returns `ENXIO`.

### The Ubuntu 26.04 profile

The Ubuntu 26.04 `apparmor` package `5.0.2-0ubuntu1~26.04.1`
ships `/etc/apparmor.d/wg` with sha256
`8113198a4ae411072bdeb8774c5353512b7e501c24f5d04161eed8d5b17a5c08`
(Debian package sha256
`8621170a44534ef32ab4f7e26a5cacabb2077a5a95bcb5236c0652f118032820`).
The upstream profile is the same text at
[`profiles/apparmor.d/wg` lines 13 to 33](https://github.com/apparmor/apparmor/blob/d51e92eee3d832792797c1158caffea8eb127538/profiles/apparmor.d/wg#L13-L33):

```apparmor
# profiles/apparmor.d/wg:13-33, from Ubuntu apparmor 5.0.2-0ubuntu1~26.04.1
profile wg /usr/bin/wg flags=(attach_disconnected){
  include <abstractions/base>
  include <abstractions/nameservice-strict>

  capability net_admin,
  capability net_bind_service,

  # Network access rules
  network netlink raw,
  network inet dgram,
  network inet6 dgram,
  network inet stream,
  network inet6 stream,

  # wireguard configuration and key files
  file rw @{etc_rw}/wireguard/{,**},

  mr @{exec_path},

  # Site-specific additions and overrides. See local/README for details.
  include if exists <local/wg>
}
```

Three properties matter:

- The only file rule names `@{etc_rw}/wireguard/{,**}`.
  A config or key under a project folder,
  cache directory or `/tmp`
  matches no rule,
  so `fopen` returns `EACCES`.
  The rule itself is why the profile allows a config under `/etc/wireguard`
  and nothing outside it.
- The profile grants no `dac_read_search` and no `dac_override`.
  Opening a pipe through `/dev/stdin` or `/dev/fd/N` succeeds when the pipe is
  owned by the caller (root).
  When the pipe belongs to another uid,
  the kernel asks for those capabilities
  and AppArmor denies them,
  which the kernel audit log records as
  `apparmor="DENIED" operation="capable" class="cap" profile="wg"` for
  `capname="dac_read_search"` and `capname="dac_override"`.
  [stunmesh-go pull request 323](https://github.com/tjjh89017/stunmesh-go/pull/323)
  reports the same denial pair;
  the kernel tries `dac_override` after
  `dac_read_search`,
  so allowing `dac_read_search` is enough.
- The policy ends with `include if exists <local/wg>`,
  so a site can add
  capabilities without editing the packaged file.

### What the kernel log shows on the runner

The kernel audit log from run `51771240983` on 2026-12-25
(`keep/failed-run-51771240983-gh-run-view.log` and
`keep/run-51771240983-apparmor-denial-lines.txt`) records the refusal of the
`wg-quicker` temporary file:

```text
# GitHub Actions ubuntu-latest, dmesg from package-tests run 51771240983
[  178.554029] audit: type=1400 audit(1798195139.292:196): apparmor="DENIED" operation="open" class="file" profile="wg" name="/home/runner/work/Monochromatic/Monochromatic/package/wg/cli-quicker/node_modules/.monochromatic/wg-quicker/wg-quicker-qe1gFK/addconf.conf" pid=7871 comm="wg" requested_mask="r" denied_mask="r" fsuid=1001 ouid=1001
```

The same log dumps `/etc/apparmor.d/wg` from the runner and it matches the
profile quoted here,
including `file rw @{etc_rw}/wireguard/{,**}` and the
absence of `dac_read_search` and `dac_override`.
The denied file has `fsuid=1001 ouid=1001`,
so the owner matches and the
refusal is the profile's path rule,
not discretionary permissions.

## Verification

Version under test:

- GitHub Actions runner image `ubuntu-latest` (Ubuntu 26.04) in the failing run
  `51771240983` and the final green run named at the end of this section.
- `wireguard-tools` from the runner's `wireguard-tools` package;
  `src/setconf.c` and `src/wg.c` read at upstream commit
  `ba8556ce45c230906041a1a04450b7b638057917`.
- Ubuntu `apparmor` package `5.0.2-0ubuntu1~26.04.1`,
  profile sha256
  `8113198a4ae411072bdeb8774c5353512b7e501c24f5d04161eed8d5b17a5c08`.

### Patterns that work

- A config written under `/etc/wireguard` is read by `wg` under the profile,
  because the profile's own file rule names that directory.
  This document did not run a second interface under `/etc/wireguard`;
  the rule is quoted in Root cause and the failing catalog shows the
  complement on the runner.
- `sh -c 'cat | wg addconf "$1" /dev/stdin'` with the shell running as root:
  the shell creates the anonymous pipe,
  the pipe is root-owned,
  and `wg` opens
  `/dev/stdin` by path under its profile.
  The `wg-quicker` lifecycle scenario runs `up` (and therefore `wg addconf`)
  through the built CLI in a disposable user and network namespace on
  `ubuntu-latest`;
  the final green run named in The final green run passes.
- A real pipe inherited at a descriptor is openable through `/dev/fd/N` and
  `/proc/self/fd/N` on this host,
  as the local probe named here shows.
  A regular file inherited at a descriptor is openable too,
  but under the
  profile it resolves to its path and is refused unless it is under
  `/etc/wireguard`.

Local probe of path kinds at the same uid,
no tunnel and no network namespace
(`local-probes/inherited-fd-paths.txt` and `local-probes/node-stdio-vs-shell-pipe.txt`):

```text
# node local-probes/probe-stdio.js and probe-fd-paths.py, 2026-12-25
node_stdio_pipe {"isSocket":true,"isFIFO":false,"open":"ENXIO: no such device or address, open '/dev/stdin'"}
shell_pipeline_dev_stdin {"isSocket":false,"isFIFO":true,"open":"ok"}
inherited pipe dev_fd: ok b'from-pipe\n'
inherited pipe proc_self_fd: ok b''
inherited socket dev_fd: OSError 6 [Errno 6] No such device or address: '/dev/fd/4'
inherited socket proc_self_fd: OSError 6 [Errno 6] No such device or address: '/proc/self/fd/4'
inherited regular file dev_fd: ok b'from-file\n'
inherited regular file proc_self_fd: ok b'from-file\n'
```

The pipe probe opened both paths in one child on the same pipe,
so the second
open succeeded and read the empty remainder after the first consumed the text.

### Patterns that fail

- `wg addconf <interface> <path>` with `<path>` under a cache or project
  directory:
  the profile has no matching file rule;
  `fopen: Permission denied`.
- `wg addconf <interface> /dev/stdin` when standard input is Node's
  `stdio: 'pipe'` socket:
  `/dev/stdin` is a magic link to a socket,
  and
  `open` returns `ENXIO`,
  which `fopen` reports as `No such device or address`.
- A pipe owned by the caller (not root) read by root `wg` under the profile
  without `dac_read_search`:
  `fopen: Permission denied` with the AppArmor
  capability denial in the kernel log.
- Changing nothing in the profile and writing the key into a temp file does not
  work;
  that is the reported `wg-quicker` failure.

### The run that proved the cause before the fix

Run `51771240983` on commit `4f2ec5debe0` ran the failing unit test and the
lifecycle test on `ubuntu-latest`.
The failing unit test lines:

```text
# keep/failed-run-51771240983-gh-run-view.log
unit test file failed: src/send-peer-config-to-wg.unit.test.ts
AssertionError: expected [ 'addconf', 'wgpeerpipe', …(1) ] to deeply equal [ 'addconf', 'wgpeerpipe', …(1) ]
AssertionError: expected 'CommandError' to equal 'PeerConfigReadError'
AssertionError: expected undefined to equal 'CommandSpawnError'
```

The lifecycle test lines:

```text
# keep/failed-run-51771240983-gh-run-view.log
[runner] [run] wg exited 1: fopen: Permission denied
ProcessExecutionFailure: Process 'the `adhoc_tool` at package/wg/cli-quicker:_test.integration.lifecycle_step_1' failed with exit code 1.
```

The dmesg attachment line and the profile dump in that log are quoted under
What the kernel log shows on the runner and Root cause.

### The final green run

Run `51773131605` on commit `30f95b72c99` passed `package-tests` for
`package/wg/cli-quicker` on `ubuntu-26.04`:

```text
# keep/green-run-51773131605-gh-run-view.log
Image: ubuntu-26.04
[PASS] send-peer-config-to-wg.unit.test.ts: 3 tests
[PASS] tunnel.unit.test.ts: 3 tests
10:54:32.66 [INFO] Starting: Running the `adhoc_tool` at package/wg/cli-quicker:_test.integration.lifecycle_step_1
10:54:47.47 [INFO] Completed: Running the `adhoc_tool` at package/wg/cli-quicker:_test.integration.lifecycle_step_1 (14.8s)
Passed package/wg/cli-quicker in 92.3 s
1 package(s) passed, 0 red
```

## Verified workarounds

- Send the configuration over a root-owned anonymous pipe with a shell pipeline,
  as `wg-quicker` now does:

  ```sh
  # wg-quicker sends config.wgConfig to standard input of this shell
  sh -c 'cat | wg addconf "$1" /dev/stdin' wg-quicker-addconf "$interface"
  ```

  Tradeoffs:
  the shell and `cat` are additional programs (`sh` is already used for hooks);
  the key travels through memory only and appears on no command line;
  the shell runs as root because `wg-quicker` relaunches through `sudo` first,
  so the pipe is root-owned and needs no AppArmor capability.

- Write the config in `/etc/wireguard` and pass that path to `wg`.
  Tradeoff:
  the private key reaches disk,
  the directory must exist and be writable by
  root,
  and the file must be removed after use;
  this is also what Ubuntu's
  profile explicitly allows.

- Add the missing capability to the site-local AppArmor fragment and reload:

  ```sh
  # run as root on the affected Ubuntu system
  sudo sh -c 'mkdir -p /etc/apparmor.d/local && printf "%s\n" "capability dac_read_search," >> /etc/apparmor.d/local/wg'
  sudo apparmor_parser --replace /etc/apparmor.d/wg
  ```

  Tradeoff:
  this widens the `wg` profile for every pipe use and is a system change;
  `wg-quicker` does not do it and does not need it for its root-owned pipe.

## What does not work

- Supplying the config through Node's `stdio: 'pipe'` and `/dev/stdin` fails with
  `ENXIO`,
  because that pipe is a socket,
  not a real pipe.
- Passing a config path outside `/etc/wireguard`,
  including `/dev/fd/N` pointing
  at a regular file outside it,
  is denied by the profile's file rule.
- `/proc/self/fd/N` pointing at a socket fails the same way as `/dev/stdin`.
- A caller-owned pipe read by root `wg` without `dac_read_search` fails with
  `fopen: Permission denied`,
  even though the pipe itself is allowed.
- Asking `wg-quicker` to edit or disable the system profile is not a fix;
  the tool changes no AppArmor profile.

## Upstream filing decision

Nothing to file;
no draft was made.
Checked `.out-of-scope/` on 2026-12-25:
no file covers AppArmor or WireGuard.

The six constraints:

1. Is it upstream's fault?
   No defect in `wireguard-tools`:
   `wg` calls `fopen` and `getline` on its
   config path as documented.
   The path restriction is Ubuntu's AppArmor policy,
   and the profile already allows root-owned pipes (as `wg-quick` uses) and
   `/etc/wireguard`.
   The `wg-quicker` fix stays at its own boundary.
2. Can upstream fix it?
   Ubuntu could add `dac_read_search` to the profile for caller-owned pipes,
   but no upstream change is needed for the root-owned pipe path used by
   `wg-quick` and now by `wg-quicker`.
3. Are they supporting this use case?
   `wg-quick` already passes `wg addconf` a process-substitution pipe,
   so
   reading a root-owned pipe is supported;
   reading arbitrary paths and
   caller-owned pipes is not promised by the profile.
4. Would the repo welcome our contribution?
   Not checked;
   no contribution is proposed because constraint 1 does not hold.
5. Will they likely fix it?
   Not checked;
   existing public reports are
   [stunmesh-go 323](https://github.com/tjjh89017/stunmesh-go/pull/323)
   and [orb 2404](https://github.com/Th0rgal/orb/pull/2404).
6. Have we prototyped a minimal fix?
   No upstream patch.
   Our own boundary fix is prototyped and verified by the
   tests named in Verification.

Risk to the poster:
no posting is recommended,
so no account is put in front of maintainers.
A filing is the poster's decision.

## What remains open

- Whether a system with a custom `wg` profile that denies even root-owned
  anonymous pipes exists was not checked;
  the new
  `PeerConfigReadError` reports the denial with the log check and the
  `dac_read_search` fix in Verified workarounds.
- The `/etc/wireguard` path workaround rests on the profile's own file rule;
  this run did not start a second interface with a config there.
