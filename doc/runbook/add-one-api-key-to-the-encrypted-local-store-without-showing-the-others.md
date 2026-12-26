# Add one API key to the encrypted local store without showing the others

## What this does

It puts one new key into `.env.local.json`,
the encrypted file at the root of this repository that holds the API keys of this computer.
No other key is shown,
and the new one is not shown either while you type it.
To change a key that is already there,
use [the runbook for replacing one](replace-one-api-key-in-the-encrypted-local-store-without-showing-the-others.md).

You do this by hand because only you have the key,
and it must not pass through an agent's conversation.
Everything else was tried first:
the commands of this runbook ran in fish and in bash,
in a throwaway home folder with made-up keys.

It is for a key on a single line.

## The short version

Type your key's name in place of `SOME_API_KEY`.

1.  `cd ~/Monochromatic` shows nothing.
2.  `jq 'has("SOME_API_KEY")' .env.local.json` shows `false`.
3.  The command in step 3 of "Steps" asks `Value:`.
    Paste the key and press **Enter**.
    It shows `saved SOME_API_KEY`.

## Setup

Status:
TODO

On a computer where the store is already in use,
only check that steps 3 and 4 show the two files.

1.  Install the three programs.
    This is for CachyOS and Arch Linux.
    Elsewhere,
    install `age`,
    `jq` and `sops` with the package manager of that system.

    ```sh
    # any folder
    sudo pacman --sync --needed age jq sops
    ```

    Afterwards `sops set --help` has `--value-stdin` in its output.
2.  Get the repository,
    if `~/Monochromatic` does not exist yet.

    ```sh
    # any folder
    git clone https://github.com/Aquaticats/Monochromatic.git ~/Monochromatic
    ```

    The last line ends with `done.`
3.  Look for the key that opens the store.

    ```sh
    # any folder
    ls ~/.config/monochromatic-dev/age.txt
    ```

    It shows the path of the file.
    If it shows `No such file or directory`,
    look at `~/.config/mise/age.txt`,
    its older place.
    If the file is there,
    use that path in every command of this runbook.
    If it is in neither place,
    make a new one:

    ```sh
    # any folder
    mkdir --parents ~/.config/monochromatic-dev
    age-keygen --output ~/.config/monochromatic-dev/age.txt
    ```

    It shows `Public key: age1` and more letters.
    A new one cannot open a store that was made with another one.
4.  Look for the store.

    ```sh
    # any folder
    ls ~/Monochromatic/.env.local.json
    ```

    It shows the path of the file.
    Only if it shows `No such file or directory`,
    make an empty one:

    ```sh
    # any folder
    bash -c 'cd ~/Monochromatic &&
      umask 077 &&
      echo "{}" |
      sops encrypt --age "$(age-keygen -y ~/.config/monochromatic-dev/age.txt)" \
        --filename-override .env.local.json --output .env.local.json'
    ```

    No output appears.

## Steps

Status:
TODO

1.  Go to the repository.

    ```sh
    # any folder
    cd ~/Monochromatic
    ```

    No output appears.
2.  Check that the name is still free.

    ```sh
    # ~/Monochromatic
    jq 'has("SOME_API_KEY")' .env.local.json
    ```

    It shows `false`.
    If it shows `true`,
    stop here:
    step 3 would replace the value without a warning.
3.  Start the command that saves the key.
    The name to change is the last word.

    ```sh
    # ~/Monochromatic
    bash -c 'read -r -s -p "Value: " value &&
      test -n "$value" &&
      printf %s "$value" |
      jq --raw-input --slurp . |
      SOPS_AGE_KEY_FILE=~/.config/monochromatic-dev/age.txt sops set --value-stdin .env.local.json "[\"$1\"]" &&
      echo "saved $1"' save SOME_API_KEY
    ```

    It shows `Value:` and waits.
    Paste nothing before that,
    because until then the terminal shows what you type.
4.  Paste the key and press **Enter**.
    Nothing appears while you paste.
    Then it shows `saved SOME_API_KEY`.
    If you press **Enter** without a value,
    it ends without that line and nothing is saved.

## What to check

Status:
TODO

1.  Look at what is in the file.

    ```sh
    # ~/Monochromatic
    jq --raw-output '.SOME_API_KEY' .env.local.json
    ```

    It shows a text that starts with `ENC[AES256_GCM,data:`,
    which is the encrypted key.
2.  Count the characters of the key,
    without showing it.

    ```sh
    # ~/Monochromatic
    bash -c 'SOPS_AGE_KEY_FILE=~/.config/monochromatic-dev/age.txt \
      sops decrypt --extract "[\"$1\"]" .env.local.json | wc --chars' count SOME_API_KEY
    ```

    It shows the length of your key.
    Another number means that something was missing or too much when you pasted.
    Then use the runbook for replacing a key.

## Restore

Status:
TODO

Do this only if you want the key gone again.

1.  Remove it.

    ```sh
    # ~/Monochromatic
    bash -c 'SOPS_AGE_KEY_FILE=~/.config/monochromatic-dev/age.txt \
      sops unset .env.local.json "[\"$1\"]"' remove SOME_API_KEY
    ```

    No output appears.
2.  Check that it is gone.

    ```sh
    # ~/Monochromatic
    jq 'has("SOME_API_KEY")' .env.local.json
    ```

    It shows `false`.
    The key still works at its provider until you revoke it there.
