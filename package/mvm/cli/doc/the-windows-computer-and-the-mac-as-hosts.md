# The Windows computer and the Mac as hosts

Three backends make machines on a host computer reached over SSH:
`windows-sandbox`,
`hyper-v` and `utm`.
No address stands in `mvm`:
the hosts file names the SSH aliases of the account's own SSH configuration.

Write `~/.config/mvm/hosts.jsonc` (`MVM_HOSTS_FILE` names another path) and list each alias with the backends it may be used for:

```jsonc
// file: ~/.config/mvm/hosts.jsonc
{
  "hosts": {
    "<ssh-alias-of-the-windows-computer>": { "backends": ["hyper-v", "windows-sandbox"] },
    "<ssh-alias-of-the-mac>": { "backends": ["utm"] }
  }
}
```

Without the file those three backends refuse with a line showing how to write it.
`auto` knows the `hyper-v` and `utm` hosts without naming one:
it asks them first for jobs no other place offers (a macOS image,
an Arm image,
a Windows image with `--screen on`),
and for the rest only when every cloud and this workstation refused.
A Windows image without `--screen on` still runs on this workstation,
which gives it a screen by default;
when Hyper-V passes a Windows screen job over,
the job goes on to this workstation with a line saying so,
and no cloud is asked for a screen.
A host that is off,
asleep,
unreachable or has no hosts file costs an `auto` create no time it would not spend anyway,
and never fails a create another place can do.
A host without free memory for the machine's size,
or already holding that name,
is passed over with a line saying so,
and the question ends its SSH call when its bound passes.
A failed host create ends a machine only when the host's own note proves this attempt made it;
otherwise the machine is left untouched and the record stays.
`mvm --backend auto list` asks only a host that a provider record here names,
so `mvm --backend hyper-v list` or `mvm --backend utm list` shows the rest.
The answer names the host place and why it was chosen,
and the provider record keeps the host alias so every follow-up call reaches it.
Name a host with `--host <ssh-alias>`;
where only one host offers the backend,
`--host` can be left out.
A host that does not answer names that host within a bounded moment and lets the other places list.
Before a call connects,
mvm asks every address of the host's name for a plain TCP connection at the same time,
and hands `ssh` the first that stands with `-o HostName=<address>` and a `-o HostKeyAlias` under which `ssh` looks up the same host key as without the change:
the configured `HostKeyAlias` when the account's configuration names one,
else the host name for port 22 and `[hostname]:port` for any other port.
An alias whose SSH configuration names `ProxyJump` or `ProxyCommand` is asked as before.
While no address stands,
mvm asks the name again within the call's bound,
with the IPv4-only answer beside the all-address one,
because a name can give only dead addresses on one look and a living one on the next.
mvm says that a host may be asleep only when none of its addresses answered.
`list` names only machines whose note stands in `mvm`'s own folder on the host,
with the computer that wrote the note;
each note is a file of its own in the `notes/` folder there,
named after its attempt,
written whole by a rename from a temporary file beside it,
and removed by that file name alone;
reading every note is one command on the host;
a damaged,
empty or unparsable note file is named in a warning and hides no other note;
an old single `notes.json` file is read once,
its notes moved to files of their own,
and removed;
a note carries the attempt identifier and the folder mvm chose for the attempt;
the maker's script on the host writes its own process number and start time into
that folder as its first act,
so clean-up reads them there,
ends that process or waits until it is gone,
and only then looks;
a note stays for the machine's whole life,
`making` before the maker returns and `ready` once it carries the machine's own identifier,
and goes only after a backend proves nothing of that identity remains.
The next `create` of a name first ends what an unfinished note names and removes the note only on proof nothing is left;
a ready note of that name refuses as a name in use.
The hold on the host still lets only one create run there at a time,
so two creates of one name cannot both pass that check.
`list` asks the backend once per host for the state of the machines its notes name.
`leftovers` names what lies in that folder without a note and removes nothing.
Everything else on the host is somebody's and is never listed,
counted or ended.
One kept SSH connection carries every call to a host,
its socket under `$XDG_RUNTIME_DIR/mvm-host-ssh`,
and it ends by itself after its idle time (`ControlPersist`).
When no connection stands,
a call of its own opens it in a transient user scope of its own (`systemd-run --user --scope`)
where the account's user manager answers,
so the connection outlives the program that asked for it and keeps carrying
other programs' calls when that program's service ends;
where no scope can be made
(no `systemd-run`,
no user manager,
or macOS) the opener starts as it did before.
Commands and copies only travel the connection,
never opening one themselves.
The `windows-sandbox` backend makes one sandbox at a time on the Windows host:
`create` starts it under an identity mvm chose through a temporary scheduled task in the signed-in session,
and makes the folder `C:\WinApp\work` in it,
where every command starts;
`exec`,
`push` and `pull` name that identity with `--expect-sandbox`,
and `destroy` ends exactly the sandbox the note names.
A sandbox already open is refused and touched in no way;
a create cut off in the middle leaves a note whose next clean-up ends exactly its sandbox.
What works on `windows-sandbox`:
`create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy`,
and the clean-up of a create cut off in the middle;
`destroy --all --no-enforce-one-round` ends only sandboxes whose note names this checkout.
An `exec` command in Windows Sandbox is waited for until it ends without any time limit.
Every other Windows Sandbox operation keeps its 120-second bound.
The real run on 2026-12-25 and what stayed on the host are in
`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`.
What does not work yet,
with the answer the command gives:

- `mvm --backend windows-sandbox screenshot sb-1 out.png` answers
  `screenshots are taken only of guests on this machine (--backend libvirt), machines under Hyper-V on the Windows computer (--backend hyper-v) and Windows machines under UTM on the Mac (--backend utm): a rented machine's screen is not reachable from here, and sb-1 was named on another backend`.
- `mvm --backend windows-sandbox run-commit -- true` answers
  `mvm run-commit runs on the aws, beam, gcloud, hyper-v, libvirt, utm and auto backends: select one with --backend aws, --backend beam, --backend gcloud, --backend hyper-v, --backend libvirt, --backend utm, --backend auto or MVM_BACKEND naming one of them`.
- `mvm --backend windows-sandbox create sb-1 --delete-after 20m` answers
  `--delete-after asks the provider to delete the machine after 20m whatever happens here, and the windows-sandbox backend's provider has no such setting, so nothing was created: drop --delete-after, or use --backend gcloud, whose Google Cloud Compute Engine machines carry --max-run-duration with --instance-termination-action=DELETE`.
- `mvm --backend windows-sandbox shell sb-1` answers
  `the windows-sandbox backend does not open a shell in a machine yet: hosts, their kept connection, notes, holds, list and leftovers stand ready first`.
