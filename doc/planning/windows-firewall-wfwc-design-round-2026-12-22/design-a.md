# Designs from Claude (A1, A2, A3)

The owner asked for several designs from each author.

## A1: wfwc talks about programs, and asks before you have to know

Author:
Claude (the session that built the current version).

### Idea

The person has a problem with a program,
not with a rule.
Every screen starts from programs by their own names,
answers in a sentence,
and ends with what can be done next as numbered choices.
Plain `wfwc` is usable by typing numbers and Enter;
commands are shortcuts to the same screens.

It refuses to:
show ids,
counts of Windows rules,
raw address ranges or Windows' own plumbing unless asked;
change anything without saying what,
in one sentence,
first.

### Screens

Question for the owner:
the numbered choices are line prompts,
not a full-screen interface.
"Commands only" was chosen over a full-screen view;
this needs a yes.

#### a) First time

```text
# wfwc
Your computer lets out only programs you have allowed.   Home Wi-Fi "BELL137"

Stopped in the last hour:
  1  Visual Studio Installer     could not reach the internet, 46 times
  2  Lenovo Vantage              could not reach the internet, 31 times

Type a number to deal with it, or
  a  a program cannot connect        b  someone cannot reach this computer
  c  what is allowed                 u  undo my last change        Enter  leave
>
```

#### b) A program cannot connect

```text
# wfwc why cargo
Cargo (Rust's package tool) is being stopped from reaching the internet.
Nothing has allowed it yet. It tried 1,511 times since 23:00.

  1  Allow Cargo, and its updates        (recommended)
  2  Allow only this copy of cargo.exe
  Enter  leave it stopped
>
```

#### c) A friend cannot reach a server here

```text
# wfwc why 25565
"Minecraft server" (java.exe) is waiting for visitors on port 25565.
Visitors are turned away: nothing lets them in.

  1  Let in computers on my home network     (recommended)
  2  Let in anyone who can reach me
  Enter  keep them out

Your router may also need to forward port 25565. wfwc cannot see or change the router.
```

#### d) Stop a program using the internet

```text
# wfwc stop "Acrobat"
Adobe Acrobat will not be able to use the internet. It can still open your files.
This covers its 7 programs and later updates.
  Enter  do it        n  cancel
Done. To reverse: wfwc undo
```

#### e) What was refused, and allow one

```text
# wfwc stopped
In the last hour:
  1  Visual Studio Installer   46 times   updates for Visual Studio
  2  Lenovo Vantage            31 times   PC maker's helper
  3  Other computers           14 times   pings from your router (normal)
Allow one by number, or Enter:
>
```

#### f) What is allowed, on a PC with 2400 rules

```text
# wfwc list
Allowed to use the internet, because you said so (23 programs and folders)
  Firefox, Steam, Git, Rust tools, JetBrains, ...          wfwc list all
Let in from your home network (2)
  Remote login (SSH), Minecraft server
Stopped by you (1)
  Adobe Acrobat
Windows and installed programs added 2,300 rules of their own.   wfwc list windows
```

#### g) Put it back

```text
# wfwc undo
Last change, 2 minutes ago:  stopped Adobe Acrobat.
  Enter  undo it      h  see earlier changes      n  cancel
Undone. Adobe Acrobat can use the internet again.
```

#### h) Cut off everything not allowed

```text
# wfwc lockdown
From now on only allowed programs get out. You have allowed 23.
These used the internet today and would be cut off:
  OneDrive, Zoom, Spotify
  1  Allow all three and lock down
  2  Lock down anyway
  Enter  cancel
If something stops working:  wfwc unlock
```

#### i) A typo and a wrong value

```text
# wfwc alow firefox
Did you mean "wfwc allow firefox"?  Enter yes, n no:

# wfwc allow 70000
70000 is not a port: ports are 1 to 65535. Type a port, a program's name or a folder.
```

#### j) Not administrator

```text
# wfwc stop Acrobat
Windows needs your permission to change the firewall. A permission window will open.
```

The change and its result appear in the same terminal afterwards.

#### k) An app updated into a new folder

```text
# wfwc why junie
Junie is allowed. It updated to version 4327.10 yesterday and is still allowed.
```

### Commands

`wfwc`,
`why <thing>`,
`allow <thing>`,
`stop <thing>`,
`list [all|windows]`,
`stopped`,
`undo`,
`lockdown`,
`unlock`,
and `wfwc more` for backup,
install,
service,
history,
scripts (`--json` on every answer).
`<thing>` is a program's name,
a file,
a folder or a port.

### Architecture

#### One concept: a permission

```rust
// model
struct Permission { subject: Subject, way: Way, from: Reach, networks: Networks, verdict: Verdict, origin: Origin }
enum Subject { App(AppId), Folder(PathBuf), File(PathBuf), Port(Port) }
enum Origin { You, Windows, Installer(String), Sandbox }
```

An `App` is a name plus how to find its programs again (publisher and product from the file's version
information,
plus the folder pattern),
which is what keeps k) true.

Windows rules are compiled output of permissions.
Rules others made are read as permissions with a different origin;
changing one is recorded and reversible.

#### Layers

- `model`:
  pure types and decisions (compile permissions to rules,
  judge traffic).
  No Windows calls.
- `windows`:
  one adapter per Windows thing (firewall,
  event logs,
  sockets,
  services,
  app names),
  behind traits.
- `app`:
  one function per scenario,
  taking the traits and returning a `Screen` value (headline,
  rows,
  choices).
- `cli`:
  clap,
  one renderer for `Screen` (terminal or JSON),
  one prompt loop.
  No other code prints.

#### Store and migration

`permissions.json` is the one list of what the person decided,
with a journal for undo.
`watches.json` entries become folder permissions;
wfwc rules with the same program become one permission.
Old files are kept beside the new one.

#### Testing

Each scenario is a test:
fake adapters in,
expected screen text out.
The screens in this file are the first ones.

### Hardest or uncertain

- Naming programs well:
  version information is missing or generic for some files.
  Measure on the real PC
  how many of the programs seen get a recognisable name.
- Recognising an update as the same app without trusting a lookalike;
  needs the publisher signature.
- Saying why something was stopped in one sentence when several Windows rules take part.
- Whether a permission window from Windows `sudo` keeps output in the same terminal;
  prototype first.

## A2: the inbox

### Idea

Nobody studies a firewall;
they react when something stops working.
So `wfwc` is an inbox of requests:
the background service turns each refusal into one item per program,
and a Windows notification says so as it happens.
The person answers yes or no,
once per program.
There is almost nothing else to learn.
It refuses to offer rules,
ports or profiles as concepts;
everything is "a program asked".

### Screens

```text
# a) wfwc
3 programs are waiting for your answer.
  1  Cargo             wants to reach the internet       since 23:00
  2  Lenovo Vantage    wants to reach the internet       since 22:10
  3  Minecraft server  wants to accept visitors          just now
Number, then y or n. Enter leaves them waiting (they stay stopped).

# b) answer item 1          c) item 3 asks: y = home network, "y!" = anyone
> 1y
Cargo is allowed. Its updates are too.

# d) wfwc stop Acrobat
Acrobat will stay offline.

# e) is screen a).           f) wfwc answers
You said yes to 23 programs and no to 1.    wfwc answers all

# g) wfwc undo
Take back "yes to Cargo" from 2 minutes ago?  Enter yes

# h) wfwc ask-about-everything
From now on new programs wait for your answer before reaching the internet.

# i) wfwc alow
There is no "alow". You can type a number, or: stop, answers, undo.

# j) the notification's Yes button asks Windows for permission itself.
# k) an update of an answered program raises no question; it is listed under "updated".
```

### Commands and architecture

`wfwc`,
`stop`,
`answers`,
`undo`,
`ask-about-everything`,
`stop-asking`.
The service owns the model:
a queue of questions and a list of answers;
the command only reads and answers over the pipe.
No administrator prompt per command,
which is also a new attack surface to review.

Loses:
diagnosis of inbound problems before anything was refused,
ports,
and fine control.
Question for the owner:
notifications are a graphical element beside "commands only".

## A3: one editable list

### Idea

The whole firewall,
as the person cares about it,
is one short text file they can read.
`wfwc edit` opens it;
saving shows the difference in sentences and applies it.

### Screens

```text
# a) wfwc
Your list is applied. 2 programs were stopped today that are not in it:  wfwc stopped

# the list (wfwc edit)
may use the internet:
    Firefox
    Steam
    Cargo            # add a line, save, done
may be reached from home:
    SSH
must stay offline:
    Adobe Acrobat
everything else: stopped

# on save
Changes:  + Cargo may use the internet
Apply? Enter yes

# b) c) wfwc why cargo | why 25565   prints the reason and the line to add
# d) add a line under "must stay offline"      e) wfwc stopped prints lines ready to paste
# f) wfwc edit                                  g) wfwc undo restores the previous list
# h) set "everything else: stopped"; save shows who gets cut off
# i) line 4: no program called "Fierfox". Did you mean Firefox? The file is not applied.
# j) Windows asks permission when applying        k) names, not paths, so updates stay covered
```

### Commands and architecture

`wfwc`,
`edit`,
`why`,
`stopped`,
`undo`.
Model:
parse file,
compile to Windows rules,
diff,
apply.
The smallest code of the three,
trivially testable,
and the file is the backup.

Loses:
guidance for someone who has never edited a file;
rules other programs make are outside the list.

## Which of mine

A1 with A2's "one question per program" as its first screen.
A2 alone cannot answer "why can't my friend connect" before anything is refused;
A3 asks a non-technical person to edit a file,
which the audience in the feedback would not do.
