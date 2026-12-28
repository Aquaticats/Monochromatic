# The first version of the secret store

## Status

The owner said on 2026-12-24:
"Build it.
Make your own choices.
I'll bring things up if I'm unsatisfied with your choices once I actually use it."
And right after that:
"systemd-only first."

Everything under "Choices" was chosen by Claude on that authority,
unless a line says the owner decided it.
Any of it can be changed after use.

The first version was finished on 2026-12-25.
The owner first used it on 2026-12-26,
with a real key and the test that
[finds prose which says the same thing twice](../planning/finding-prose-that-says-the-same-thing-twice.md).
Before that it ran on CachyOS,
Fedora 43 and 45,
and Ubuntu 24.04 with made-up keys
([what it did there](../planning/the-secret-store-without-sops-evidence/README.md)).
The first steps for the owner are in
[`HANDOVER.first-use-on-your-computer.md`](../../package/secret-store/cli/HANDOVER.first-use-on-your-computer.md).
sops and everything that uses it stay until the owner is content with this.
The trials behind it are in
[the planning page](../planning/the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md).

## What it is for

It replaces sops as the place for secrets on the owner's computer,
so that one secret can be read,
changed or removed without opening the others,
and so that programs do not hold the real value where that can be avoided.

## Choices

### Shape

- One Rust program,
  `secret`,
  in `package/secret-store/cli`.
  The owner chose Rust and the name.
- Linux with systemd only,
  as the owner said.
  Alpine,
  macOS and Windows come later.
- A service holds the key.
  It starts at the first use,
  stops after three hours without use as Bazel's server does,
  and gives way to a newer version of itself.
  An open connection counts as use,
  and so does an open terminal with stand-ins.
  The owner asked for the Bazel model.
- Each person has a service of their own.
  It runs under a system account that can do nothing else,
  not as the administrator.
  systemd hands it the key at the start,
  so the key's file stays readable by the administrator alone.

### Files

They are in `~/.config/secret/`,
as in the owner's drawing.
The folder belongs to the administrator.

The folder around it,
`~/.config`,
belongs to the person.
So any program of theirs could move this folder away and put another in its place,
with rules of its own.
The installation therefore writes down the number that the folder has on its disk.
The service and every command of the administrator refuse any other folder,
and a folder that does not belong to the administrator.

- `key`:
  readable by the administrator only.
- `secrets/`:
  one encrypted file for each secret,
  in the format of [age](https://age-encryption.org/v1).
  They are readable by the person's programs.
  So an ordinary backup of the home folder holds them,
  and the standard `age` program can open them with the key
  if `secret` is ever gone.
- `app-passwords/`:
  only a hash of each.
  The owner decided that.
- `rules.jsonc`:
  readable by everyone,
  changed only after the person confirms.
  The owner decided that.
- The key is of the kind that `age` makes by default today.
  That kind is also meant to hold against quantum computers.
- The key does not get into such a backup.
  Installing says so,
  and prints how to keep a copy of it elsewhere.
- `master-keys/.kopiaignore` holds `*`,
  readable by the person's programs and changed only by the administrator,
  so Kopia leaves the folder with the master keys out of a backup of the home folder.
  The installation writes it,
  and the service writes it at its next start on a computer installed earlier.
  Another backup program needs an exclusion of its own.

### Stand-ins

- A secret whose rule names a site gets a stand-in.
  A secret without a site never does,
  because something locked with a stand-in cannot be opened again.
- A stand-in counts only while the shell it was made for runs.
- The real value is put in only where the rule says the site expects it:
  a header,
  a field of the address or a field of the text.
- Sites are regexes that match the whole name.
  The owner decided that everything is a regex.
  A dot that would match any character is refused,
  and so is a wildcard that a stranger could fill by registering a name.
  That covers `[^.]+[.]com`,
  and also `[^.]+[.]github[.]io`,
  since anyone can have a site there.
  The public list of such endings decides that.
- A mistake anywhere in the rules means that nothing is given out,
  and the message says where the mistake is.

### Levels, from strict to loose

1.  A stand-in.
    The default.
2.  A stand-in,
    with every connection of the program led to the service:
    `secret run`.
3.  The real value,
    and the program can only reach the sites of that secret.
    Declared for one secret and one program.
4.  The real value without limits.
    Declared the same way,
    under a name that says so.

### Who is asking

- The command is installed with a group of its own
  that no person and no other program is in.
  Linux tells the service the group of whoever asks,
  so the service knows the real command from a copy.
  The first idea was to look at the file of the program that asks.
  A thief could have started the real command and taken control of it.
  Linux does not allow that for a program with a group of its own.
- Because of that the service needs no special rights.
- Where a program has switched off new rights for everything it starts,
  as some sandboxes do,
  the command does not get its group.
  Stand-ins work there and real values do not.
- A request that names another site than the one its connection was opened for is refused.
  Many sites share the same servers,
  and the secret could end up with a stranger there.

### Using it

- `secret init` gives every new terminal stand-ins,
  with one line in the settings of fish,
  bash or zsh.
  The person ticks the shells in a list,
  which the installation shows as well.
  The owner asked for that list.
- `secret shell` does the same for one shell of any kind.
- `secret list`,
  `status` and `check` need no confirmation and show no values.
- `secret set`,
  `show`,
  `remove` and `rules` ask for the password every time.
  `sudo` normally remembers a confirmation for a while;
  a rule for `secret` turns that off.
- When another program stops reading what the command writes,
  as `head` does,
  the command goes on quietly.
- `secret install` and `secret uninstall` do everything that needs the administrator.
- The service's certificate is given to programs through settings in that shell.
  The computer's own list of certificates is not touched.

### SSH keys and apps without a shell

- A key for SSH stays in the service,
  which signs with it as an `ssh-agent` does.
  It is not limited to certain computers yet.
- An app that starts by itself asks for one secret with its app password.
  The command finds out which program started it and which label that one has,
  and tells the service.
  The owner decided that each app keeps its own app password,
  that the store keeps only a hash,
  and that AppArmor and SELinux are used where they are there.
- An app password is made by the command and not chosen by a person.

### Crates whose project moved them

The check of the lockfile refuses `shake@0.1.0`,
`turboshake@0.7.1`,
`zeroize_derive@1.5.0` and `rand_pcg@0.10.3`,
because each names another repository than the release before it.
The first three come with the encryption and the last with HTTP/3.

They were compared with the Git of their projects on 2026-12-25.
**Written by Claude**,
with [the script](../planning/the-secret-store-without-sops-evidence/crates-that-moved-compared-with-git.sh.txt)
and [its output](../planning/the-secret-store-without-sops-evidence/crates-that-moved-compared-with-git-output.txt):

- Every source file is the same as in Git at the commit that the release was built from.
  That commit is on the main branch and carries the tag of the release.
- None has a build script or a line of `unsafe` code.
- `shake` and `turboshake` belong to RustCrypto,
  whose maintainer moved them from `RustCrypto/hashes` to `RustCrypto/XOFs` on 2026-05-15.
  [The commit in the old place](https://github.com/RustCrypto/hashes/pull/872) says so.
- The name `shake` belonged to another project in 2019.
  Its only release was withdrawn,
  and crates.io lists only RustCrypto's maintainers as owners today.
- `zeroize_derive` stayed in `RustCrypto/utils`.
  Only the address in its manifest became shorter.
- `rand_pcg` moved from `rust-random/rand` to `rust-random/rngs`.
  Its long-time owner published two releases from there before this one.

The owner was asked on 2026-12-25 whether these four releases may be used,
with this comparison and the advice to approve,
and answered "yes".
`rust-catalog.toml` therefore excepts exactly these four versions.
Later versions are checked as usual.

### What the owner's first use changed

On 2026-12-26 the owner installed it,
added a key,
wrote its rule and ran the program in a `secret shell`.
The program got its answers at the first try and only ever had the stand-in.
These things were not good and were changed the same day:

- `secret set` wanted the confirmation before the value.
  The owner asked why.
  There was no reason:
  now the value comes first,
  and a mistyped name or an empty value shows before the confirmation.
  Saving the rules still confirms first and then shows the changes,
  because the administrator's side has to show them.
- The owner asked what `sentIn` and `authorization` mean.
  The first rules file and the README now say it.
- Any program could have put a false `secret` in a folder that comes first in `PATH`.
  Claude proposed a protected folder with links to the right commands.
  The owner said:
  "no need.
  Just fix my path order and make it warn on wrong path order".
  So `secret doctor` warns,
  and `secret` starts `sudo` by its full path.
  The shells still had a function named `secret` after that,
  added by Claude,
  that started the installed command whatever `PATH` said,
  and that kept the warning silent.
  It was removed on 2026-12-27,
  after the owner wrote:
  "My impression:
  PATH isn't something to prevent people from setting."
  mise has such a function only because `mise shell` and `mise deactivate` change the terminal
  ([the commit that added it](https://github.com/jdx/mise/commit/7727bdf40)),
  and nothing that is typed after `secret` does that.
- `secret --help` began with notes for programmers.

One thing was only written down:
`sudo` remembers a confirmation for a while in one terminal,
and a program there can read the key in that time.

The owner then asked,
"What about installing `secret` to terminals?"
and said that a mise install to terminals does more than making mise available,
"and we should use that effectively too".
[What mise prints for fish](https://github.com/jdx/mise/blob/main/src/shell/fish.rs) is a function with its own name,
a hook at each prompt and one for each change of the folder.
`secret init fish` does the same with these differences,
chosen by Claude:

- It asks the service before a command and not at the prompt,
  and only when the rules or the folder have changed.
  The first start of the service took about a second,
  and a prompt must not wait for that.
- The rule of a secret names its folders,
  under `inFolders`.
  Rules inside a project are still left for later.
- Programs that need `secret run` get a function of their own name.
- Only terminals that get a stand-in send their connections through the service.

The owner also said that Bazel "effectively keeps its service alive while you're actively using it".
Until then only questions and connections had counted as use.

After installing that version the owner said:
"its install should also offer to add itself to the end of rc files of every installed terminal,
using a multi-select TUI."
Claude chose the details:

- The list shows what is there now,
  so ticking adds the line and taking the tick away removes it.
- It runs as the person after the administrator's part is done,
  because the files are theirs.
- Every shell is ticked in advance,
  as the owner asked after seeing it with only the usual one.
  One that somebody turned down is remembered and not suggested again.
- It is one small file of our own.
  No library for it is in use in this repository,
  and each one would bring others into a program that handles secrets.

Claude had also asked the owner not to type `secret shell` any more.
The owner answered
that a sentence like this means the program "doesn't protects against misuse when it can do it cheaply".
So these are caught now:

- `secret shell` where everything is there already,
  or where no rule gives a stand-in,
  says so and starts nothing.
- A value behind the name in `secret set` is refused,
  because the shell keeps the line in its history.
- `secret init fish` typed by hand says where its line belongs.
- `secret set` and `secret rules` say when the other half is still missing.
- `secret show` and `secret remove` notice a name that does not exist before `sudo` asks.

The owner also said about the question of `sudo`
that it "should always be explained JIT before it shows".
So `secret` says in one sentence what is about to be allowed,
right before every question.
The part of the program that starts `sudo` cannot be used without that sentence.
`sudo` neither uses a remembered answer nor remembers this one.

### Left for later

- Rules inside a project,
  which the owner wants and which stay unprotected.
- Moving the present secrets over and removing sops.
  That happens once the owner is satisfied with using this.
- SSH keys that count only for certain computers.
- Stand-ins that count inside containers.
  [The page about it](../planning/stand-ins-inside-containers.md) has the best way found so far.

## What it does not protect against

- Programs reading each other's memory or environment.
  The owner ruled that out as a goal.
- A thief,
  where `sudo` never asks for a password.
  Any program of the person can then read the key as the administrator,
  and stand-ins only help against accidents.
  The command says so at the installation and in `secret doctor`.
- A program misusing a key while it runs on the computer.
- A declared program that can be made to print its key.
- Whoever is administrator on the computer.

## Several master keys

On 2026-12-26 the owner rejected the single master key:
"We should be able to have multiple master keys.
Some master keys only control keys that can be easily rotated and are not meant to be backed up
(and preferably resist against being backed up).
Others are different."
They added:
"By default we have and auto-setup 2 master keys."

Asked for the rest,
the owner chose:

- `secret set` asks one plain question for a new name:
  whether the secret could simply be got again if this computer were gone.
- The other master keys differ only in that a copy of them is kept elsewhere.
  Programs get their secrets as the rules say,
  also without a person.

**Written by Claude**,
not seen by the owner in detail:

- The two are called `this-computer` and `with-a-copy`.
- `this-computer` is encrypted with `systemd-creds`,
  bound to the security chip (TPM) where there is one,
  and always to the key that systemd keeps outside of the home folder.
- A master key that can no longer be opened is set aside and not deleted.
  It works again when the setting that closed it is changed back.
- The file name of a secret says which master key it is locked with,
  such as `GH_TOKEN.with-a-copy.age`.
- A secret stays with its master key until it is removed.

The owner also renamed `secret check` to `secret doctor` on 2026-12-26.
Records of trials before that keep the old name.

### BIOS updates and Secure Boot

[AMD says](https://www.amd.com/en/resources/support-articles/faqs/PA-420.html)
that updates of its firmware may clear the chip.
The owner asked to "show what users should do for a BIOS update in appropriate places,
both in-app and in README",
and chose one command before the update.
`secret before-bios-update` takes the chip out of the lock,
and after the next start of the computer the key is locked to it again without a command.
Until then a backup of the whole disk could open these secrets.

Claude had planned to leave the state of Secure Boot out of the lock,
as systemd does by default now.
The owner rejected that:
"Do not disable secure-boot + TPM by default - that could be considered very,
very,
very bad."
So by default the key is bound to the chip and to the state of Secure Boot (PCR 7).

They then asked for a question at the installation,
"with implications",
which "must be sound to someone who doesn't know what either is",
and for a graceful fallback with a warning "on no TPM and the like".
A first draft also offered a lock to the disk alone.
The owner rejected that as "invalid except for a really barebones machine"
and wanted more steps for the lock to the computer.
The steps are now the chip,
the chip with Secure Boot,
and the chip with Secure Boot and the BIOS (PCR 0).
The lock to the disk is only what is left without a usable chip.

Updates of the lists of Secure Boot,
which `fwupd` installs,
change that state as well and need the same command first.

Nobody is asked when only one lock makes sense,
which the owner confirmed:
without a usable chip it is the disk,
and with Secure Boot turned off it is the chip.
The installation then says what that does not stop.

The first trial with an emulated chip found
that the service could not reach it,
because `PrivateDevices=` of systemd also shuts off the step before the start of the service.
`DeviceAllow=` now names the chip.

The owner installed it on 2026-12-26.
Their store with a single key was taken over,
and the real key still arrives at its site.
With a real chip the service takes 0.7 seconds to start,
and 0.24 with the emulated one.
That is the first terminal after the start of the computer,
or after three hours without an open one.

## Containers started from a terminal with stand-ins

On 2026-12-26 no container started from such a terminal could reach a website.
Podman copies `HTTPS_PROXY` into containers,
and `127.0.0.1` is the container itself there.
[The page about it](../troubleshooting/podman-copies-the-address-of-a-proxy-on-this-computer-into-every-container.md)
has the trials.

The owner asked to "fix that right away in the existing `secret`",
and chose from three ways:
"Only the fix for now,
but I suspect there are better ways."

So such a terminal names a file to Podman that says not to copy the address.
Containers then connect as if there were no `secret`.
Chosen by Claude:

- The file is named only while it exists,
  because Podman does not start without it.
- A file that the person already names in `CONTAINERS_CONF_OVERRIDE` stays,
  because Podman reads only one.
- The installation writes it also where Podman is missing,
  since that may be installed later.

What this gives up:
a stand-in inside a container is worth nothing.
Leading every container to the service was tried and not chosen.
It worked for `podman run` on the usual network,
and not for networks made with `podman network create`
or for builds that go to a site with a rule.
