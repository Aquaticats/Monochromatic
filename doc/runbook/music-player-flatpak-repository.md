# Operate the music player's Flatpak repository

The desktop player's Flatpak updates come from an OSTree repository served by a
Cloudflare Worker and R2 bucket,
both named `music-player-flatpak`,
at `https://music-player-flatpak.aquaticat.workers.dev`.
The Worker code and its routes are in
[`package/config/flatpak-r2-worker`](../../package/config/flatpak-r2-worker/README.md).
The release step is
[`music-player-flatpak-repository.ts`](../../package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts).
Nothing is created at Cloudflare or GitHub by the repository itself.

Commands a session can run come first per part;
the person-only steps are named.

## Bucket and Worker

A person runs `wrangler login` once and completes the browser and two-factor
prompt.
After that,
a session creates the bucket,
deploys the Worker and sets its write secret:

```sh
pants --no-pantsd run //:chromapm.install
./node_modules/.bin/launcher exec -- wrangler r2 bucket create music-player-flatpak
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy
```

Expected:
the bucket command prints `Creating bucket 'music-player-flatpak'`;
deploy prints `Deployed music-player-flatpak triggers` and the URL
`https://music-player-flatpak.aquaticat.workers.dev`.
To check a deploy without shipping it,
run `pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy.dry-run`.

Create the write token,
store it as the Worker secret,
and keep it only as a file for the GitHub secret:

```sh
umask 077
openssl rand --hex 32 > "$HOME/temp/flatpak-write-token.txt"
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.write-token < "$HOME/temp/flatpak-write-token.txt"
```

Remove the Worker secret with
`pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.remove`.
The Worker accepts `GET`,
`HEAD` and `PUT`;
it has no `DELETE` and serves only `repo/...` and the two root description
files.

## Signing key

The GPG key signs the repository summary and commits.
It is made without a passphrase because `flatpak build-import-bundle` runs
unattended in the release job.
Make it in a temporary home,
never in the person's own GnuPG home:

```sh
export GNUPGHOME="$HOME/temp/agent/flatpak-release-gpg"
mkdir --parents "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
gpg --batch --pinentry-mode loopback --passphrase '' \
  --quick-generate-key 'Music Player Flatpak release <an@aquati.cat>' rsa4096 sign never
gpg --batch --armor --export-secret-keys 'Music Player Flatpak release' > "$GNUPGHOME/flatpak-private.asc"
gpg --batch --armor --export 'Music Player Flatpak release' > "$GNUPGHOME/flatpak-public.asc"
```

Back up the private key encrypted to the same age identity as the Android
signing key,
beside the Android key in
`~/.config/monochromatic-dev/music-player-release-keys` (directory mode 700,
file mode 600):

```sh
SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --encrypt \
  --age "$(age-keygen -y "$HOME/.config/monochromatic-dev/age.txt")" \
  --input-type binary --output-type json "$GNUPGHOME/flatpak-private.asc" \
  > "$HOME/.config/monochromatic-dev/music-player-release-keys/music-player-flatpak-gpg.asc.sops.json"
```

Restore the armored private key with
`SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt --input-type json --output-type binary FILE`.
Delete the temporary home after the secrets are set;
keep no unencrypted copy of the private key.

## GitHub secrets

The job `publish-flatpak` uses the environment `music-player-flatpak` and reads
the two environment secrets
`MUSIC_PLAYER_FLATPAK_WRITE_TOKEN` and
`MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY`.
A session creates the environment and sets both secrets:

```sh
gh api --method PUT repos/Aquaticats/Monochromatic/environments/music-player-flatpak
gh secret set MUSIC_PLAYER_FLATPAK_WRITE_TOKEN --env music-player-flatpak \
  --repo Aquaticats/Monochromatic < "$HOME/temp/flatpak-write-token.txt"
gh secret set MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY --env music-player-flatpak \
  --repo Aquaticats/Monochromatic < "$GNUPGHOME/flatpak-private.asc"
```

Without both secrets the publish step prints that the Flatpak repository update
was left out and succeeds.
The person-only part is approving that the environment may hold secrets and
that `gh` is authenticated with repository administration permission.

## Changing the key

1.  Generate a new passphrase-free key as in "Signing key",
     and keep the old private key.
2.  Set `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` to both armored private keys
     concatenated,
     old first.
3.  Let one real release run.
     The step imports both,
     signs the commit and summary with both,
     writes both public keys into the summary and both root description files,
     and uploads the changed description files.
4.  Wait for installed clients to update once:
     they trust the new key from the summary metadata and `.flatpakrepo`.
5.  Remove the old key from the secret and replace
     `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` with the new key alone,
     then remove the old key from the encrypted backup to match.
6.  Back up the new key encrypted as in "Signing key".

A client that skips the overlap release may reject the new summary until its
remote trusts the new key;
re-adding the remote from
`https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo`
repairs it.

## When a publish fails

The publish job runs after the release is public,
has `continue-on-error: true`,
and never changes the release.
Read the failed step's log;
the error names the file,
status or tool that failed.

- Fix the cause and rerun only the failed `publish-flatpak` job.
  The program pulls the old summary and history,
  imports the same single file,
  and uploads the files that are still new or changed,
  with `repo/summary.idx` last.
  The old version stays available throughout.
- If the rerun says the repository already holds that commit,
  every file was uploaded before `repo/summary.idx`;
  check
  `curl --silent --show-error --head https://music-player-flatpak.aquaticat.workers.dev/repo/summary.idx`
  and the two root description URLs.
- The program never deletes from the bucket.
  Old content-addressed files and old deltas stay.
- A wrong or rotated signing key fails during import or signing,
  before any upload;
  set the correct `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` and rerun.

Progress is visible with
`curl --silent --show-error https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakrepo`.
