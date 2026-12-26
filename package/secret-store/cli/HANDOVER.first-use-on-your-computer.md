# Install `secret` on your computer and try it with one key

## What this proves

The installed command works on your own computer,
with your own shell and your own programs.
The owner did these steps on 2026-12-26 with a real key and a real program,
and [what that changed](../../../doc/decision/secret-store-first-version.md) is recorded.

What was tried instead of asking you:
the whole installation,
use and removal ran in clean virtual machines with CachyOS,
Fedora 45 with SELinux,
and Ubuntu 24.04 with AppArmor,
also with fish as the shell.
On your computer it adds a command with a group of its own,
a service and a setting for `sudo`,
so you start it yourself.

Your present setup with sops stays as it is.
Nothing in these steps reads or changes it.

## The short version

All of it is typed in `~/Monochromatic`.

1.  `pants --no-pantsd export-codegen //package/secret-store/cli:build` ends without an error.
2.  `./package/secret-store/cli/target/release/secret install` shows `secret is installed for` and your name.
3.  `secret set TRIAL_KEY` asks whether you could simply get it again.
    Type `y`,
    then `made-up-value`,
    confirm with `sudo`,
    and it shows `TRIAL_KEY was added.`
4.  `secret rules` opens an editor.
    Paste the rules from "Steps".
5.  `secret shell` shows `This shell has stand-ins for TRIAL_KEY.`
6.  `curl --silent --header "authorization: Bearer $TRIAL_KEY" https://postman-echo.com/headers`
    shows `Bearer made-up-value`.

## Setup

Status:
TODO

You need Linux with systemd,
`sudo`,
this repository,
and its tools from `pants --no-pantsd run //:chromapm.install`.

1.  Go to the repository.

    ```sh
    # in any folder
    cd ~/Monochromatic
    ```

    No output appears.
2.  Build the program.

    ```sh
    # ~/Monochromatic
    pants --no-pantsd export-codegen //package/secret-store/cli:build
    ```

    The last lines have `Finished \`release\` profile` in them.
    It takes several minutes the first time.

## Steps

Status:
TODO

1.  Install it.

    ```sh
    # ~/Monochromatic
    ./package/secret-store/cli/target/release/secret install
    ```

    On a computer with a security chip and Secure Boot it first asks `How tightly?`.
    Press **Enter** for the recommended answer.
    It shows `secret is installed for` and your name.
    Then it shows a list of your shells.
    Press **Ctrl+C** there for now,
    which changes nothing.
    `secret init` shows the list again.
    If it also shows `sudo does not ask for your password on this computer`,
    read "What to check" before you put a real key in.
2.  Add a made-up key.

    ```sh
    # any folder
    secret set TRIAL_KEY
    ```

    It shows `If this computer were gone, could you simply get a new TRIAL_KEY? (y or n)`.
    Type `y` and press **Enter**.
    It shows `New value for TRIAL_KEY, which is not shown:`.
3.  Type `made-up-value` and press **Enter**.
    It shows `(13 characters)`,
    `sudo` asks you to confirm,
    and then it shows `TRIAL_KEY was added.`
4.  Open the rules.

    ```sh
    # any folder
    secret rules
    ```

    An editor opens a file that starts with `{`.
    It is the one in `VISUAL` or `EDITOR`,
    and `nano` or `vim` if neither is set.
5.  Replace everything in it with this.

    ```jsonc
    // ~/.config/secret/rules.jsonc
    {
      "secrets": {
        "TRIAL_KEY": {
          "goesTo": ["postman-echo[.]com"],
          "sentIn": ["authorization"]
        }
      }
    }
    ```

    The file shows the new text.
6.  Save it and close the editor.
    The terminal shows the changed lines and `Save these changes? (y or n)`.
7.  Type `y` and press **Enter**.
    It shows `Saved. The new rules count from now on.`
8.  Start a shell with stand-ins.

    ```sh
    # any folder
    secret shell
    ```

    It shows `This shell has stand-ins for TRIAL_KEY. To leave it, type: exit`.
9.  Send the key to a website that repeats what it receives.

    ```sh
    # any folder, in the secret shell
    curl --silent --header "authorization: Bearer $TRIAL_KEY" https://postman-echo.com/headers
    ```

    The answer has `"authorization":"Bearer made-up-value"` in it.
10. Look at what the shell itself has.

    ```sh
    # any folder, in the secret shell
    echo $TRIAL_KEY
    ```

    It shows a text that starts with `standin-TRIAL_KEY-`.

## What to check

Status:
TODO

- `secret doctor` in the secret shell shows `Everything is in order.`,
  or only the line about `sudo`.
- If it shows a line that starts with `PATH:`,
  another program could put a false `secret` in front of the real one.
  Add the line that it names.
- If it shows `is no stand-in in this shell`,
  a file that your shell reads when it starts sets the same variable.
  Programs then get the value from there.
- If it shows `sudo does not ask for your password on this computer`,
  any program you start can read every secret.
  Stand-ins then only help against accidents.
  That changes only when `sudo` asks again.
- To use a real key next,
  do steps 2 to 7 with its name and its sites.
  `README.md` beside this file says what rules can hold.
- As soon as you answer `n` for a secret,
  keep a copy of the master key `with-a-copy` outside of this computer.
  `secret key` shows it.
- Before you update the BIOS,
  type `secret before-bios-update`.

## Restore

Status:
TODO

1.  Leave the secret shell with `exit`.
    The line with `This shell has stand-ins` does not appear again.
2.  Remove everything that was installed.

    ```sh
    # any folder
    secret uninstall
    ```

    It shows `secret is uninstalled for` and your name.
    Your secrets,
    the rules and the master keys stay in `~/.config/secret`.
3.  Delete those as well,
    if you do not want to keep them.
    They cannot be brought back.

    ```sh
    # any folder
    sudo rm --recursive ~/.config/secret
    ```

    No output appears.
