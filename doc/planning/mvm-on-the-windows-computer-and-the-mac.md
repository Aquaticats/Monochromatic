# `mvm` on the Windows computer and the Mac

**Written by Claude**,
2026-12-25,
first version,
a proposal.
The owner has answered which computers,
which programs and which guests
([answers](../decision/owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md));
nobody has accepted this design yet.
What was tried,
with commands and times,
stands in [the evidence](mvm-on-the-windows-computer-and-the-mac-evidence.md).

## What it is for

Machines that no other provider of `mvm` offers:
Windows with a screen on a computer that is not this one,
macOS,
and Linux and Windows for Arm.
And two more computers when this one and the clouds are full.

## What is settled

- **Windows computer:**
  Windows Sandbox with Microsoft's `winapp`,
  in the signed-in session,
  minimized;
  Hyper-V machines beside it,
  with Linux and with Windows.
- **Mac:**
  UTM first,
  then what UTM is built from,
  a program of our own only for what is left open;
  guests are Linux,
  macOS and Windows for Arm.
- **What holds for every provider:**
  only what `mvm` made is ever ended;
  a machine goes as soon as it is idle;
  a deadline ends it even when this computer is off;
  containers before machines where a container can do the job.

## A host

New is one notion:
a **host**,
a computer reached over SSH on which `mvm` makes machines.
It is the alias of the account's own SSH configuration (`x13-win`,
`m1`);
no address stands anywhere in `mvm`.

- Three backends use one:
  `windows-sandbox`,
  `hyper-v` and `utm`.
- `mvm --backend hyper-v --host x13-win create …`.
  Where only one host offers the backend,
  `--host` can be left out.
- `~/.config/mvm/hosts.jsonc` names the hosts and what each may be used for.
  Without the file the three backends refuse with a line that shows how to write it.
- One SSH connection stays open for a while and carries the next calls,
  as for machines at Google.
- The host is asked for its free memory and its load before a machine is made there.
  A machine that would take more than half of what is free is refused with the numbers.

## Machines on the Windows computer

### Windows Sandbox

The quickest single Windows machine:
one at a time,
gone without a trace.

- **Make:**
  a scheduled task in the signed-in session starts `winapp` and is removed again;
  the window is minimized as soon as it appears.
  `winapp` has to lie in a folder from which the firewall lets programs connect;
  [from any other it waits a minute and fails](../troubleshooting/winapp-target-sandbox-stops-after-sixty-seconds-when-the-host-firewall-blocks-it.md),
  and an install through `winget` does not put it into one.
  Which folder is one of the owner's questions.
- **Commands,
  both streams,
  exit code,
  files both ways,
  a picture of the screen:**
  `winapp target exec`,
  `push`,
  `pull`,
  `screenshot`.
  Each took under a second once the sandbox stood,
  the picture two.
- **Network off:**
  a sandbox started with `wsb` and a configuration;
  `winapp` then cannot reach it,
  so commands go through `wsb exec` and a shared folder.
- **A sandbox that is open already** is somebody's:
  `create` says that the place is taken and touches nothing.

### Hyper-V

For several machines at once,
for machines that stay,
and for Linux.

- **Bases:**
  one finished disk for each system,
  made once and never started again.
  A machine is a child disk on top of it:
  about a second to make,
  Linux answers after 8 seconds,
  Windows after 33.
- **Windows inside:**
  PowerShell Direct,
  which goes through Hyper-V itself and works with the network off.
- **Linux inside:**
  SSH.
  The firewall there keeps the SSH programs from reaching the machines,
  so the way in is one of the owner's questions.
- **Picture of the screen:**
  Hyper-V's own thumbnail,
  which works from the first second of an installation.
- **Whose machine it is:**
  a mark in the machine's notes and a file with its identity,
  both needed.
  A machine without them is never listed,
  counted or ended,
  whatever its name.
- **Its end:**
  a scheduled task on that computer,
  made with the machine and gone with it,
  ends the machine at its deadline.
  In the trial it did so after the connection had closed.

## Machines on the Mac

Apple's virtualization has no program of its own,
and UTM's commands need a permission given at the screen,
somebody signed in,
and put copies on the internal disk.
So a small program of ours (about 300 lines of Swift,
signed on the Mac itself) calls Apple's framework,
and does only what UTM cannot do unattended:
make,
install,
copy,
start,
end at the deadline.

- **The machine's folder has UTM's form.**
  UTM can open the same machine when a person wants to see its window.
  Whether UTM accepts the folder for macOS is still to be shown:
  its scripting hung in the trial.
- **Everything lies on the external drive,**
  below one folder of `mvm`.
- **Linux:**
  a cloud image and SSH.
- **macOS:**
  Apple's installer (24 GB,
  19 minutes to load) is removed once the base stands;
  the base takes 27 GB;
  a copy takes a fiftieth of a second and gets an identity of its own.
  No click was needed.
  Apple allows two macOS machines at once.
- **Windows for Arm:**
  QEMU,
  as UTM uses it.
  Its trial still runs.
- **One machine at a time:**
  16 GB of memory leave no room for a second one beside the owner's work.
- **Picture of the screen:**
  not for macOS without a window;
  `mvm` says so instead of returning a black picture.

## What it does not do

- It changes no setting of either computer,
  adds no firewall rule,
  answers no dialog,
  and restarts nothing.
- On the Windows computer it brings `winapp` and nothing else;
  on the Mac its small program.
- `run-commit` comes last:
  for Linux and macOS guests the script of today fits,
  Windows needs one of its own.

## What the owner decides

### When `auto` may pick these computers

They cost nothing,
so by price alone every job would go there first.
They are also the computers the owner works on.

- **A:
  only for what nobody else offers** (macOS,
  a Windows screen,
  Arm).
  For it:
  they stay quiet unless they are needed.
  Against it:
  they idle while a cloud is paid for a Linux job.
- **B:
  only when a call names them.**
  For it:
  nothing ever starts there by itself.
  Against it:
  a job for macOS fails until somebody names the Mac.
- **C:
  like any other place,
  at price zero.**
  For it:
  the cheapest.
  Against it:
  dozens of agents would fill a laptop and a Mac with 16 GB.

Ranking:
A > B > C,
because A finds the only place for a macOS job by itself,
which B does not,
and B still keeps the computers usable for their owner,
which C does not.

### From which folder `winapp` may connect on the Windows computer

The firewall there refuses every program that lies in a folder nobody has allowed.
`winapp` talks to its sandbox over the network,
so it needs an allowed one.

- **A:
  the owner allows one folder of `mvm`'s** (one `wfwc allow`),
  and `mvm` keeps `winapp` there.
  For it:
  the permission says what it is for.
  Against it:
  whatever lies in that folder may connect anywhere.
- **B:
  `mvm` puts `winapp` into a folder that is allowed already.**
  For it:
  no change at the firewall;
  the trial worked so.
  Against it:
  it uses a permission that was given for something else.
- **C:
  without `winapp`:**
  `wsb` and a small helper of ours in a shared folder.
  For it:
  no connection at all.
  Against it:
  commands,
  streams,
  files and pictures have to be built anew,
  and the owner asked for `winapp`.

Ranking:
A > B > C,
because A asks for exactly what is needed while B borrows it,
and B still gives the tool the owner chose,
which C does not.

### How `mvm` reaches Linux machines under Hyper-V

- **A:
  around the firewall,
  without a change.**
  First to be tried:
  `hvc ssh`,
  which comes with Windows and goes through Hyper-V instead of the network.
  If it does not work,
  a small relay in PowerShell,
  which worked in the trial.
  Against it:
  one more part that can fail.
- **B:
  the owner allows `ssh.exe` and `sshd-session.exe` to connect out.**
  For it:
  plain SSH,
  nothing of ours in between.
  Against it:
  these programs may then connect anywhere,
  for everybody who uses them.

Ranking:
A > B,
because it needs nothing from the owner and opens nothing.

### Whether UTM or our small program makes the machines on the Mac

- **A:
  our program makes and runs them;
  UTM opens them when somebody wants to look.**
  For it:
  no click,
  nobody has to be signed in,
  nothing on the internal disk.
  Against it:
  about 300 lines of Swift that are ours to keep.
- **B:
  UTM does all it can.**
  For it:
  less of our own.
  Against it:
  a permission at the screen,
  a session that must stay signed in,
  copies on the internal disk,
  and one unanswered dialog stops every machine,
  as it did in the trial.

Ranking:
A > B,
because in the trial A made a macOS machine from nothing while B waited for a click.

## The order of the work

Each line is a task of its own,
with tests against stand-ins for the host's programs and one real run:

1.  Hosts:
    the file,
    the kept connection,
    `list` and `leftovers` by mark,
    the refusal when memory is short.
2.  Hyper-V with Windows machines:
    base,
    child,
    commands,
    files,
    picture,
    deadline.
3.  Hyper-V with Linux machines:
    the way in,
    then the same.
4.  Windows Sandbox.
5.  The Mac's program:
    Linux first.
6.  The Mac:
    macOS.
7.  The Mac:
    Windows for Arm.
8.  Development tools in the bases,
    then `run-commit`.
9.  `auto` knows the hosts,
    as the owner decides.

## Rounds

- 2026-12-25,
  first version,
  after eight trials.
