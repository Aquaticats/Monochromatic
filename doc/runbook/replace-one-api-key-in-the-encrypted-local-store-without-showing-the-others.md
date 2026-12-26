# Replace one API key in the encrypted local store without showing the others

## What this does

It gives one key in `.env.local.json` a new value.
That is the encrypted file at the root of this repository that holds the API keys of this computer.
No other key is shown,
and neither the old value nor the new one is shown.
For a key that is not there yet,
use [the runbook for adding one](add-one-api-key-to-the-encrypted-local-store-without-showing-the-others.md).

You do this by hand because only you have the new key,
and it must not pass through an agent's conversation.
Everything else was tried first:
the commands of this runbook ran in fish and in bash,
in a throwaway home folder with made-up keys.

It is for a key on a single line.

## The short version

Type your key's name in place of `SOME_API_KEY`.

1.  `cd ~/Monochromatic` shows nothing.
2.  `jq 'has("SOME_API_KEY")' .env.local.json` shows `true`.
3.  `cp --preserve .env.local.json .env.local.json.before-replacing` shows nothing.
4.  The command in step 4 of "Steps" asks `Value:`.
    Paste the new key and press **Enter**.
    It shows `saved SOME_API_KEY`.
5.  When the new key works,
    `rm .env.local.json.before-replacing` shows nothing.

## Setup

Status:
TODO

1.  Check that the programs are there.

    ```sh
    # any folder
    sops set --help
    jq --version
    ```

    The first shows a text with `--value-stdin` in it,
    and the second shows `jq-` and a number.
2.  Check that the store and the key that opens it are there.

    ```sh
    # any folder
    ls ~/Monochromatic/.env.local.json ~/.config/monochromatic-dev/age.txt
    ```

    It shows both paths.

If one of them is missing,
follow "Setup" in
[the runbook for adding a key](add-one-api-key-to-the-encrypted-local-store-without-showing-the-others.md#setup).
It tells how to get each of them on a new computer.

## Steps

Status:
TODO

1.  Go to the repository.

    ```sh
    # any folder
    cd ~/Monochromatic
    ```

    No output appears.
2.  Check that the name is there.

    ```sh
    # ~/Monochromatic
    jq 'has("SOME_API_KEY")' .env.local.json
    ```

    It shows `true`.
    If it shows `false`,
    the name is spelled differently or the key was never added.
    `jq 'del(.sops) | keys' .env.local.json` shows all names and no values.
3.  Keep a copy of the store,
    which is encrypted as well.

    ```sh
    # ~/Monochromatic
    cp --preserve .env.local.json .env.local.json.before-replacing
    ```

    No output appears.
4.  Start the command that saves the key.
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
5.  Paste the new key and press **Enter**.
    Nothing appears while you paste.
    Then it shows `saved SOME_API_KEY`.
    If you press **Enter** without a value,
    it ends without that line and the old value stays.

## What to check

Status:
TODO

1.  Count the characters of the new key,
    without showing it.

    ```sh
    # ~/Monochromatic
    bash -c 'SOPS_AGE_KEY_FILE=~/.config/monochromatic-dev/age.txt \
      sops decrypt --extract "[\"$1\"]" .env.local.json | wc --chars' count SOME_API_KEY
    ```

    It shows the length of your new key.
    With another number,
    do steps 4 and 5 of "Steps" again.
2.  Check whether this shell still has the old value.

    ```sh
    # any folder
    bash -c 'test -v "$1" && echo "still set" || echo "not set"' look SOME_API_KEY
    ```

    It shows `not set`.
    If it shows `still set`,
    programs started from this shell go on using the old value,
    because a variable counts more than the store.
    Close that terminal and open a new one.
3.  Start the program that uses the key,
    and let it do one thing that needs the key.
    It works as before.
4.  Remove the copy with the old value.

    ```sh
    # ~/Monochromatic
    rm .env.local.json.before-replacing
    ```

    No output appears.
    Revoke the old key at its provider now,
    not earlier.

## Restore

Status:
TODO

Do this only if the new key does not work and the copy is still there.
It also undoes every other change to the store since you made the copy.

1.  Put the copy back.

    ```sh
    # ~/Monochromatic
    mv .env.local.json.before-replacing .env.local.json
    ```

    No output appears.
2.  Check that the copy is gone.

    ```sh
    # ~/Monochromatic
    ls .env.local.json.before-replacing
    ```

    It shows `No such file or directory`.
    The old key counts again,
    if you have not revoked it.
