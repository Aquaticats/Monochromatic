# Operate the music player's Flatpak repository

The desktop player's Flatpak updates come from an OSTree repository served by a Cloudflare Worker and R2 bucket,
both named `music-player-flatpak`,
at `https://music-player-flatpak.aquaticat.workers.dev`.
The Worker code and routes are in
[`package/config/flatpak-r2-worker`](../../package/config/flatpak-r2-worker/README.md).
The release step is
[`music-player-flatpak-repository.ts`](../../package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts).

Set up on 2026-12-26T01:22:00-05:00 (**Written by Claude**):
bucket,
Worker,
write token,
signing key with its encrypted backup,
and both secrets of the GitHub environment `music-player-flatpak`.
The first release after that day fills the bucket.
The sections up to "Check the deployment" are for setting it up anew;
run them in order from the checkout root.
One step needs a person,
and only when this computer is not signed in any more:
`wrangler login` opens a browser and asks for the two-factor prompt.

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
the bucket command prints `Creating bucket 'music-player-flatpak'...`
and `Created bucket 'music-player-flatpak' with default storage class of Standard.`;
deploy prints `Deployed music-player-flatpak triggers`
followed by `https://music-player-flatpak.aquaticat.workers.dev`.

To check the deploy without shipping it,
run `pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy.dry-run`,
which ends with `--dry-run: exiting now.`.

The Worker serves only `repo/...`,
`music-player.flatpakrepo` and `music-player.flatpakref`;
it accepts `GET`,
`HEAD` and `PUT`,
with no `DELETE`.

## 3. Write token

The token is made in a shell variable and handed to both places from there,
so it is written to no file:

```sh
env token="$(openssl rand -hex 32)" sh -c 'printf "%s" "$token" | ./node_modules/.bin/launcher exec -- wrangler secret put FLATPAK_WRITE_TOKEN --cwd package/config/flatpak-r2-worker; gh api --method PUT repos/Aquaticats/Monochromatic/environments/music-player-flatpak > /dev/null; printf "%s" "$token" | gh secret set MUSIC_PLAYER_FLATPAK_WRITE_TOKEN --env music-player-flatpak --repo Aquaticats/Monochromatic'
```

Expected:
`wrangler` prints `Success! Uploaded secret FLATPAK_WRITE_TOKEN`,
and `gh` exits 0.
A lost token is replaced by running this again.
Remove it with `pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.remove`.

## 4. Signing key and encrypted backup

The GPG key signs the repository commits and summary and the commit inside the single Flatpak file.
It has no passphrase because `flatpak build-import-bundle` runs unattended in the release job,
and no email address,
because its name becomes public.
It never reaches a disk in clear:
it is made in a folder that lives in memory only.
AppArmor lets `gpg` use a throwaway home under `~/temp/agent` and not under `/run/user`,
so the memory folder is mounted there,
in a namespace of its own that ends with the shell:

```sh
mkdir --parents "$HOME/temp/agent/flatpak-signing-key-in-memory"
unshare --user --map-root-user --mount bash
mount -t tmpfs -o mode=700,size=16m tmpfs "$HOME/temp/agent/flatpak-signing-key-in-memory"
exec unshare --user --map-user=1000 --map-group=1000 bash
cd "$HOME/temp/agent/flatpak-signing-key-in-memory"
df --output=fstype . | tail -1
mkdir --mode=700 home
env GNUPGHOME="$PWD/home" gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Music Player Flatpak release' rsa4096 sign never
env GNUPGHOME="$PWD/home" gpg --batch --armor --export-secret-keys 'Music Player Flatpak release' > key.asc
```

Expected:
`df` prints `tmpfs`;
stop when it prints anything else.

Back it up in the same shell,
encrypted to the same age identity as the Android signing key and beside it,
and compare:

```sh
env SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --encrypt --age "$(age-keygen -y "$HOME/.config/monochromatic-dev/age.txt")" --input-type binary --output-type json key.asc > "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
chmod 600 "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
env SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt --input-type json --output-type binary "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" | cmp - key.asc
```

Expected:
`cmp` prints nothing and exits 0.
Set the GitHub secret of section 5 from `key.asc` in this shell,
then stop the agent and leave;
the key is gone with the shell:

```sh
env GNUPGHOME="$PWD/home" gpgconf --kill gpg-agent
exit
```

To use the key again,
pipe the backup into the program that needs it,
as the `sops --decrypt` line shows,
and write it to no file outside such a memory folder.

## 5. GitHub environment and secrets

The workflow jobs `build-flatpak` and `publish-flatpak` use the environment `music-player-flatpak`
and read two environment secrets.
`build-flatpak` embeds the committed public key file in the single file and signs its commit with
`MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY`;
`publish-flatpak` also reads `MUSIC_PLAYER_FLATPAK_WRITE_TOKEN`.
Section 3 made the environment and the first of them;
the second is set in the shell of section 4:

```sh
cat key.asc | gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY --env music-player-flatpak --repo Aquaticats/Monochromatic
gh secret list --env music-player-flatpak --repo Aquaticats/Monochromatic
```

Expected:
each `gh secret set` exits 0 and prints the secret name;
the list prints two lines,
`MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` and `MUSIC_PLAYER_FLATPAK_WRITE_TOKEN`.

If a person's `gh` authentication is missing,
run `gh auth login` and follow its browser prompt before this section.
Without both secrets,
the publish step prints `Flatpak repository update was left out:`
and the job still succeeds.

## 6. Check the deployment before the first release

```sh
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo | head -5
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/repo/summary | head -5
```

Expected before any release:
both answer `HTTP/2 404`,
which proves the Worker is deployed and the empty bucket has no repository yet.
After the first real release,
the first answers `HTTP/2 200` with `cache-control: no-cache`,
and the second answers `HTTP/2 200` with `cache-control: no-store`.
`/repository-index.json` answers `HTTP/2 404`.


## Changing the key

1.  Make a second key as in section 4,
    named `Music Player Flatpak release 2`,
    and back it up beside the old one under a name of its own.
    In the same memory shell put both private keys,
    the old one first,
    into the workflow secret:

    ```sh
    env SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sh -c 'sops --decrypt --input-type json --output-type binary "$1"; cat key.asc' sh "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json" | gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY --env music-player-flatpak --repo Aquaticats/Monochromatic
    ```

    Put the public halves of both keys into the committed public key file,
    old key first,
    and commit and land that file before the overlap release:

    ```sh
    env GNUPGHOME="$HOME/temp/agent/flatpak-signing-key-in-memory/home" sh -c 'gpg --batch --armor --export "Music Player Flatpak release"; gpg --batch --armor --export "Music Player Flatpak release 2"' > package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc
    git commit --message 'feat(music-player): put both Flatpak signing public keys in the key file' -- package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc
    ```

2.  Let one real release run.
    The build job signs the single file's commit with both keys and embeds both public keys.
    The publish step compares both public halves with the committed public key file before it reads or uploads
    anything;
    a mismatch ends the step naming the public key file to renew,
    and nothing is uploaded.
    When they match,
    the step imports both keys,
    signs the commit and summary with both,
    writes both public keys into the summary and both root description files,
    and uploads the changed description files.

3.  Wait for installed clients to update once;
    they trust the new key from the summary metadata and `.flatpakrepo`.

4.  Set the secret to the new key alone from its backup,
    put only the new public key into
    `package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc`,
    commit and land that change before the next release,
    and delete the backup of the old one.
    The publish step refuses any release whose secret and committed public key file do not hold the same keys.

A client that skips the overlap release may reject the new summary until its remote trusts the new key;
re-adding the remote from `https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo` repairs it.

## When a publish fails

The `publish-flatpak` job runs after the release is public,
has `continue-on-error: true`,
and never changes or delays the release.
Read the failed step's log:

```sh
sh -c 'run_id=$(gh run list --workflow music-player-release.yml --limit 10 --json databaseId --jq ".[0].databaseId"); gh run view "$run_id" --json jobs --jq ".jobs[] | select(.name == \"publish-flatpak\") | {id: .databaseId, status: .status, conclusion: .conclusion}"; gh run view "$run_id" --log-failed > "$1"' sh "$HOME/temp/agent/publish-flatpak-failed.log"
```

Expected:
the job query prints one object with `"name"` omitted and `"status": "completed"`;
`"conclusion"` is `"failure"` when the publish failed,
`"success"` when it worked or was left out because secrets are absent,
and `"skipped"` on a dry run.
Read `$HOME/temp/agent/publish-flatpak-failed.log`;
the error names the file,
status or tool that failed.

Rerun only that job:

```sh
sh -c 'run_id=$(gh run list --workflow music-player-release.yml --limit 10 --json databaseId --jq ".[0].databaseId"); job_id=$(gh run view "$run_id" --json jobs --jq ".jobs[] | select(.name == \"publish-flatpak\") | .databaseId"); gh run rerun "$run_id" --job "$job_id"'
```

Expected:
the command prints the queued job and exits 0.
The rerun pulls the old summary and history,
imports the same single file,
and uploads the files that are still new or changed,
with `repo/summary` last.
The old version stays available throughout.

Check what the Worker serves:

```sh
curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/repo/summary
curl --silent --show-error https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo
```

Expected:
the `repo/summary` head answers `HTTP/2 200` with `cache-control: no-store`;
the `.flatpakrepo` answers 200 and includes `GPGKey=` followed by base64.
If the rerun says the repository already holds that commit,
every file was uploaded before `repo/summary`,
so both checks show the new repository.

A wrong or rotated signing key fails during import or signing before any upload;
set the correct `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` as in section 5 and rerun.
When the secret's public halves differ from the committed public key file,
the step ends before any read or upload and names the file to renew:
`package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc`.
The program never deletes from the bucket;
old content-addressed files and deltas stay,
and the Worker has no `DELETE` method.
