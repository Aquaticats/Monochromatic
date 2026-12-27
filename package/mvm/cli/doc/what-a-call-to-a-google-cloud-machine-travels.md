# What a call to a Google Cloud machine travels

`exec`,
`push` and `pull` on a Google Cloud machine share one SSH connection that stays open for a while,
so a call after the first takes little more than the round trip to the machine.
`shell` and `run-commit`'s streamed command still go through `gcloud compute ssh`.

## Where the seconds of a call went

One `mvm --backend gcloud exec <name> -- true` through `gcloud`,
split on 2026-12-24 by logging each `gcloud` start of two later calls to one machine in Montreal
(n2-highcpu-2,
spot),
on a loaded computer:

- Node and `mvm` starting:
  0.3 to 0.6 s.
- `gcloud config get-value project`:
  0.4 to 1.5 s.
- `gcloud compute zones list`:
  1.0 to 2.5 s.
- `gcloud compute instances list`,
  which finds the machine's zone:
  1.8 to 4.1 s.
- `gcloud compute ssh`:
  2.1 to 2.3 s.
  It asks for the instance and the project again,
  starts a second `gcloud` as the IAP tunnel,
  shakes hands over SSH and runs the command
  (`surface/compute/ssh.py` of Google Cloud SDK 596.0.1).

A later call needs none of the questions again,
nor a new tunnel or handshake.

## What the first call does

It asks for the project,
zones and machine as before,
then starts `ssh` itself with `ControlMaster=auto` and `ControlPersist` (`man ssh_config`),
with `gcloud compute start-iap-tunnel --listen-on-stdin` as `ProxyCommand`,
or the machine's external address on the `external-ip` route.
The managed key,
the known-hosts file,
`StrictHostKeyChecking=accept-new`
and the name the host key is recorded under are those `gcloud compute ssh --plain` used.
A machine made again under the same name has another instance number,
so its key is recorded anew and never taken for the old one.

## What a later call does

It finds the socket,
runs `true` over it with a bound of five seconds,
and sends its command.
It asks Google Cloud nothing.

- The socket stands in `$XDG_RUNTIME_DIR/mvm-gcloud-ssh`,
  used only when it is this account's and no one else may enter it,
  and short enough for a socket.
- The socket's name holds the machine's name and everything on this host that decides which machine a name reaches:
  `MVM_GCLOUD_PROJECT`,
  `MVM_GCLOUD_ZONES`,
  the network route,
  the data folder,
  every `CLOUDSDK_` variable and the active `gcloud` configuration.
- A command is sent once.
  It goes a second time only when OpenSSH says it never reached the server:
  `sshd` would open no more sessions on the connection,
  or the socket took no client.
- A connection that does not answer the `true` is stopped and made anew.
- The connection ends 60 s after its last call (`MVM_GCLOUD_CONNECTION_IDLE_SECONDS`),
  and at once when `mvm` deletes the machine,
  also while a run removes it after an interrupt:
  the `ssh -O` that ends it runs in a session of its own,
  and its failure does not end the removal.
  When something else deleted the machine,
  IAP closed the tunnel and the connection ended with it
  (seen once,
  2026-12-24).

## In which control group the connection stands

The `ssh` that holds the connection,
and its tunnel,
would otherwise stay in the control group of the call that opened them,
and systemd ends every process of a service's group as the service ends,
under whatever other program's command is travelling the connection then.
So where `systemd-run --user --scope` works,
the opening call starts `ssh` in a transient scope of its own,
`mvm-gcloud-ssh-<random>.scope`,
in the user manager's `app.slice`.
The connection still ends 60 s after its last call,
and the scope goes with it.
The scope is outside the caller's memory and processor limits.

Where `systemd-run` is missing,
no user manager answers it,
or it refuses,
the connection stays in the opening call's control group and the call works as before.
`systemd-run --scope` reaches the manager through `$XDG_RUNTIME_DIR/systemd`,
so a caller with another runtime folder gets no scope.
Whether a scope can be made is asked once per runtime folder
and remembered there for every process that follows.

Seen on 2026-12-24 on a real machine:
a transient user service opened the connection,
another call ran a command over it,
the service ended,
and the command ended with its own status and output;
75 s later no socket,
tunnel or scope was left.

## Where no connection can be kept

Without `XDG_RUNTIME_DIR`,
with a runtime folder that does not pass the checks,
or when `ssh` cannot open the connection,
the call goes through `gcloud compute ssh` or `scp` as before.

A security policy can keep `ssh` from making the socket.
The AppArmor `ssh` profile of `apparmor.d` does,
unless it is given:

```text
# /etc/apparmor.d/local/ssh
owner @{run}/user/@{uid}/mvm-gcloud-ssh/ rw,
owner @{run}/user/@{uid}/mvm-gcloud-ssh/* rwl -> @{run}/user/@{uid}/mvm-gcloud-ssh/*,
```

Without it each call succeeds,
prints a warning naming `unix_listener: cannot bind to path`,
and pays for one connection that is thrown away
(median 13.0 s against 11.0 s,
five calls each in turns,
2026-12-24).

## What it costs and gives up

- A process of `ssh` and one of `gcloud` stay for up to the idle time.
- The connection compresses everything it carries,
  so that `push` and `pull` stay compressed.
- A change at Google Cloud that `mvm` did not make is not looked for while the connection stands:
  a machine of the same name made in a second zone is not reported as two until the connection ends.
- A command whose connection dies under it ends with status 255 and may print no reason.
- A silent death is found by the five-second `true`,
  or after about 15 s by `ServerAliveInterval`.

## OpenSSH facts this rests on

Read from OpenSSH 10.6 on 2026-12-24,
each seen on a real call:

- With `ControlPersist`,
  what `ProxyCommand` writes on standard error is dropped unless `-v` is given
  (`ssh_proxy_connect` in `sshconnect.c`),
  so the opening connection passes `-v` to hear IAP say it does not know the instance yet.
- A client whose socket is gone says `Control socket "<path>" does not exist` only at `LogLevel=DEBUG1`,
  and one whose socket nobody listens on says `Control socket connect(<path>): Connection refused`.

## Measurements

One n2-highcpu-2 spot machine in Montreal,
2026-12-24,
computer loaded,
ten calls of each kind,
old and new taking turns.
The old way is the same build with `XDG_RUNTIME_DIR` empty.

- `exec -- true` before:
  median 7.4 s,
  slowest 19.6 s.
- `exec -- true` after:
  median 0.49 s,
  slowest 2.0 s.
- `push` of a six-byte file before:
  median 6.8 s,
  slowest 19.1 s.
- `push` of a six-byte file after:
  median 0.61 s,
  slowest 1.4 s.
- The first call,
  which opens the connection:
  4.9 s.
- Of a later call:
  Node and `mvm` starting 0.7 to 2.4 s under load by itself,
  `ssh` running `true` over the socket 0.05 s.
