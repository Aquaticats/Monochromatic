# AUR `brew-git` 2.7.4 stops in `prepare()` on a 2019 patch, and AppArmor's `git` profile refuses Homebrew 7.0.22's own folder

Diagnosed and repaired on 2026-12-26 on this workstation.
**Written by Claude**;
the owner asked for it with "Fix" and "make brew work",
ran the rule script with `sudo`,
and has not reviewed this record.

## Symptom

`sudo shelly install aur brew-git` ended with:

```text
patching file bin/brew
Hunk #1 FAILED at 7.
Hunk #2 FAILED at 19.
2 out of 2 hunks FAILED -- saving rejects to file bin/brew.rej
error: Could not build "brew-git". The build failed during prepare.
```

Homebrew's own installer,
run next with `/home/linuxbrew/.linuxbrew` already owned by the account,
ended with:

```text
/home/linuxbrew/.linuxbrew/Homebrew/.git: Permission denied
Failed during: /usr/bin/git -c init.defaultBranch=main init --quiet
```

## Root cause

### The recipe patches a file that has since been rewritten

The recipe builds the newest `master` and applies one fixed patch to it:

```bash
# PKGBUILD of brew-git, AUR commit 74304011f1c60127041511a084ecf317e89d7bfd
source=(${_base}::git+${url}.git#branch=master
  brew4archlinux.patch::${url}/pull/5926.patch)

prepare() {
  cd ${srcdir}/${_base}
  patch -p1 -i ../brew4archlinux.patch
}
```

The patch is a pull request of March 2019 that Homebrew closed without merging.
Its context lines are no longer in `bin/brew`,
so every hunk fails.

### Leaving the patch out gives the wrong prefix

The package puts Homebrew in `/opt/brew` and links `/usr/bin/brew` to it.
Homebrew takes its prefix from the folder of the link,
not from the folder the link leads to
([`bin/brew:81-91`][launcher]):

```bash
# bin/brew
BREW_FILE_DIRECTORY="$(quiet_cd "${0%/*}/" && pwd -P)"
HOMEBREW_BREW_FILE="${BREW_FILE_DIRECTORY%/}/${0##*/}"
HOMEBREW_PREFIX="${HOMEBREW_BREW_FILE%/*/*}"
```

So `/usr/bin/brew` means the prefix `/usr`.
Homebrew stops at once with that prefix
([`Library/Homebrew/brew.sh:280-286`][refusal]):

```bash
# Library/Homebrew/brew.sh
if [[ "${HOMEBREW_PREFIX}" == "/" || "${HOMEBREW_PREFIX}" == "/usr" ]]
then
  odie <<EOS
Homebrew does not support ${HOMEBREW_PREFIX} as its installation directory.
Use the default location for your platform.
EOS
fi
```

The patch existed to change that.
Homebrew's maintainer [declined it as a use case they do not wish to support][declined].

### The `git` profile does not name Homebrew's folder

`/etc/apparmor.d/git` confines `/usr/bin/git` to the folders it names,
and neither it nor `/etc/apparmor.d/local/git` named `/home/linuxbrew`.
The account owned the folder,
so file permissions do not explain the refusal.

The audit log was not read,
because only root can read it.
The evidence is the repair:
the same installer passed after the rule was loaded.
The `curl` and `tar` profiles already reach the folder.

## Verification

Versions:
`shelly 3.4.3-1`,
`git 2.56.1-2`,
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`,
Homebrew `7.0.22`,
and Homebrew's `master` at `7b69e9a0f4a13f3dbf03e3174e532f2415bc285a` for the patch and the prefix.

The prefix,
in a copy of the package's layout:

```bash
# in an empty scratch folder
mkdir --parents usr/bin opt
git clone https://github.com/Homebrew/brew opt/brew
ln --symbolic "$PWD/opt/brew/bin/brew" usr/bin/brew
usr/bin/brew --prefix
opt/brew/bin/brew --prefix
```

### Patterns that fail

- The recipe as published,
  with the first message in section `Symptom`.
- `usr/bin/brew --prefix` without the patch:
  it prints the folder `usr`,
  not `opt/brew`.
- Homebrew's installer before the rule was loaded,
  with the second message in section `Symptom`.

### Patterns that work

After the rule was loaded at 2026-12-26T05:33:15-05:00,
each of these ended with status 0:

- Homebrew's installer.
- `brew update`.
- `brew install hello`,
  which used a prebuilt package;
  `hello` printed `Hello, world!`.
- `brew uninstall hello`.
- `brew doctor`,
  which printed `Your system is ready to brew.`

A new fish login shell finds `brew`,
and still finds `curl` and `python3` in `/usr/bin`.

A second round the same morning also ended with status 0 throughout:

- `brew install --build-from-source hello`,
  with the system's compiler,
  then `hello` and `brew test hello`.
- `git init` and `git commit` by `/usr/bin/git` in a new folder below `/var/tmp`.

`brew test` turns on Homebrew's developer mode;
`brew developer off` turned it off again.

Not run:
a formula that itself starts `git` while it builds.

## Verified workarounds

### Homebrew's own installer in its default folder

```bash
# host shell
sudo install --directory --owner="$USER" --group="$USER" --mode=755 /home/linuxbrew /home/linuxbrew/.linuxbrew
curl --fail --location --output install.sh https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh
NONINTERACTIVE=1 HOMEBREW_NO_SUDO=1 /bin/bash install.sh
```

Tradeoffs:
pacman and Shelly do not know about this copy,
so `brew update` keeps it current instead.
Homebrew sends anonymous usage counts unless `brew analytics off` is run.

### The AppArmor rule

Loaded under the owner's "Always widen apparmor."
of 2026-11-25:

```text
# /etc/apparmor.d/local/git
owner /home/linuxbrew/.linuxbrew{,/**} rwlk -> /home/linuxbrew/.linuxbrew{,/**},
owner /var/tmp/** rwlk -> /var/tmp/**,
```

```bash
# host shell
sudo apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

- **What it opens:**
  Git may read,
  write,
  lock and link the account's own files in Homebrew's folder and in `/var/tmp`,
  where Homebrew builds from source on Linux.
  The `/var/tmp` line answers no refusal that was met.
- **To undo it:**
  put back `/etc/apparmor.d/local/git.before-homebrew-2026-12-26` and reload the profile.

### Homebrew's folders at the end of `PATH`

`~/.config/fish/conf.d/the-homebrew-tools-after-the-systems-own.fish` appends them for fish,
and a block in `~/.bashrc` for interactive bash,
the order the owner chose for the machine-wide toolchain ("Behind the system's copies").
`brew shellenv`,
which the installer suggests,
puts them first,
so a tool Homebrew installs as a dependency would replace the system's in every shell.

Tradeoff:
where both have a tool,
the system's runs,
and Homebrew's needs its full path.

## What does not work

- Deleting the patch from the recipe:
  section `Leaving the patch out gives the wrong prefix`.
- Changing the owner or mode of Homebrew's folder:
  the account already owned it.
- Asking for `sudo` from a session when nobody is at the key:
  it gave up after about half a minute
  (`doc/runbook/sudo-asks-for-a-security-key-touch-or-the-password.md`).

An early reading was wrong:
that `/opt/brew` could not use most prebuilt packages.
Homebrew now supports [a custom prefix no longer than the default][tiers],
and `/opt/brew` is shorter.
What still counts against the package is its broken patch,
the refused `/usr` prefix without it,
and Homebrew's lower support for [installations managed by another package manager][tiers-managed].

## Upstream filing decision

Do not file.
No `.out-of-scope/` entry covers Homebrew or the AUR.

1.  **Is it really upstream's fault?**
    Yes for the patch,
    in the AUR recipe.
    No for AppArmor:
    the profile confines Git to the folders it names,
    as it is meant to.
2.  **Can upstream fix it?**
    The recipe could,
    with a launcher that starts `/opt/brew/bin/brew` instead of a link.
3.  **Are they supporting this use case?**
    Homebrew is not:
    it [declined the same layout in 2019][declined].
4.  **Would the repo welcome our contribution?**
    Not checked for the recipe's maintainer.
5.  **Will they likely fix it?**
    Not known.
    The recipe last changed on 2025-07-13,
    and no comment on its page reports this failure.
6.  **Have we prototyped a minimal fix?**
    No:
    this workstation no longer needs the package.

[launcher]: https://github.com/Homebrew/brew/blob/7b69e9a0f4a13f3dbf03e3174e532f2415bc285a/bin/brew#L81-L91
[refusal]: https://github.com/Homebrew/brew/blob/7b69e9a0f4a13f3dbf03e3174e532f2415bc285a/Library/Homebrew/brew.sh#L280-L286
[declined]: https://github.com/Homebrew/brew/pull/5926#issuecomment-477047675
[tiers]: https://docs.brew.sh/Support-Tiers#:~:text=A%20custom%20prefix%20must%20be%20equal%20to%20or%20shorter
[tiers-managed]: https://docs.brew.sh/Support-Tiers#:~:text=Homebrew%20installations%20managed%20by%20another%20package%20manager
