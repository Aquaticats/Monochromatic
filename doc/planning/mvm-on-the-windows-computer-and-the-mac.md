# `mvm` on the Windows computer and the Mac

**Written by Claude**,
2026-12-25,
second version,
a proposal.
The owner has answered which computers,
which programs and which guests
([answers](../decision/owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md));
nobody has accepted this design yet.
What was tried,
with commands and times,
stands in [the evidence](mvm-on-the-windows-computer-and-the-mac-evidence.md).
A reader of another vendor (DeepSeek) went through the first version the same night;
"What the first version had wrong" names what it found.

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
  When it breaks,
  the guest's command goes on;
  `mvm` says so and never takes the broken connection for the command's result.

### One maker at a time

- A host is held while a machine is made on it,
  so two agents who ask together do not both get the last memory.
- What counts is memory that programs could have:
  free,
  plus what the system would give back.
  Free memory alone is nearly nothing on a healthy Mac.
- A machine that would take more than half of that is refused,
  with the numbers.

### Whose machine it is

- **Before** a machine is made,
  `mvm` writes down on the host that it is about to make it,
  with the identity it will have.
  A connection that breaks in the middle leaves a note with half a machine,
  not a machine nobody knows.
- The next `create` of that name clears up after such a note first.
- A connection that ends does not end the making:
  on the Windows computer `New-VM` went on,
  so there was a disk without a machine at first,
  and a whole machine three seconds later.
  The clean-up therefore ends the maker's process on the host first,
  or waits until it is gone,
  and only then looks for what is left.
- Hyper-V gives a machine's identifier with `New-VM`,
  and its notes field can be written only after that.
  What is known before is the folder `mvm` chose for the attempt:
  a machine whose files lie in it is this attempt's,
  whatever its name is by then.
- `leftovers` names what lies in `mvm`'s own folder without a note,
  and ends nothing.
- Everything else on the host is somebody's:
  never listed,
  never counted,
  never ended,
  whatever its name.
- `destroy --all` ends what this checkout made,
  not what another agent made there.

### Its end

- A timer **on the host** ends a machine at its deadline,
  so this computer may be off.
- On the Windows computer that is a scheduled task,
  made with the machine and gone with it.
  It also runs on battery,
  and catches up when the computer slept through the moment.
- On the Mac the program that runs the machine watches its own clock.
- A restart of the host ends every machine on it.
  `list` then says so,
  instead of showing nothing.

## Machines on the Windows computer

### Windows Sandbox

The quickest single Windows machine:
one at a time.

- **Make:**
  a scheduled task in the signed-in session starts the sandbox with `wsb start` under an identity `mvm` chose,
  and every `winapp` call names that identity (`--expect-sandbox`).
  Without it `winapp` takes over whatever sandbox is open,
  also one the owner opened,
  and changes it.
- **A sandbox that is open already** is somebody's:
  `create` says that the place is taken and touches nothing.
- **Commands,
  both streams,
  exit code,
  files both ways,
  a picture of the screen:**
  `winapp`.
  The first call takes about 19 seconds,
  later ones under a second,
  a picture two.
- `winapp` opens a window and has no option against it;
  `mvm` minimizes it at once.
- **Network off:**
  `winapp` cannot reach such a sandbox.
  `wsb` alone gives exit codes and files,
  no streams and no picture;
  `mvm` says that before it makes one.
- **End:**
  the sandbox,
  the helper programs it left on the host,
  the shared folders and `winapp`'s own folder.
- It needs somebody signed in.
  A locked screen is still to be tried.

### Hyper-V

For several machines at once,
for machines that stay,
and for Linux.

- **Bases:**
  one finished disk for each system,
  write-protected and never started again:
  a change to it would destroy every machine on top.
  A machine is a child disk,
  made in one to four seconds;
  Linux answers after 8 seconds,
  Windows after 33.
  Several run at once on one base,
  none sees another's data,
  and the base stays the same bit for bit
  ([the trial](mvm-on-the-windows-computer-and-the-mac-evidence.md#two-linux-machines-on-one-hyper-v-base)).
  Hyper-V itself refuses a machine made directly on the write-protected base,
  and refuses to delete the base while a child runs.
- **Test Windows has a clock.**
  The Windows here is Microsoft's evaluation edition,
  for testing:
  it wants to be activated over the network within 10 days and works for 180.
  After that it shuts itself down every hour,
  and a copy inherits the clock.
  So the base keeps the date it was made,
  `create` renews one older than 30 days,
  and refuses one that has run out.
- **Windows inside:**
  PowerShell Direct,
  which goes through Hyper-V itself and works with the network off.
- **Linux inside:**
  SSH through a small relay in PowerShell on the host,
  as in the trial.
  `hvc ssh`,
  Microsoft's way without a network,
  does not work with the Ubuntu we use unless the base is prepared for it;
  it can replace the relay later.
- **Picture of the screen:**
  Hyper-V's own thumbnail,
  which works from the first second of an installation.
  For a Linux machine without a screen it shows the text console.
- **Without a network:**
  the console of a Linux machine is a named pipe on its first serial port,
  which needs nothing prepared in the image.

## Machines on the Mac

UTM does what it can,
and a small program of ours the rest,
as the owner decided on 2026-12-25.
Since the owner gave the permission at the screen that evening,
UTM takes commands over SSH
([the trial](mvm-on-the-windows-computer-and-the-mac-evidence.md#utm-by-command-with-the-permission-given)).

- **UTM:**
  list,
  start without a window,
  address,
  stop,
  and delete with the files,
  for Linux machines that stand in its list.
- **Ours for Linux:**
  the machine's folder on the external drive,
  its entry in UTM's list,
  copies with an identity of their own,
  the deadline,
  and what a cut-off create left.
  UTM's own create and copy always write to the internal disk.
- **SSH for Linux and macOS:**
  commands and files;
  UTM has neither for machines on Apple's framework.
- **Ours for macOS and Windows for Arm:**
  the start too,
  with Apple's framework and with UTM's QEMU,
  because UTM opens a window for macOS.
- **A question at the screen stops every UTM command until somebody answers it.**
  macOS asks once for each program that is new to it.
  `mvm` therefore calls UTM only in the ways that were allowed:
  over SSH,
  and from a launch agent that names `utmctl` itself and no program of ours.
  A command to UTM that does not come back within its time says that a question may stand at the screen,
  and nothing answers it by itself.

- **Everything lies on the external drive,**
  below one folder of `mvm`.
  When the drive is not there,
  `mvm` says so and makes nothing on the internal disk.
- **One starter for each machine:**
  a Linux machine is started by UTM only,
  a macOS or Windows machine by our program only,
  which holds the machine's folder while it runs and refuses a second start.
  UTM is not given such a folder:
  two programs on one disk destroy it.
- **To look at a machine,**
  the program opens a window of its own when somebody is signed in.
  That is also the way to a picture of a macOS screen,
  which does not exist without a window.
- **Linux:**
  a cloud image and SSH.
  A machine answers nine seconds after its start,
  and a copy is made in less than a tenth of a second,
  also while the first one runs.
  The base must not tie its network to one hardware address,
  or a copy gets no address.
  UTM needs somebody signed in.
- **macOS:**
  the installer (24 GB) takes 19 minutes to load and 8 to install,
  and is removed once the base stands;
  the base takes 27 GB.
  A copy takes a fiftieth of a second,
  and then gets an identity of its own.
  No click was needed,
  but somebody was signed in;
  whether it works without is not known.
  Apple allows two macOS machines at once,
  for testing and development.
- **Windows for Arm:**
  UTM's QEMU,
  started by our program,
  with SSH inside;
  a copy answers after 19 seconds,
  and QEMU gives the picture of the screen without a window.
  The installer comes from Microsoft and is checked against Microsoft's checksum.
  `mvm` activates nothing:
  whether a licence covers such machines is for the owner to say.
  Installing it without a click is still to be shown.
- **One machine at a time,**
  because 16 GB of memory are shared with the owner's work.

## Passwords and keys

- Each base gets a password and a key of its own,
  made on the host and readable by the owner's account alone.
  The fixed password in `mvm`'s installation files for local Windows guests is not used here:
  it is public.
- Machines made from a base get a new key;
  `mvm` holds it here beside the keys of the other providers.

## What it does not do

- It changes no setting of either computer,
  adds no firewall rule,
  answers no dialog,
  and restarts nothing.
- On the Windows computer it brings `winapp` and nothing else;
  on the Mac its small program.
- `run-commit` comes last,
  and needs work for each system:
  the script of today uses programs macOS does not have,
  and tools built for another processor than the Mac's.

## What the owner decides

The owner answered all three on 2026-12-25
([the answers](../decision/owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md#when-auto-may-pick-them-the-firewall-and-what-makes-the-machines-on-the-mac)):
A for `auto`;
for the firewall whatever `winapp` needs,
which a session may allow itself with `wfwc` over SSH;
and B for the Mac,
UTM with our program for the rest,
against the ranking given here.
The options stay as they were put.

### When `auto` may pick these computers

They cost nothing,
so by price alone every job would go there first.
They are also the computers the owner works on.

- **A:
  for what nobody else offers (macOS,
  a Windows screen,
  Arm),
  and for the rest only when this computer and every cloud are full.**
  For it:
  they stay quiet as long as there is another place,
  and no job fails for want of one.
  Against it:
  on a full night they do get work.
- **B:
  only for what nobody else offers.**
  For it:
  quieter still.
  Against it:
  on a full night jobs wait while two computers idle.
- **C:
  only when a call names them.**
  For it:
  nothing ever starts there by itself.
  Against it:
  a job for macOS fails until somebody names the Mac.
- **D:
  like any other place,
  at price zero.**
  For it:
  the cheapest.
  Against it:
  dozens of agents would fill a laptop and a Mac with 16 GB.

Ranking:
A > B > C > D,
because A uses them exactly when nothing else is left while B lets jobs wait,
B finds the only place for a macOS job by itself which C does not,
and C still keeps the computers usable for their owner which D does not.

### What `winapp` may do at the firewall of the Windows computer

The firewall there refuses every program nobody has allowed.
`winapp` talks to its sandbox over the network.
From a folder that is not allowed
[it waits a minute and fails](../troubleshooting/winapp-target-sandbox-stops-after-sixty-seconds-when-the-host-firewall-blocks-it.md),
and an install through `winget` does not help.

- **A:
  the owner allows this one program** (`wfwc allow` with its path in `mvm`'s folder).
  For it:
  nothing else gets a permission.
  Against it:
  one command by hand.
- **B:
  the owner allows `mvm`'s folder there.**
  For it:
  later helpers of `mvm` would be covered.
  Against it:
  whatever lies in that folder may connect anywhere.
- **C:
  `mvm` puts `winapp` into a folder that is allowed already.**
  For it:
  no change at the firewall;
  the trial worked so.
  Against it:
  it uses a permission that was given for something else.
- **D:
  without `winapp`:**
  `wsb` and a helper of ours in a shared folder.
  For it:
  no connection at all.
  Against it:
  streams and pictures have to be built anew,
  and the owner asked for `winapp`.

Ranking:
A > B > C > D,
because A opens the least,
B at least says what it is for while C borrows,
and C still gives the tool the owner chose which D does not.

### Whether UTM or our small program makes the machines on the Mac

- **A:
  our program drives Apple's framework and UTM's QEMU.**
  For it:
  no click,
  nothing on the internal disk,
  one place that knows which machine runs.
  Against it:
  a few hundred lines of Swift that are ours to keep.
- **B:
  UTM does all it can,
  our program the rest.**
  For it:
  less of our own;
  machines show up in UTM's window.
  Against it:
  a permission at the screen for making machines,
  copies on the internal disk that must be moved,
  two programs that both start machines,
  and one unanswered dialog stops everything,
  as it did in the trial.

Ranking:
A > B,
because in the trial A made a macOS machine from nothing while B stood still for hours behind one dialog.
What A gives up is that UTM's window shows the machines.

## The order of the work

Each line is a task of its own,
with tests against stand-ins for the host's programs and one real run:

1.  Hosts:
    the file,
    the kept connection,
    the note before a machine,
    the hold while one is made,
    `list` and `leftovers`.
2.  Hyper-V with Windows machines:
    two children of one base first,
    then base,
    commands,
    files,
    picture.
3.  The end by a timer on the Windows computer,
    slept-through and on battery.
4.  Hyper-V with Linux machines through the relay.
5.  Windows Sandbox,
    with a sandbox of somebody else open beside it.
6.  The Mac's program:
    Linux first,
    with the lock against a second start.
7.  The Mac:
    macOS.
8.  The Mac:
    Windows for Arm.
9.  Development tools in the bases,
    then `run-commit` for each system.
    The Linux base on the Mac now bakes the shared dev-tools recipe for Arm,
    uses an old base while a fresh one is baked beside it in its own folder and background unit,
    leaves the old base once no machine stands on it,
    waits only for a missing,
    damaged or other-recipe base,
    and `mvm --backend utm run-commit` uses the Arm manifest;
    where its time went is in [the evidence](mvm-on-the-windows-computer-and-the-mac-evidence.md#dev-tools-in-the-linux-base-on-the-mac).
10. `auto` knows the hosts,
    as the owner decides:
    it asks hyper-v and utm places only for jobs no cloud or local machine offers (macOS,
    Arm,
    a Windows image with `--screen on`)
    and for overflow only when every cloud and this workstation refused for lack of room;
    a Windows image alone does not ask a host,
    because this workstation's Windows guest has a screen by default;
    a Windows screen job that Hyper-V does not take (off,
    unreachable,
    short of memory or already holding the name) goes on to this workstation with a line saying so,
    and no cloud is asked for a screen;
    a host that is off,
    asleep,
    unreachable,
    whose question failed or that has no hosts file costs no create time and never fails a create another place can do;
    the question ends its SSH child when its bound passes;
    a host without memory for the size or already holding the name is passed over with a line saying so;
    a failed host create ends a machine only when the host's own note proves this attempt made it,
    otherwise the machine stays untouched and the record stays;
    `auto list` asks only a host a record here names;
    the answer names the place and why it was chosen;
    the provider record carries the host alias,
    so every follow-up call reaches it.

## Still to be tried

- The sandbox behind a locked screen.
- macOS machines with nobody signed in.
- A deadline that falls into the computer's sleep.

## What the first version had wrong

- It promised that an open sandbox of the owner is left alone,
  while `winapp` takes one over unless told which it may use.
- It did not know that the evaluation edition runs out.
- It said that UTM can open a machine our program also runs.
- It let a machine whose making was cut off belong to nobody,
  for ever.
- It counted only free memory,
  and let two agents count the same.
- It put `hvc ssh` first,
  which does not work with our Ubuntu as it is.
- It said that nobody has to be signed in at the Mac,
  which was shown for Linux only.
- It said that today's `run-commit` fits macOS and the Mac's Linux.
- Two questions to the owner lacked their best option:
  spilling over when all is full,
  and a permission for the one program.

## Rounds

- 2026-12-25 04:19,
  first version,
  after eight trials.
- 2026-12-25 04:40,
  second version,
  after the reading by DeepSeek.
- 2026-12-27 01:55,
  the Linux Hyper-V base now carries the repository's dev tools from the shared recipe,
  names and records its recipe digest,
  is baked anew after one day or a recipe change beside a run,
  and its old disk goes once no child stands on it;
  measurements and the real run are in the evidence page.
