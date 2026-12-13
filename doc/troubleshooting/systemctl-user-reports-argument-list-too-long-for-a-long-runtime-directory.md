# systemctl 262.2 reports Argument list too long for a long user socket path

## Symptom

Working record by Codex at 2026-12-13T15:16:09+00:00.
The delegated-scope probe for a Cargo shadow archive failed on the workstation.
A read of `app.slice` with `systemctl --user show` exited 1 with this diagnostic.

```text
# The diagnostic from /usr/bin/systemctl
Failed to connect to user scope bus via local transport: Argument list too long
```

## Root cause

The private socket must fit in the pathname space of a Unix socket when spelled from the test's
`XDG_RUNTIME_DIR`.
The build suffix is part of the path even when the final entry is a link to a shorter name.
[The user-manager connection in systemd 262.2][private-socket]
uses that variable to build the following address.

```c
// src/shared/bus-util.c
e = secure_getenv("XDG_RUNTIME_DIR");
ee = bus_address_escape(e);
bus->address = strjoin("unix:path=", ee, "/systemd/private");
```

[The Unix address parser][socket-address]
reserves a byte for termination.
Its `E2BIG` is the source of the argument-list wording.

```c
// src/libsystemd/sd-bus/sd-bus.c
if (l >= sizeof(b->sockaddr.un.sun_path)) /* We insist on NUL termination */
        return -E2BIG;
```

[private-socket]:
  https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/bus-util.c#L273-L286
[socket-address]:
  https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-bus/sd-bus.c#L787-L800

## Verification

Codex used `systemd 262 (262.2-1-arch)`.
The workstation's `/usr/include/sys/un.h` declares `char sun_path[108]`.
The directories were private scratch with links named `bus` and `systemd/private` to the same live endpoints.
Only the runtime directory spelling changed.
Each check read the same slice using this command.

```sh
# doc/troubleshooting/systemctl-user-reports-argument-list-too-long-for-a-long-runtime-directory.md
systemctl --user show app.slice --property=ControlGroup --value
```

- Runtime directories of 109 bytes failed on either side of a successful read with a 56-byte directory.
- A 91-byte directory gave a 107-byte private socket path and returned the control group.
- A 92-byte directory gave a 108-byte path and reproduced the diagnostic.

## Verified workarounds

Give the test a short private runtime directory.
The `systemd/private` link must point to the existing user manager when testing delegated scopes.
That grants the test access to that manager.
Use this with trusted tests only.
The 56-byte directory passed the real `cgroup_probe_tests` host check without starting a manager.

## What does not work

A valid `DBUS_SESSION_BUS_ADDRESS` was present in each failed control.
Changing command arguments or the build worker is unnecessary.
A short empty directory alone produced `No such file or directory`.

## Upstream filing artifact

Nothing to file.
The disposable test layout exceeded the documented local socket capacity.
This verifies the host setup only.
The archive can still fail if the tests embed files from the build machine.
