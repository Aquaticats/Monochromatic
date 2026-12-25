# monochromatic-secret-store

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The `secret` command keeps each secret in its own encrypted file.
Programs get a stand-in,
which is a text that is worth nothing elsewhere.
A service on the same computer puts the real value into a request,
and only when the request goes to a site that your rules name.

It needs Linux with systemd.

## Using it

```sh
# in any folder
secret set GH_TOKEN      # asks for the value and does not show it
secret rules             # opens your editor
secret shell             # starts a shell with stand-ins
gh pr list               # works as usual in there
exit
```

- `secret list` shows the names of your secrets and where each may go.
- `secret check` looks for mistakes in the rules and for secrets that are of no use.
- `secret status` says how the service is doing.
- `secret show NAME`,
  `secret set NAME`,
  `secret remove NAME` and saving the rules ask for your password every time.
  Each touches only one secret,
  and setting one never opens the old value.
- For a value with several lines,
  type `secret set NAME < file`.

## Seeing it in the prompt

`secret shell` starts your own shell and sets `SECRET_SHELL` in it.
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
- `sentIn`,
  `sentInAddress`,
  `sentInPath`,
  `sentInText`:
  where in a request a site expects it.
  They name headers,
  fields of the address,
  the text in front of it in the path,
  and fields of a JSON text or a form.
- `alsoCalled`:
  more variables with the same stand-in.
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
  `secret check` tells you when your rules depend on it.
- With SELinux the whole label is compared,
  such as `unconfined_u:unconfined_r:nightly_backup_t:s0(-s0:c0[.]c1023)?`.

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

## What it does not protect against

- A program can use your keys at the sites in your rules for as long as your shell is open.
- A site that repeats what it receives shows the real value to the program.
- A program that gets the real value can pass it on if it is made to.
- Any of your programs can sign in with a key for SSH,
  as with every `ssh-agent`.
- Your own programs,
  if `sudo` never asks for your password.
  Any of them can then become the administrator and read the key.
  `secret check` tells you when that is so.
- Programs that can read each other's memory,
  and the administrator of the computer.
- An overwritten value can stay on the disk for a while,
  as with every file.

## How it is installed

```sh
# in the folder with the program
./secret install         # asks for your password
secret uninstall         # takes everything away but your secrets
```

- `~/.config/secret/` belongs to the administrator.
  It has the key,
  the secrets,
  the rules and a folder for app passwords in it.
  A backup of your home folder copies all of it but the key.
  Keep a copy of the key elsewhere.
- The secrets are in the format of [age](https://age-encryption.org/v1).
  `age --decrypt --identity key secrets/NAME.age` opens one without this program.
  It takes a recent `age`:
  1.3.1 can do it and 1.1.1 cannot.
- `/usr/local/bin/secret` has a group of its own.
  The service gives real values only to a program with that group.
- `secret-store-<number>.socket` starts `secret-store-<number>.service` when something needs it.
  The service ends after three hours without work.

Every choice behind this is in
[the decision about the first version](../../../doc/decision/secret-store-first-version.md).
