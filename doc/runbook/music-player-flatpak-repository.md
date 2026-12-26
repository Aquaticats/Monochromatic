# Operate the music player's Flatpak repository

The desktop player's Flatpak updates come from an OSTree repository served by a
Cloudflare Worker and R2 bucket,
both named `music-player-flatpak`,
at `https://music-player-flatpak.aquaticat.workers.dev`.
The Worker code and routes are in
[`package/config/flatpak-r2-worker`](../../package/config/flatpak-r2-worker/README.md).
The release step is
[`music-player-flatpak-repository.ts`](../../package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts).
Nothing is created at Cloudflare or GitHub until the commands below are run.

The repository does not exist yet.
Run the sections in order from the checkout root.
One person-only step comes first:
`wrangler login` opens a browser and asks for the two-factor prompt.
Every other command is run by the session.

## 1. Tools and Cloudflare sign-in

Install the locked tools:

```sh
pants --no-pantsd run //:chromapm.install
```

Expected:
the command ends with a `chromapm install` summary line and status 0.

A person signs in to Cloudflare once:

```sh
./node_modules/.bin/launcher exec -- wrangler login
```

Expected:
the browser opens the Cloudflare authorization page,
and the terminal prints `Successfully logged in.`

Check the account:

```sh
./node_modules/.bin/launcher exec -- wrangler whoami
```

Expected:
the output lists the account email `an@aquati.cat`.

## 2. Bucket and Worker

Create the bucket and deploy the Worker:

```sh
./node_modules/.bin/launcher exec -- wrangler r2 bucket create music-player-flatpak
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy
```

Expected:
the bucket command prints
`Creating bucket 'music-player-flatpak'...`
and
`Created bucket 'music-player-flatpak' with default storage class of Standard.`;
deploy prints
`Deployed music-player-flatpak triggers`
followed by `https://music-player-flatpak.aquaticat.workers.dev`.

To check the deploy without shipping it,
run `pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy.dry-run`,
which ends with `--dry-run: exiting now.`.

The Worker serves only `repo/...`,
`music-player.flatpakrepo` and
`music-player.flatpakref`;
it accepts `GET`,
`HEAD` and `PUT`,
with no `DELETE`.

## 3. Write token

Create the write token and store it as the Worker secret:

```sh
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
openssl rand --hex 32 | tr --delete '\n' > "$HOME/temp/agent/flatpak-write-token.txt"
wc --bytes "$HOME/temp/agent/flatpak-write-token.txt"
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.write-token < "$HOME/temp/agent/flatpak-write-token.txt"
```

Expected:
`wc --bytes` prints `64`;
the secret command prints
`✨ Success! Uploaded secret FLATPAK_WRITE_TOKEN`.

Confirm the secret is listed:

```sh
./node_modules/.bin/launcher exec -- wrangler secret list --cwd package/config/flatpak-r2-worker
```

Expected:
the output includes `FLATPAK_WRITE_TOKEN`.
Remove it with
`pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.remove`.

## 4. Signing key and encrypted backup

The GPG key signs the repository commits and summary.
It has no passphrase because `flatpak build-import-bundle` runs unattended in
the release job.
Make it in a temporary home,
never in the person's own GnuPG home:

```sh
export GNUPGHOME="$HOME/temp/agent/flatpak-release-gpg"
mkdir --parents "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
gpg --batch --pinentry-mode loopback --passphrase '' \
  --quick-generate-key 'Music Player Flatpak release <an@aquati.cat>' rsa4096 sign never
gpg --batch --with-colons --list-secret-keys | awk -F: '/^sec:/{found=1} found && /^fpr:/{print $10; exit}'
gpg --batch --armor --export-secret-keys 'Music Player Flatpak release' > "$GNUPGHOME/flatpak-private.asc"
gpg --batch --armor --export 'Music Player Flatpak release' > "$GNUPGHOME/flatpak-public.asc"
wc --bytes "$GNUPGHOME/flatpak-private.asc" "$GNUPGHOME/flatpak-public.asc"
```

Expected:
`gpg` prints `revocation certificate stored as ...`;
the fingerprint line prints one 40-character hex fingerprint;
`wc --bytes` prints two nonzero byte counts.

Back up the private key encrypted to the same age identity as the Android
signing key,
beside the Android key in
`~/.config/monochromatic-dev/music-player-release-keys`:

```sh
mkdir --parents "$HOME/.config/monochromatic-dev/music-player-release-keys"
chmod 700 "$HOME/.config/monochromatic-dev/music-player-release-keys"
SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --encrypt \
  --age "$(age-keygen -y "$HOME/.config/monochromatic-dev/age.txt")" \
  --input-type binary --output-type json "$GNUPGHOME/flatpak-private.asc" \
  > "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
chmod 600 "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt \
  --input-type json --output-type binary \
  "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" \
  | cmp - "$GNUPGHOME/flatpak-private.asc"
```

Expected:
`sops` exits 0 and `cmp` prints nothing with status 0.
The backup file must exist and be mode 600.

Restore the armored private key at any time with:

```sh
SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt \
  --input-type json --output-type binary \
  "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" \
  > "$HOME/temp/agent/flatpak-private-restored.asc"
```

Delete the temporary home after the secrets are set with its literal path,
for example `rm --recursive --force -- ~/temp/agent/flatpak-release-gpg`,
and keep no unencrypted copy of the private key.

## 5. GitHub environment and secrets

The workflow job `publish-flatpak` uses the environment
`music-player-flatpak`
and reads two environment secrets.
Create the environment and set both secrets:

```sh
gh api --method PUT repos/Aquaticats/Monochromatic/environments/music-player-flatpak >/dev/null
gh secret set MUSIC_PLAYER_FLATPAK_WRITE_TOKEN \
  --env music-player-flatpak --repo Aquaticats/Monochromatic \
  < "$HOME/temp/agent/flatpak-write-token.txt"
gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY \
  --env music-player-flatpak --repo Aquaticats/Monochromatic \
  < "$HOME/temp/agent/flatpak-release-gpg/flatpak-private.asc"
gh secret list --env music-player-flatpak --repo Aquaticats/Monochromatic
```

Expected:
each `gh secret set` exits 0 and prints the secret name;
the list prints two lines,
`MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` and
`MUSIC_PLAYER_FLATPAK_WRITE_TOKEN`.

If a person's `gh` authentication is missing,
run `gh auth login` and follow its browser prompt before this section.
Without both secrets,
the publish step prints
`Flatpak repository update was left out:`
and the job still succeeds.

## 6. Check the deployment before the first release

```sh
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo | head -5
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/repo/summary.idx | head -5
```

Expected before any release:
both answer `HTTP/2 404`,
which proves the Worker is deployed and the empty bucket has no repository yet.
After the first real release,
the first answers `HTTP/2 200` with `cache-control: no-cache`,
and the second answers `HTTP/2 200` with `cache-control: no-store`.
`/repository-index.json` answers `HTTP/2 404`.

Remove the local token file only after both GitHub secrets are confirmed:
`rm --force -- ~/temp/agent/flatpak-write-token.txt`.

## Changing the key

1.  Keep the old private key from the encrypted backup and generate a new
     passphrase-free key in a second temporary home:

    ```sh
    export GNUPGHOME="$HOME/temp/agent/flatpak-release-gpg-next"
    mkdir --parents "$GNUPGHOME"
    chmod 700 "$GNUPGHOME"
    gpg --batch --pinentry-mode loopback --passphrase '' \
      --quick-generate-key 'Music Player Flatpak release 2 <an@aquati.cat>' rsa4096 sign never
    gpg --batch --armor --export-secret-keys 'Music Player Flatpak release 2' \
      > "$GNUPGHOME/flatpak-private-next.asc"
    SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt \
      --input-type json --output-type binary \
      "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" \
      > "$GNUPGHOME/flatpak-private-old.asc"
    cat "$GNUPGHOME/flatpak-private-old.asc" "$GNUPGHOME/flatpak-private-next.asc" \
      > "$GNUPGHOME/flatpak-private-both.asc"
    ```

    Expected:
    `gpg` prints the new revocation certificate path,
    and the `cat` writes one file with two armored blocks.

2.  Put both keys,
    old first,
    into the workflow secret:

    ```sh
    gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY \
      --env music-player-flatpak --repo Aquaticats/Monochromatic \
      < "$HOME/temp/agent/flatpak-release-gpg-next/flatpak-private-both.asc"
    ```

    Expected:
    the command exits 0 and prints the secret name.

3.  Let one real release run.
     The step imports both keys,
     signs the commit and summary with both,
     writes both public keys into the summary and both root description
     files,
     and uploads the changed description files.

4.  Wait for installed clients to update once;
     they trust the new key from the summary metadata and `.flatpakrepo`.

5.  Replace the secret with the new key alone,
     then replace the encrypted backup and verify it:

    ```sh
    gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY \
      --env music-player-flatpak --repo Aquaticats/Monochromatic \
      < "$HOME/temp/agent/flatpak-release-gpg-next/flatpak-private-next.asc"
    SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --encrypt \
      --age "$(age-keygen -y "$HOME/.config/monochromatic-dev/age.txt")" \
      --input-type binary --output-type json \
      "$HOME/temp/agent/flatpak-release-gpg-next/flatpak-private-next.asc" \
      > "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
    SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt \
      --input-type json --output-type binary \
      "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" \
      | cmp - "$HOME/temp/agent/flatpak-release-gpg-next/flatpak-private-next.asc"
    ```

    Expected:
    both commands exit 0 and `cmp` prints nothing.

6.  Remove the two temporary key homes by their literal paths.

A client that skips the overlap release may reject the new summary until its
remote trusts the new key;
re-adding the remote from
`https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo`
repairs it.

## When a publish fails

The `publish-flatpak` job runs after the release is public,
has `continue-on-error: true`,
and never changes or delays the release.
Read the failed step's log:

```sh
run_id=$(gh run list --workflow music-player-release.yml --limit 10 \
  --json databaseId --jq '.[0].databaseId')
gh run view "$run_id" --json jobs \
  --jq '.jobs[] | select(.name == "publish-flatpak") | {id: .databaseId, status: .status, conclusion: .conclusion}'
gh run view "$run_id" --log-failed > "$HOME/temp/agent/publish-flatpak-failed.log"
```

Expected:
the job query prints one object with
`"name"` omitted and `"status": "completed"`;
`"conclusion"` is `"failure"` when the publish failed,
`"success"` when it worked or was left out because secrets are absent,
and `"skipped"` on a dry run.
Read `$HOME/temp/agent/publish-flatpak-failed.log`;
the error names the file,
status or tool that failed.

Rerun only that job:

```sh
job_id=$(gh run view "$run_id" --json jobs \
  --jq '.jobs[] | select(.name == "publish-flatpak") | .databaseId')
gh run rerun "$run_id" --job "$job_id"
```

Expected:
the command prints the queued job and exits 0.
The rerun pulls the old summary and history,
imports the same single file,
and uploads the files that are still new or changed,
with `repo/summary.idx` last.
The old version stays available throughout.

Check what the Worker serves:

```sh
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/repo/summary.idx
curl --silent --show-error https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo
```

Expected:
the summary head answers `HTTP/2 200` with `cache-control: no-store`;
the `.flatpakrepo` answers 200 and includes `GPGKey=` followed by base64.
If the rerun says the repository already holds that commit,
every file was uploaded before `repo/summary.idx`,
so both checks show the new repository.

A wrong or rotated signing key fails during import or signing before any
upload;
set the correct `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` as in section 5 and
rerun.
The program never deletes from the bucket;
old content-addressed files and deltas stay,
and the Worker has no `DELETE` method.
