# monochromatic-secret-store

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The `secret` command keeps each secret in its own encrypted file.
Programs get a stand-in,
which is a text that is worth nothing elsewhere.
A service on the same computer puts the real value into a request,
and only when the request goes to a site that your rules name.

It needs Linux with systemd.

## What it looks like

The recording shows an invented secret stored with `secret set`,
the program `/usr/bin/printenv` named in the rules printing the real value,
and a test showing that the shell itself does not have it.
The value in the recording is invented and worth nothing.
Most programs need no such line in the rules:
they get a stand-in,
and the real value takes its place only in a request to a site that the rules name.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-still-light.svg">
<img src="asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-animated-light.svg" width="1224" alt="Terminal recording in fish: secret stores an invented secret, a rule gives the printenv program the real value, and the shell does not have it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-bash-still-light.svg">
<img src="asset/readme/store-a-secret-and-give-it-to-a-program-in-bash-animated-light.svg" width="1224" alt="Terminal recording in bash in fish: secret stores an invented secret, a rule gives the printenv program the real value, and the shell does not have it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-fish-still-light.svg">
<img src="asset/readme/store-a-secret-and-give-it-to-a-program-in-fish-animated-light.svg" width="1224" alt="Terminal recording in fish in fish: secret stores an invented secret, a rule gives the printenv program the real value, and the shell does not have it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/store-a-secret-and-give-it-to-a-program-in-pwsh-still-light.svg">
<img src="asset/readme/store-a-secret-and-give-it-to-a-program-in-pwsh-animated-light.svg" width="1224" alt="Terminal recording in PowerShell in fish: secret stores an invented secret, a rule gives the printenv program the real value, and the shell does not have it.">
</picture>
</a>

</details>

## Using it

```sh
# in any folder
secret set GH_TOKEN      # asks for the value and does not show it
secret rules             # opens your editor
secret init              # gives every new terminal stand-ins
gh pr list               # works as usual in a new terminal
```

- `secret list` shows the names of your secrets and where each may go.
- `secret doctor` says what is not in order,
  such as a mistake in the rules or a master key that does not open,
  and what to do about it.
- `secret status` says how the service is doing.
- `secret show NAME`,
  `secret set NAME`,
  `secret remove NAME` and saving the rules make `sudo` ask you every time.
  Each touches only one secret,
  and setting one never opens the old value.
- `secret set NAME` asks for the value first.
  `sudo` comes after it,
  and with that you confirm the change.
- Before `sudo` asks,
  `secret` always says what you are about to allow.
  A question without such a line does not come from `secret`.
- For a value with several lines,
  type `secret set NAME < file`.
- `secret before-bios-update` belongs before every BIOS update,
  as [its own section](#before-a-bios-update) explains.

## Two master keys

Every secret is locked with a master key,
and the installation makes two of them.
For a new secret,
`secret set` asks whether you could simply get it again if this computer were gone.

- Yes,
  such as an API key from a website:
  the master key `this-computer` locks it.
  It opens only on this computer,
  so a stolen disk or a copy of your backup is useless for it.
  You have nothing to keep.
- No,
  such as the password of your backup:
  the master key `with-a-copy` locks it.
  `secret key` shows that master key,
  and you keep a copy of it elsewhere,
  such as in a password manager.
  Without the copy these secrets are lost with this computer.

`secret list` says which master key a secret has.
It keeps that one until you remove the secret.
In a script,
`secret set --master-key this-computer NAME` answers the question in advance.
`secret new-master-key NAME` makes another master key,
if you want to keep more things apart.

### How tightly `this-computer` is locked

The installation asks this if your computer offers a choice.

1.  To this computer,
    with its security chip (TPM).
    Somebody who has the whole computer and starts it with a system of their own could still open these secrets.
2.  Also to its startup check as it is now (Secure Boot).
    This stops somebody who turns the check off to do that,
    and it is what the installation recommends.
3.  Also to its BIOS as it is now.
    This stops somebody who replaces the BIOS with a manipulated one.

`secret install --lock-to chip`,
`secure-boot` or `bios` changes it later.

Without a chip,
or when the chip does not work,
the master key is locked to this disk.
Everything works then,
but whoever gets a copy of the whole disk can open the secrets of `this-computer`.
With Secure Boot turned off,
it is locked to the chip alone.
The installation and `secret doctor` tell you when it is so.
If you turn Secure Boot on later,
type `secret install` afterwards,
and it asks how tightly.

## Before a BIOS update

Type this first:

```sh
# in any folder
secret before-bios-update
```

Then do the update.
After the next start of the computer there is nothing left to do:
`secret` locks its master keys to the computer again by itself.
Until that start,
whoever gets a copy of the whole disk could open the secrets of `this-computer`.

Type it as well before you

- change settings of the BIOS,
  above all those of Secure Boot and of the security chip (TPM),
- install an update for `UEFI dbx`,
  which `fwupdmgr` offers and which changes the lists of Secure Boot.

If you start the computer for something else in between,
type it again.

### If you forgot it

Some updates change nothing that matters,
and then everything works as before.
Otherwise the secrets of `this-computer` do not open any more.
`secret doctor` says so.

- If you changed a setting,
  change it back and start the computer again.
  Everything is as before.
- If not,
  type `secret after-bios-update`.
  It makes a new master key and names the secrets that need a new value.
  The old master key is kept,
  in case it opens again one day.

Secrets that are locked with `with-a-copy` are never affected.

## In every terminal

```sh
# in any folder
secret init
```

It shows fish,
bash,
zsh and PowerShell 7,
if they are on your computer,
and you tick the ones that should have stand-ins in every new terminal.
All of them are ticked at first,
and one that you turned down stays without a tick.
You then type programs as usual.
The installation shows the same list.
A tick adds one line at the end of the file that the shell reads,
and taking the tick away removes it again.
To see that line,
type `secret init fish` or `secret init pwsh`.
`secret init --every-shell` puts the line into every shell without a question,
for scripts and agents,
and `secret init --no-shell` takes every line out again.

- Changed rules count from the next command on,
  also in terminals that are already open.
  In bash it is the next prompt.
- A rule with `inFolders` counts in these folders and in everything inside them.
  Its variables are there after `cd` into one,
  and gone after `cd` out of it.
  In bash and PowerShell that counts from the next command,
  and not yet in `cd project && program`.
- A program that needs `secret run` is typed as usual too,
  if its rule names one path.
  fish cannot send such a program into the background with `&`.
- `secret` is always the installed one,
  whatever `PATH` says.
- The Tab key completes the commands and the names of your secrets.
- When something is wrong,
  a message says so once and the terminal is an ordinary one.
- A terminal without any stand-in is left as it is.
- In a terminal with one,
  every program sends its connections to websites through the service.
  Those to sites without a rule are passed on unopened.
  A firewall that asks about each program sees `/usr/local/bin/secret` for all of them.
- The service stays for as long as such a terminal is open.

Any other shell can use `secret shell`.
Where everything is there already,
that says so and starts nothing.

## Seeing it in the prompt

A shell with stand-ins has `SECRET_SHELL` in it.
Your prompt can show that.

```fish
# ~/.config/fish/config.fish, at the end
if set --query SECRET_SHELL
    functions --copy fish_prompt prompt_without_secret
    function fish_prompt
        echo -n '(secret) '
        prompt_without_secret
    end
end
```

```sh
# ~/.bashrc, at the end
PS1='${SECRET_SHELL:+(secret) }'"$PS1"
```

```sh
# ~/.zshrc, at the end
setopt PROMPT_SUBST
PROMPT='${SECRET_SHELL:+(secret) }'"$PROMPT"
```

```powershell
# $PROFILE, at the end
if ($env:SECRET_SHELL) {
    $global:__own_prompt = $function:prompt
    function prompt { '(secret) ' + (& $global:__own_prompt) }
}
```

## Rules

They are in `~/.config/secret/rules.jsonc`.
Every name of a site,
a header or a program is a regex that has to fit the whole name.
Write `[.]` for a dot.

```jsonc
// ~/.config/secret/rules.jsonc
{
  "secrets": {
    "GH_TOKEN": {
      "goesTo": ["api[.]github[.]com"],
      "sentIn": ["authorization"],
      "alsoCalled": ["GITHUB_TOKEN"]
    }
  }
}
```

- `goesTo`:
  the sites that get the real value.
- `sentIn`:
  a request has labelled lines on top,
  which are called headers.
  This is the label of the line in which the site expects the secret.
  Most sites use `authorization`,
  and some use another one,
  such as `x-api-key`.
  The manual of the site says which.
- `sentInAddress`,
  `sentInPath`,
  `sentInText`:
  the same for sites that expect it elsewhere.
  They name fields of the address,
  the text in front of it in the path,
  and fields of a JSON text or a form.
- Anywhere else in a request the stand-in stays as it is.
  So a secret does not end up in a text that the site keeps.
- `alsoCalled`:
  more variables with the same stand-in.
- `inFolders`:
  the folders in which the secret counts,
  such as `~/work/customer-a`.
  Without it the secret counts everywhere.
  Two secrets may share a name in `alsoCalled` if both have `inFolders`,
  and the folder further in decides.
  This is for order and not for protection:
  any of your programs can go to that folder and ask.
- `realValueFor`:
  programs that get the real value and can only reach the sites in `goesTo`.
  Start them with `secret run`.
- `realValueWithoutLimitsFor`:
  programs that get the real value and can reach everything.
  Start them with `secret run`.

- `sshKey`:
  it is a private key for SSH.
  The service signs with it,
  as an `ssh-agent` does,
  and no program ever gets it.
  Set it with `secret set NAME < ~/.ssh/id_ed25519`.
  It must not have a passphrase of its own.

With a mistake anywhere in the rules nothing is given out,
and programs go on as if there were no `secret`.

Something that locks other things,
such as the password of a backup,
must never be a stand-in,
because nobody can open what was locked with one.
A secret without `goesTo` never gets one.

## Apps that start by themselves

A job at a certain time or a service has no `secret shell` around it.
It can ask for one secret with an app password.

```sh
# in any folder
secret app-password nightly          # shows it once, for the app to keep
```

```jsonc
// ~/.config/secret/rules.jsonc
{
  "appPasswords": {
    "nightly": {
      "apps": ["/usr/local/bin/nightly-backup"],
      "read": ["BACKUP_KEY"]
    }
  }
}
```

```sh
# what the app does
secret get BACKUP_KEY --with nightly < ~/.config/nightly-backup/app-password
```

- The app gets the real value.
- Only a hash of the app password is kept here.
- `apps` names the program that starts `secret get`.
  A script runs in the program of its language,
  such as `/usr/bin/python3.14`,
  and so does every other script.
  Where AppArmor or SELinux is switched on,
  `labels` can name the label of the right one.
- An app gets its label only when it is started by its own path.
  `python3 /opt/apps/nightly.py` starts Python,
  which has no label.
- With AppArmor a label counts only while its profile is enforced.
  A program that AppArmor merely watches can do anything,
  so it is treated as one without a label.
  The profile of the app needs the line `/usr/local/bin/secret Ux,`.
- **With AppArmor any program can take the label of another one**,
  unless `kernel.apparmor_restrict_unprivileged_unconfined` is 1.
  It is 0 on Ubuntu 24.04.
  A thief got a key that way in a trial,
  and did not with the setting at 1.
  `secret doctor` tells you when your rules depend on it.
- With SELinux the whole label is compared,
  such as `unconfined_u:unconfined_r:nightly_backup_t:s0(-s0:c0[.]c1023)?`.

## When `secret doctor` says something about PATH

A shell starts the first `secret` that it finds along the folders in `PATH`.
If a folder comes first in which your programs can write,
one of them could put a false `secret` there and get what you type.
`secret doctor` names the folder,
and the line that puts `/usr/local/bin` in front.
That line has to stay below every other line that changes `PATH`.
It is only a warning:
`secret` never changes the order of your folders,
and if you put another `secret` in front,
that is the one that starts.

## In a container

When a container uses stand-ins,
its own door listens on `127.0.0.1` at the port of the service,
inside the network of the container.
Programs in there reach websites through it,
and it closes when the container ends.
It uses the names and hosts files of the container and leaves no file of its own.
A container with a network of its own has a folder of certificates for itself,
and that folder is removed when the container ends.
No two containers share a folder:
a name that is already taken is passed over for the next free one.
If a container never starts,
or its door is killed,
its folder stays until the next container is prepared;
that preparation removes folders older than an hour that no door holds.
A container on the host's network mounts the installed certificate folder instead.
When the terminal with stand-ins ends while a container still runs,
the stand-in in it is no longer worth anything:
the site gets the stand-in,
not the real value.
A container that goes on after its terminal needs an app password.
Each connection gets its own answer.
A site that is slow to look up or connect does not hold up another connection.
When the door reaches the number of open files it may keep,
more connections wait until one ends instead of failing.

A program of the container that wants that port itself cannot have it while the door listens:
it gets `address already in use`.
If the program also asks to share the port (SO_REUSEPORT),
the two share the connections Linux hands to it,
so the program sees only some of them and the others still go to the door.

## When a program does not work

- It does not accept the certificate:
  it brings its own list of certificates.
  Name it in `realValueFor`,
  and start it with `secret run`.
- The site says that the key is wrong:
  `journalctl --unit secret-store-$(id --user)` says which secret was not put in,
  and why.
- It pays no attention to the service:
  start it with `secret run`.
  All of its connections then lead to the service,
  so it can only reach websites.
- It runs in a container:
  start the container from a terminal with stand-ins
  and name each variable it needs,
  as in `podman run --env GH_TOKEN …`.
  The container then gets the stand-in of that variable;
  one you do not name stays outside,
  as Podman does with every variable.
  Its programs trust the certificate of the service,
  and their connections go through a door in the container.
  Only sites in your rules go through the service.
  Every other site is reached from the network of the container itself.
  A container started with `--network=none` stays as it is,
  and one started with `--network=host` gets the stand-ins and the certificate but no door,
  because the service is already in reach there.
  `podman build` gets the same in every step,
  and nothing of `secret` stays in the finished image.
  Podman's own `--env KEY` writes the variable into the image,
  so the finished image holds the stand-in as its value;
  use `--build-arg` or `--secret` when the variable must not stay in the image.
  The image's own list of certificates is used when it has one,
  also when that list is a link as on Arch,
  Fedora and Alpine;
  without one the list of this computer counts.
  A container without `/etc/hosts` or `/etc/resolv.conf`,
  such as one started with `podman run --no-hosts`,
  still gets the stand-ins,
  with an empty file in place of the missing one.
  Node.js needs version 22 or newer to read the settings for a go-between;
  an older Node.js,
  such as the one in a Debian stable image,
  talks to `127.0.0.1` itself and fails.
  `podman exec` into a running container does not see the settings of the door,
  because Podman takes them from its own copy of the container settings;
  start a new container with the stand-in instead.
  A pod on rootless Podman may fail to create its infrastructure container
  on a storage folder that is itself on overlayfs,
  with `userxattr: invalid argument`;
  `podman pod create --infra=false` works there.
- No website can be reached from a container:
  `printenv CONTAINERS_CONF_OVERRIDE` shows whether you name settings of your own to Podman.
  Those stay as they are,
  so add `http_proxy = false` below `[containers]` in that file.
  Keep its `hooks_dir` entries:
  ours has to be among them,
  or the container gets no stand-ins.
  If nothing is shown,
  type `secret install` again.
- A firewall that asks about each program asks about `/usr/local/bin/secret`:
  the service makes the connections to websites for every shell with stand-ins.
  What you allow there counts for every program in it.

## What it does not protect against

- A program can use your keys at the sites in your rules for as long as your shell is open.
- A site that repeats what it receives shows the real value to the program.
- A program that gets the real value can pass it on if it is made to.
- Any of your programs can sign in with a key for SSH,
  as with every `ssh-agent`.
- Your own programs,
  if `sudo` never asks for your password.
  Any of them can then become the administrator and read the master keys.
  `secret doctor` tells you when that is so.
- The minutes after you confirmed something else with `sudo`.
  In most setups it does not ask again in that terminal for a while,
  and any program running there can then read the master keys.
  Only `secret` itself asks every time.
  `sudo --reset-timestamp` ends that time at once.
- A program that changes the settings of your shell.
  It can put a false `secret` or `sudo` in front of the real one,
  whatever the order in `PATH` is.
- Programs that can read each other's memory,
  and the administrator of the computer.
- An overwritten value can stay on the disk for a while,
  as with every file.

## How it is installed

```sh
# in the folder with the program
./secret install         # asks for your password
secret uninstall         # takes everything away but your secrets, also from the files of your shells
```

- `~/.config/secret/` belongs to the administrator.
  It has the master keys,
  the secrets,
  the rules and a folder for app passwords in it.
  A backup that runs as yourself copies all of it but the master keys.
- `~/.config/secret/master-keys/.kopiaignore` holds `*`,
  so Kopia leaves the whole folder with the master keys out of a backup of the home folder.
  Any other backup program needs an exclusion of its own.
- The secrets are in the format of [age](https://age-encryption.org/v1).
  With the line from `secret key` in a file called `key`,
  `age --decrypt --identity key NAME.with-a-copy.age` opens one without this program.
  It takes a recent `age`:
  1.3.1 can do it and 1.1.1 cannot.
- `/usr/local/share/secret-store-for-containers.conf` tells Podman not to copy the address of the service into containers,
  where it leads nowhere,
  and names the folder of hooks.
  Only terminals with stand-ins name it.
- `/usr/local/share/secret-store/oci-hooks/secret-store.json` prepares a container before Podman creates it.
  The file in `/usr/local/share/secret-store-for-containers.conf` adds the folder to the hook folders that you set yourself.
- `/usr/local/lib/secret-store/crun-for-a-step-of-a-build` is another name of the command,
  which a build uses as the runtime of each step.
- `/usr/local/bin/secret` has a group of its own.
  The service gives real values only to a program with that group.
- `secret-store-<number>.socket` starts `secret-store-<number>.service` when something needs it.
  The service ends after three hours without work.
  An open connection and an open terminal with stand-ins count as work.
- Installing a newer version stops the service for a moment.
  A request that is under way breaks off,
  and the program has to send it again.
  Terminals that are open keep their stand-ins,
  which are good until the computer is started anew.

Every choice behind this is in
[the decision about the first version](../../../doc/decision/secret-store-first-version.md).
