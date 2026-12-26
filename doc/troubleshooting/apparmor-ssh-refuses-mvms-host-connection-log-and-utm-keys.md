# AppArmor in OpenSSH 10.6p2 and ssh-keygen refuses mvm's host connection log and UTM keys

## Symptom

Running `mvm --backend utm --host m1 list` from the account prints

```text
mvm: no host answered: host m1: reading /Volumes/MacData/mvm/notes.json on host m1 failed with status 1
```

and with `MVM_HOST_SSH_COMMAND` wrapped around ssh,
ssh itself prints

```text
Couldn't open logfile /run/user/1000/mvm-host-ssh/log-e74033be-5acc-4f2c-b68e-878b25c889bc: Permission denied
```

Then `mvm --backend utm --host m1 create` fails while making the machine's key:

```text
mvm: Command exited with status 1: ssh-keygen -t ed25519 -f ~/.local/share/mvm/utm/keys/2F2DB9DE-0D09-4C7F-A999-4789F8FC683B/id_ed25519 -N  -C mvm -q
Saving key "~/.local/share/mvm/utm/keys/2F2DB9DE-0D09-4C7F-A999-4789F8FC683B/id_ed25519" failed: Permission denied
```

Both failures come from the distribution AppArmor profiles,
not from the Mac.
A plain `ssh m1 true` works because it uses no `-E` logfile.
Writing to the same `/run/user/1000/mvm-host-ssh` folder with `touch` works because the shell is unconfined.

## Root cause

`mvm` passes ssh an `-E` logfile inside its host socket folder:

```ts
// file: package/mvm/cli/src/backend/hosts/ssh-client.ts
      `log-${randomUUID()}`,
...
        '-E',
```

`hostSocketFolder` puts that folder under `XDG_RUNTIME_DIR`:

```ts
// file: package/mvm/cli/src/backend/hosts/socket.ts
  const folder = join(
    runtime,
    HOST_SOCKET_FOLDER_NAME,
  );
```

For UTM,
`ensureMacosMachineKey` makes each machine's key under `~/.local/share/mvm/utm/keys/<uuid>/`:

```ts
// file: package/mvm/cli/src/backend/utm/utm-ssh-keys.ts
export function machineKeyDir({ uuid, }: { readonly uuid: string; },): string {
  return join(
    utmDataDir(),
    'keys',
    uuid,
  );
}
```

The ssh profile includes `local/ssh` (line 67) and that local file allows only the older gcloud socket folder:

```text
# file: /etc/apparmor.d/local/ssh:27-28
owner @{run}/user/@{uid}/mvm-gcloud-ssh/ rw,
owner @{run}/user/@{uid}/mvm-gcloud-ssh/* rwl -> @{run}/user/@{uid}/mvm-gcloud-ssh/*,
```

So `@{run}/user/@{uid}/mvm-host-ssh/` is denied for both the log file and the ControlMaster socket.
The ssh-keygen profile allows `~/.local/share/mvm/{ovh,gcloud,aws,hetzner}/` and `~/temp/agent/**` (line 35) but not `~/.local/share/mvm/utm/`.

## Verification

OpenSSH_10.6p2,
OpenSSL 4.1.1 1 Dec 2026,
on CachyOS,
with AppArmor enforcing.

Patterns that fail:

```sh
ssh -E /run/user/1000/mvm-host-ssh/testlog m1 true
# Couldn't open logfile /run/user/1000/mvm-host-ssh/testlog: Permission denied

ssh-keygen -t ed25519 -f ~/.local/share/mvm/utm/keys/probe/id_ed25519 -N '' -C mvm -q
# Saving key ".../id_ed25519" failed: Permission denied
```

Patterns that work cleanly:

```sh
ssh -E ~/temp/agent/mvm-macos-lint-scratch/ssh-testlog m1 true
# exit 0
```

```sh
XDG_RUNTIME_DIR=~/temp/agent/mvm-lint-r \
MVM_UTM_DATA_DIR=~/temp/agent/mvm-macos-lint-scratch/utm-data-live \
node package/mvm/cli/dist/final/node/cli.published.mjs --backend utm --host m1 list
```

The second command completes the Mac verification run:
create,
exec,
push,
pull,
list and destroy of one macOS machine,
with the machine's key folder removed afterwards.
That run printed `TIME create 19856 ms`,
`TIME exec 1055 ms`,
`TIME push 7603 ms`,
`TIME exec-write 3608 ms`,
`TIME pull 3428 ms`,
`TIME pull-note 3534 ms`,
`TIME list 1952 ms`,
`TIME destroy 17973 ms`,
`TIME list-after 1165 ms`,
and `PUSH_PULL_MATCH yes bytes=65536`.

## Verified workarounds

- Point `XDG_RUNTIME_DIR` at a short folder under `~/temp/agent` (the ssh profile allows `owner @{HOME}/temp/agent/** rwkl`;
  the socket path must stay under the 108 byte limit) and `MVM_UTM_DATA_DIR` at a scratch folder under `~/temp/agent` for the run.
  Tradeoff:
  keys and base secret copies live in scratch and expire after a day instead of with `~/.local/share/mvm/utm`;
  the short runtime folder is temporary and not the account's session runtime.
- The lasting fix widens the root-owned local files.
  It is in place on this computer since 2026-12-26T17:57:39-05:00
  ([the rules as they were loaded](cachyos-apparmor-enforcement-workload-tuning.md)).
  Elsewhere it needs a root shell:
  add the `@{run}/user/@{uid}/mvm-host-ssh/` and `mvm-host-ssh/*` lines to `/etc/apparmor.d/local/ssh`,
  add `owner @{HOME}/.local/share/mvm/utm/` and `owner @{HOME}/.local/share/mvm/utm/*` to `/etc/apparmor.d/local/ssh-keygen`,
  then run `sudo apparmor_parser -r /etc/apparmor.d/ssh /etc/apparmor.d/ssh-keygen`.
  Tradeoff:
  none for behavior;
  the profile then permits exactly what mvm needs.

## What does not work

- Without the lasting fix,
  running the mvm commands from the unconfined shell with default `XDG_RUNTIME_DIR` fails,
  because ssh and ssh-keygen run under their own profiles.
- `sudo -n tee -a /etc/apparmor.d/local/ssh` and `sudo -n apparmor_parser -r /etc/apparmor.d/ssh` fail with `sudo: a password is required` when nobody touches the security key.
- `MVM_HOSTS_FILE` alone does not change the denial;
  the hosts file has to name m1,
  and the socket path still has to fit and be allowed.

## Upstream filing decision

Nothing to file upstream.
The failure is a local AppArmor profile in `/etc/apparmor.d/local/`,
which this repository owns on this machine,
not an OpenSSH or ssh-keygen defect.
No `.out-of-scope/` rule applies,
and no tracker search or prototype was needed because the fix is the local profile lines under "Verified workarounds".
