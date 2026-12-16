# `beam vm new` without `--no-ssh` fails under this workstation's AppArmor profile

## What you see

On this workstation, a create without `--no-ssh` fails before any machine is made.
Measured 2026-12-15T19:29:54-05:00 with `beam-client` 0.2.245:

```text
$ ~/.local/bin/beam --no-input vm new --cpu 1 --memory 1024 --cpu-tier spot --no-desktop --ttl 60 mb-ssh-probe
Creating VM...
Saving key "/home/user/.beam/ssh/tmpl99zgu9_/identity" failed: Permission denied
✗ Creating VM (64ms)
Error: Unable to prepare VM SSH identity at /home/user/.beam/ssh/vm_ed25519: ssh-keygen failed
```

Exit status was 1, and `beam vm list` held no machine of the new name afterwards.
The saved output is `keep/beam-vm-new-without-no-ssh-apparmor-refusal-2026-12-16.log` in this run's scratch folder.

## Why it happened

The command prepares an SSH identity before it sends the create request.
In the installed `beam-client` 0.2.245,
`~/.local/share/uv/tools/beam-client/lib/python3.13/site-packages/beta9/abstractions/vm/__init__.py`:

```python
def identity() -> Path:
    """One local SSH identity; private key never leaves this machine."""
    path = get_settings().config_path.parent / "ssh" / "vm_ed25519"
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    ...
            if not path.exists():
                subprocess.run(
                    [
                        "ssh-keygen",
                        ...
                        "-f",
                        str(temporary),
                    ],
                    ...
```

and the `--no-ssh` option sets `ssh=False` in the request
(`beta9/cli/vm.py:424`, `ssh=False if no_ssh else None`), while a call that omits
`--no-ssh` leaves SSH enabled and calls `public_key()` (`public_key()` calls
`identity()` at `__init__.py:119-120`).
This workstation's AppArmor profile refuses `ssh-keygen` writing below
`~/.beam/ssh/`, so the command exits 1 before any provider request.
It is this workstation's profile causing the failure, not a Beam service error.

## What the mvm backend does

`package/mvm/cli/src/backend/beam/create.ts` passes `--no-ssh` and `--no-desktop`
to every `beam vm new` it runs, so it never reaches `ssh-keygen` here.
`mvm --backend beam exec`, `push` and `pull` use `beam vm exec` (commands and
base64 over standard input and output), so no part of exec, file transfer, list
or destroy needs SSH either.
`mvm --backend beam shell` is refused because an interactive shell would need SSH,
which the `--no-ssh` create disables.

## Verified workarounds

- Use `--no-ssh` when calling `beam vm new` directly; the create answers and
  makes the machine. Measured on the same day: the first live `mvm --backend beam`
  create with `--no-ssh` made a spot machine in 1.73 s and destroyed it.
- Move files through `beam vm exec` rather than `beam vm scp`: `beam vm scp`
  reaches the machine over SSH (`beta9/cli/vm.py:1262` calls `scp` with the SSH
  options), and `_ssh_options` raises `SSH was disabled for this VM` at
  `beta9/cli/vm.py:1212-1213` when the spec's `ssh` is false.

Tradeoff: a machine made with `--no-ssh` cannot use `beam vm ssh` or `beam vm scp`;
an SSH session or `beam vm scp` is available only on a host whose profile permits
`ssh-keygen` below `~/.beam/ssh/`, or with a machine created without `--no-ssh`.

## What does not work

- `beam vm new` without `--no-ssh` on this workstation: refused by AppArmor before
  the create, with the error above.
- `beam vm scp` against a machine made with `--no-ssh`: fails with
  `Error: SSH was disabled for this VM`.
- `ssh-keygen` below `~/.beam/ssh` from this run: not attempted past the refusal
  above, because a run may not widen a profile or route around it.

## Upstream filing decision

Nothing to add upstream.
The failure is this workstation's AppArmor profile refusing a write below
`~/.beam/ssh/`, not a defect in `beam-client`; a host without that profile writes
its SSH identity normally.
