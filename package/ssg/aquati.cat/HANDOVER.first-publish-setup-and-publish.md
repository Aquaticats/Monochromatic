# The first publish: the setup and publish runbook

**Unapproved and non-final.**
Every step is below,
with what it prints when it works.
The owner reads only the next section;
the session runs every other step with the access the owner handed over.

## Your steps, in short

Type these on the server,
in its virtual terminal.
Nothing is pasted:
long files come from this repository with `curl`
(`server-files-for-sysupdate/` and `caddy-site-block/`).
After each block,
compare with its **Expect** line,
and tell the session anything that differs.

### Before the first publish

```sh
B=https://raw.githubusercontent.com/Aquaticats/Monochromatic/main/package/ssg/aquati.cat
cd /tmp
```

The signing key's public half,
under both names systemd reads,
then a check that it verifies a signature the way systemd does:

```sh
sudo curl --fail --location --output /etc/systemd/import-pubring.pgp $B/server-files-for-sysupdate/import-pubring.pgp
sudo cp /etc/systemd/import-pubring.pgp /etc/systemd/import-pubring.gpg
for f in check.txt SHA256SUMS SHA256SUMS.gpg; do curl --fail --location --remote-name $B/server-files-for-sysupdate/signature-check/$f; done
cp /etc/systemd/import-pubring.pgp k.pgp
gpg --homedir "$(mktemp --directory)" --no-default-keyring --keyring ./k.pgp --verify SHA256SUMS.gpg SHA256SUMS
```

**Expect** `Good signature from "aquati.cat builds <an@aquati.cat>"`
(a warning that the key is not certified is normal).

The updater,
the download helper it runs,
the version,
and the reach to GitHub's downloads.
On Ubuntu 24.04 the updater sits in `/usr/lib/systemd/` and not on `PATH`,
so `command -v` finds nothing,
and the helper `systemd-pull` comes in the separate package `systemd-container`:

```sh
sudo apt update
sudo apt install --yes systemd-container
ls -l /usr/lib/systemd/systemd-sysupdate /usr/lib/systemd/systemd-pull
/usr/lib/systemd/systemd-sysupdate --version | head -1
curl --location --silent --output /dev/null --write-out '%{http_code}\n' https://github.com/cli/cli/releases/download/v2.106.0/gh_2.106.0_checksums.txt
```

**Expect** two lines beginning `-rwxr-xr-x`,
then `systemd 255` or newer,
then `200`.
`apt` may also upgrade `systemd` itself,
because `systemd-container` needs the same build;
that is normal.

The transfer file,
the service and the timer,
then a check that the updater reads them and reaches GitHub,
with the timer left off until the first publish.
The transfer file's name ends in `.conf`,
the only ending systemd 255 reads;
the first line removes a `.transfer` copy,
if an earlier version of these steps put one there:

```sh
sudo rm --force /etc/sysupdate.d/70-aquati.cat.transfer
sudo curl --fail --location --create-dirs --output /etc/sysupdate.d/70-aquati.cat.conf $B/server-files-for-sysupdate/70-aquati.cat.conf
sudo curl --fail --location --output /etc/systemd/system/aquati.cat-sysupdate.service $B/server-files-for-sysupdate/aquati.cat-sysupdate.service
sudo curl --fail --location --output /etc/systemd/system/aquati.cat-sysupdate.timer $B/server-files-for-sysupdate/aquati.cat-sysupdate.timer
sudo systemctl daemon-reload
sudo mkdir --parents /srv/aquati.cat/releases
sudo /usr/lib/systemd/systemd-sysupdate list
```

**Expect** a line ending `releases/latest/download/SHA256SUMS failed with code 404.`:
no release exists before the first publish,
and that line shows the updater read the file and reached GitHub.
`No transfer definitions found.` means the file is not in place.

The seed,
so the site never answers empty,
from the tree today's block serves:

```sh
grep -n 'root' /etc/caddy/Caddyfile
sudo mkdir --parents /srv/aquati.cat/releases
sudo cp --archive /srv/ssg-test /srv/aquati.cat/releases/aquati.cat_0.0.0-seed
sudo ln --symbolic aquati.cat_0.0.0-seed /srv/aquati.cat/releases/current
sudo chmod 0755 /srv/aquati.cat /srv/aquati.cat/releases
```

**Expect** the `grep` to show `root * /srv/ssg-test` in the `aquati.cat` block
(if it names another folder,
use that one in the `cp` line),
and the rest to print nothing.

The Caddy block,
kept in its own file and imported where the old block stood:

```sh
sudo cp --archive /etc/caddy/Caddyfile /etc/caddy/Caddyfile.before-the-aquati.cat-site-update
sudo curl --fail --location --output /etc/caddy/aquati.cat.caddy $B/caddy-site-block/Caddyfile
sudo nano /etc/caddy/Caddyfile
```

In the editor,
delete the whole `aquati.cat { ... }` block
and type in its place the one line `import /etc/caddy/aquati.cat.caddy`,
then save (**Ctrl+O**,
**Enter**) and quit (**Ctrl+X**).

```sh
sudo caddy validate --config /etc/caddy/Caddyfile
sudo systemctl reload caddy
curl --silent --head https://aquati.cat/ | grep -i cache-control
```

**Expect** a line ending `Valid configuration`,
then `cache-control: no-cache`.
If `validate` fails,
put the copy back with `sudo cp --archive /etc/caddy/Caddyfile.before-the-aquati.cat-site-update /etc/caddy/Caddyfile`
and tell the session.

### At the first publish

Since 2026-12-04 a publish asks for no approval
(the `site-publish` environment's required reviewer was removed at your request),
so there is nothing to approve.
When the session says the release exists,
turn on the timer,
install the release at once,
and read which build the site serves:

```sh
sudo systemctl enable --now aquati.cat-sysupdate.timer
sudo systemctl start aquati.cat-sysupdate.service
readlink /srv/aquati.cat/releases/current
```

**Expect** a line beginning `Created symlink`,
nothing from `start` (it can take a minute),
and a name beginning `aquati.cat_2026` from `readlink`.
If `start` answers `Job for aquati.cat-sysupdate.service failed`,
run `sudo journalctl --unit aquati.cat-sysupdate.service --lines 30`
and tell the session what it shows.

### A week after the first publish

```sh
readlink /srv/aquati.cat/releases/current
sudo rm --recursive /srv/aquati.cat/releases/aquati.cat_0.0.0-seed /srv/ssg-test
```

**Expect** a name beginning `aquati.cat_2026` from `readlink`
(if it prints `aquati.cat_0.0.0-seed`,
stop and tell the session),
then nothing.

### In 2028, before 2028-12-02 (issue #6907)

The session makes a new key and updates the two files in `server-files-for-sysupdate/`;
then repeat the key block under "Before the first publish" and tell the session,
which publishes once at once.


## Every step, in full

**Unapproved and non-final.**
Written 2026-12-03 by a Pi run,
not run end to end by anyone,
and nobody has declared it complete.
Its source is `DESIGN.site-update-of-2026-12.md`,
Part 4 ("The owner's runbook"),
with Part 3
for the files and commands those steps write,
and `TODO.site-update-decisions-and-open-questions.md` for the decisions behind them.
What it could not verify is listed at its end.

Read it once end to end before step 1.
Every step says which machine it runs on,
what it needs,
what to do,
and what you will see when it worked.

## What this proves

When this runbook is done,
these are the facts a visitor's browser and a check can see:

- `https://aquati.cat/` serves a build id that also answers `https://aquati.cat/site-build.json`,
  and that build
  came from one release of `Aquaticats/aquati.cat-builds` whose signature the server verified before installing it.
- `amazon.aquati.cat`,
  `mirror.amazon.aquati.cat` and `fastly.aquati.cat` each serve their own copy of that same build id,
  so all three keep answering while the Hetzner server is down.
- One command,
  `publish:verify`,
  asks all four names and prints one line per assertion,
  so "one build in four places" is a measurement and not an intention.
- HTML answers `no-cache`,
  a fingerprinted asset answers `public, max-age=31536000, immutable`,
  and a missing path answers the site's own not-found page with `no-store`,
  on the origin at least.
- A later publish is one workflow dispatch:
  nothing on your workstation and nothing on the server runs by hand except,
  once every two years,
  the signing key's renewal.

## Who runs each step

On 2026-12-03 the owner granted the session the runbook's steps
("I'm granting you permission to do everything you wrote.",
recorded in `TODO.site-update-decisions-and-open-questions.md`) and handed over access:
an `aws login` console session,
a stored Fastly CLI token,
and the publishing token of step 2,
which the owner made in the browser,
because GitHub makes fine-grained tokens only there.

- **The session** runs steps 1 to 3 except step 3's server half,
  7 to 13,
  step 14's dispatch,
  17 to 19,
  and step 21's workstation half,
  with the owner's own AWS and Fastly sessions.
  Step 8's throwaway role and throwaway Fastly token are not made:
  they existed to give an agent narrow access,
  and the session holds the owner's sessions instead.
  The throwaway bucket,
  distribution and Compute service are still made,
  and step 12 deletes them.
- **The owner** keeps the server steps ("I keep the server steps"):
  step 3's items 6 to 10,
  steps 4,
  5,
  6,
  15,
  16 and 20,
  and step 21's key copy,
  because no SSH access to the server is shared.
- **The owner** gave each publish its one approval in step 14 until 2026-12-04,
  when the owner asked that publishes run without one ("Can you make everything like this auto approve?");
  the `site-publish` environment now has no required reviewer and accepts runs from `main` only.
- **The signing key.**
  The first try was stopped by an AppArmor denial,
  not by an agent's confinement:
  the `gpg` profile refused gpg's lock file in a throwaway home under `~/temp/agent`.
  The profiles were widened
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`),
  and the session made the key on 2026-12-03.

## The machines, and what runs where

Which machine each block runs on.
Every step repeats its own line.

- **Your workstation.**
  This repository's checkout,
  `gh`,
  `gpg`,
  `aws`,
  `fastly` and `mise`,
  plus the browser tabs for GitHub,
  the AWS console and the Fastly control panel.
  Steps 1 to 3,
  7 to 14 and 17 to 19 start here,
  and so does step 21.
- **The Hetzner server over SSH.**
  With `sudo` on it:
  steps 4 to 6,
  15,
  step 16's journal reads,
  and steps 20 and 21's key copy.
- **The AWS console.**
  The bucket,
  the OAC,
  the OIDC provider,
  the roles and the distribution edits:
  steps 7 to 9 and 17.
- **The Fastly control panel.**
  The two Compute services,
  the domain move and the token:
  steps 8,
  10 to 12 and 18.
- **GitHub in the browser or through `gh`.**
  The builds repository,
  its immutability setting,
  the secrets,
  the variables,
  the environment and the workflow dispatch:
  steps 1 to 2,
  8,
  10 to 12 and 14 to 15.
- **A GitHub runner.**
  The publish itself,
  started by you in step 14.
  Nothing of it runs on your machine.

## Setup

Status:
TODO | DONE

What to have in place before step 1:

- A terminal on your workstation,
  in a checkout of `Aquaticats/Monochromatic` at the commit you will publish.
- `mise` installed,
  and the repository's toolchain installed once:
  `mise run chromapm:install` from the repository root.
  Expected:
  it ends with no error and prints the tools it installed or found.
- The programs the steps call,
  all on `PATH`:
  run `command -v git gh gpg curl jq dig aws fastly sudo scp ssh`.
  Expected:
  one path per name and no line saying `not found`.
  If `aws` or `fastly` is missing,
  install it with your system's package manager or from the vendor's own installer;
  neither is in this repository's toolchain.
- `gh` signed in as an account that administers `Aquaticats/Monochromatic` and can create a repository in `Aquaticats`:
  `gh auth status`.
  Expected:
  a line naming the account,
  the host `github.com`,
  and no line containing `error`.
- Browser tabs signed in to,
  in this order of use:
  GitHub,
  the AWS console for the account that owns the two `amazon.aquati.cat` names,
  the Fastly control panel as an account that can create automation tokens (only a superuser can;
  Fastly's own account-token page says so),
  and,
  separately,
  `aws` configured on the workstation with a credential that can read and change CloudFront,
  S3 and IAM.
- SSH to the server,
  and `sudo` on it:
  `ssh <server> sudo --validate`.
  Expected:
  it exits with no output and no password prompt left standing.
- A password manager entry ready for step 3,
  because the file step 3 keeps must be findable in two years.

## Steps

Status:
TODO | DONE

Six phases follow,
each with its own marker,
so you can stop at any phase boundary and resume there.
The numbers are the design's,
and other documents cite them by number.

### Phase A, once: the builds repository, the token and the signing key (steps 1 to 3)

Status:
TODO | DONE

#### Step 1. Create the builds repository

**Runs on your workstation.**

1.  Run `gh repo create Aquaticats/aquati.cat-builds --public --add-readme`.
    Expected:
    a line ending `Created repository Aquaticats/aquati.cat-builds on GitHub`.
    The README is the one commit this repository will ever hold,
    and it must exist:
    a repository with no commit has no default branch,
    and the first release's tag has nothing to name.
2.  Check the default branch:
    `gh api repos/Aquaticats/aquati.cat-builds --jq .default_branch`.
    Expected:
    `main`.
3.  Open `https://github.com/Aquaticats/aquati.cat-builds/settings` in the browser.
    Expected:
    the repository's **Settings** page,
    with the **General** section open.
4.  Scroll to the **Releases** section and select **Enable release immutability**.
    Expected:
    the button no longer offers to enable it,
    and the page states immutability applies to future releases.
5.  Check the setting from the terminal:
    `gh api repos/Aquaticats/aquati.cat-builds/immutable-releases`.
    Expected:
    `{"enabled":true}`.
    Anything else is a stop:
    a release whose assets can be replaced is not a commit point for the origin.

#### Step 2. Create the publishing token and store it

**Runs on your workstation and one GitHub page.**

1.  Open `https://github.com/settings/personal-access-tokens/new`.
    Expected:
    the **New fine-grained personal access token** page.
2.  Set **Resource owner** to `Aquaticats`,
    **Repository access** to **Only select repositories**,
    and select `aquati.cat-builds` alone.
    Expected:
    the repository box lists `Aquaticats/aquati.cat-builds` and nothing else.
3.  Under **Permissions**,
    open **Repository permissions**,
    set **Contents** to **Read and write**,
    and leave every other permission at **No access**.
    Expected:
    the permission summary names exactly one permission,
    `Contents: Read and write`.
4.  Set an expiry you will remember,
    select **Generate token**,
    and copy the value that appears once.
    Expected:
    the value is shown once and cannot be read again.
5.  Store it as the repository secret:
    `gh secret set SITE_BUILDS_TOKEN --repo Aquaticats/Monochromatic`,
    then paste the token at the prompt.
    Expected:
    a line beginning with a check mark and naming `SITE_BUILDS_TOKEN`.
6.  Check what the token cannot do,
    by pointing one call at this repository:
    `GH_TOKEN=<the token you copied> gh api repos/Aquaticats/Monochromatic`.
    Expected:
    an error naming `HTTP 404 (Not Found)` and a nonzero exit,
    because the token reaches one repository and not this one.
7.  Check the secret is listed:
    `gh secret list --repo Aquaticats/Monochromatic`.
    Expected:
    a row naming `SITE_BUILDS_TOKEN` and the date you set it.

#### Step 3. Create the signing key and put its public half on the server

**Runs on your workstation for the key and on the server for the checks.**
The key is made in your own terminal.

The session made this key on 2026-12-03:
fingerprint `890E1591DEC6CCAE41F1C301D636EEEFA98CEAD6`,
expiring 2028-12-02,
with `SITE_BUILDS_GPG_KEY` and `SITE_BUILDS_GPG_PASSPHRASE` set.
Items 6 to 10 are the owner's,
on the server,
and use `site-builds-public.pgp`,
the binary export of item 2.

1.  In your own terminal,
    create a private keyring and the key:
    ```sh
    # The first line keeps this key out of every other key you hold.
    export GNUPGHOME="$(mktemp --directory)"
    gpg --quick-generate-key "aquati.cat builds <an@aquati.cat>" ed25519 sign 2y
    ```
    Expected:
    a passphrase prompt asking for a passphrase twice,
    then a line naming the new key id,
    a line `gpg: revocation certificate stored as`,
    and no error.
    The `2y` is the expiry,
    and step 21 renews it.
2.  Read the fingerprint back and export both halves:
    ```sh
    FINGERPRINT="$(gpg --list-keys --with-colons | awk -F: '/^fpr/ {print $10; exit}')"
    printf '%s\n' "$FINGERPRINT"
    gpg --armor --export-secret-keys "$FINGERPRINT" > site-builds-secret.asc
    gpg --armor --export "$FINGERPRINT" > site-builds-public.asc
    # The server's keyring: binary, because systemd-pull hands the file to gpg --keyring=,
    # which reads no armored file.
    gpg --export "$FINGERPRINT" > site-builds-public.pgp
    ```
    Expected:
    the fingerprint prints as forty hexadecimal characters in groups,
    the two `.asc` files begin with `-----BEGIN PGP`,
    and `file site-builds-public.pgp` names `OpenPGP Public Key`.
    Write the fingerprint into your values file as `<fingerprint>`.
3.  Read the key's expiry,
    for the reminder issue of the next step:
    `gpg --list-keys "$FINGERPRINT"`.
    Expected:
    a line beginning `pub` with a field shaped `[expires: 2028-12-03]`;
    note that date.
4.  Store the secret key and its passphrase:
    ```sh
    gh secret set SITE_BUILDS_GPG_KEY --repo Aquaticats/Monochromatic < site-builds-secret.asc
    gh secret set SITE_BUILDS_GPG_PASSPHRASE --repo Aquaticats/Monochromatic
    ```
    Expected:
    two lines,
    each beginning with a check mark and naming the secret you set;
    the second reads the passphrase from the prompt,
    so nothing of it reaches your shell history.
5.  Keep one copy of `site-builds-secret.asc` where you can reach it in two years,
    an age-encrypted file or an attachment in your password manager.
    Expected:
    the copy exists and you have opened it once to prove it.
    A GitHub secret cannot be read back,
    and step 21 re-imports this file to extend the same fingerprint.
6.  Copy the public key to the server:
    `scp site-builds-public.pgp <server>:/tmp/site-builds-public.pgp`.
    Expected:
    no output and exit 0.
7.  On the server,
    write it under both names `systemd` reads:
    ```sh
    # systemd before 258 reads only .gpg, and 258 and later read .pgp first.
    sudo install --owner=root --group=root --mode=0644 \
      /tmp/site-builds-public.pgp /etc/systemd/import-pubring.pgp
    sudo install --owner=root --group=root --mode=0644 \
      /tmp/site-builds-public.pgp /etc/systemd/import-pubring.gpg
    sudo rm /tmp/site-builds-public.pgp
    ```
    Expected:
    no output,
    and `sudo ls --format=long /etc/systemd/import-pubring.pgp /etc/systemd/import-pubring.gpg` shows two files,
    both `-rw-r--r--` and owned by `root root`.
8.  On your workstation,
    sign one file with the new key:
    ```sh
    mkdir --parents signature-check && cd signature-check
    printf 'aquati.cat signature check\n' > check.txt
    sha256sum --binary check.txt > SHA256SUMS
    gpg --detach-sign --local-user "$FINGERPRINT" --output SHA256SUMS.gpg SHA256SUMS
    scp check.txt SHA256SUMS SHA256SUMS.gpg <server>:/tmp/
    ```
    Expected:
    the passphrase prompt once,
    then exit 0,
    and three files copied with no output.
9.  On the server,
    verify it with both keyrings,
    which is what proves `gpg` reads that form from each:
    ```sh
    gpg --no-default-keyring --keyring /etc/systemd/import-pubring.pgp --verify /tmp/SHA256SUMS.gpg /tmp/SHA256SUMS
    gpg --no-default-keyring --keyring /etc/systemd/import-pubring.gpg --verify /tmp/SHA256SUMS.gpg /tmp/SHA256SUMS
    sudo gpg --no-default-keyring --keyring /etc/systemd/import-pubring.pgp --list-keys
    ```
    Expected:
    each verify prints `gpg: Good signature from "aquati.cat builds <an@aquati.cat>"` and exits 0.
    `gpg` also prints `gpg: WARNING: This key is not certified with a trusted signature!`,
    followed by the sentence `There is no indication that the signature belongs to the owner.` on a keyring that
    holds no trust decision about this key;
    those two lines are not a failure,
    and the `Good signature from` line is what matters.
    The `--list-keys` line names one key and no more than one.
10. On the server,
    remove the check files:
    `sudo rm /tmp/check.txt /tmp/SHA256SUMS /tmp/SHA256SUMS.gpg`.
    Expected:
    no output.
    Do not skip this,
    and do not remove anything else from `/tmp`.
11. Open the reminder issue,
    so the expiry date is not a thing anyone has to remember:
    ```sh
    # Fill in the date step 3 printed, from the key's [expires: ...] field.
    gh issue create --repo Aquaticats/Monochromatic \
      --title 'Renew the aquati.cat build signing key by <that date>' \
      --body 'Runbook step 21 of package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md.
    An expired key stops every install with no build arriving.'
    ```
    Expected:
    a line naming the new issue's address.
12. Delete the private keyring from your workstation.
    Print its path with `printf '%s\n' "$GNUPGHOME"`,
    copy that path out by hand,
    then run `gpgconf --kill gpg-agent` and `rm --recursive --force <that path>` with the path written out.
    Expected:
    `ls` on that path answers `No such file or directory`.
    Never delete it through the variable.
13. Delete the exported files and the check folder you no longer need:
    `rm site-builds-public.asc site-builds-public.pgp signature-check/check.txt signature-check/SHA256SUMS signature-check/SHA256SUMS.gpg`.
    Expected:
    the files are gone and `site-builds-secret.asc` is not in your checkout;
    move or delete it too once the password-manager copy is proven.

### Phase B, once: the server's tool, the transfer file, the seed and the Caddy block (steps 4 to 6)

Status:
TODO | DONE

#### Step 4. Check the server's tool, its signing programs and its reach

**Runs on the server.**

Repeat this step after any OS upgrade.

1.  On the server,
    find the binary and read its version:
    ```sh
    command -v systemd-sysupdate || ls --format=long /usr/lib/systemd/systemd-sysupdate
    $(command -v systemd-sysupdate || echo /usr/lib/systemd/systemd-sysupdate) --version
    ```
    Expected:
    a path,
    then a line beginning `systemd 251` or higher,
    with `+CURL` among its features.
    Some distributions keep the binary at `/usr/lib/systemd/systemd-sysupdate` and not on `PATH`.
    Ubuntu 24.04 is one:
    its `systemd` package ships that file at `systemd 255 (255.4-1ubuntu8.19)`,
    so `command -v` prints nothing there and the `ls` line prints the file
    (the owner's server,
    2026-12-04,
    and an `ubuntu:24.04` container the same day).
    Write the path you saw into your values file as `<sysupdate path>`.
    Exit if the version is below 251:
    upgrade the server's `systemd` first,
    and if it cannot be upgraded,
    stop and return to the session,
    because the alternative is a program of ours on the server and that route is ruled out.
2.  Install and check the signing programs.
    `systemd-sysupdate` runs `systemd-pull` for every download,
    and Debian and Ubuntu ship it in the separate package `systemd-container`
    (Ubuntu 24.04's file list:
    `systemd-container: /usr/lib/systemd/systemd-pull`,
    measured 2026-12-04),
    so on those run `sudo apt update` and `sudo apt install --yes systemd-container` first.
    That package needs `libsystemd-shared` at its own exact build
    (Ubuntu 24.04:
    `libsystemd-shared (= 255.4-1ubuntu8.19)`),
    so on a server behind on updates `apt` upgrades `systemd` with it.
    Then check `command -v gpg` and `ls --format=long /usr/lib/systemd/systemd-pull`.
    Expected:
    `/usr/bin/gpg`,
    and one `-rwxr-xr-x` line for `systemd-pull`.
    If either is missing on another distribution,
    install the package that ships it and repeat this step.
3.  On your workstation,
    pick a release asset that exists,
    because the builds repository has none yet:
    ```sh
    gh release view --repo systemd/systemd --json tagName --jq .tagName
    gh release view --repo systemd/systemd --json assets --jq '.assets[].name' | head -5
    ```
    Expected:
    one tag,
    then a short list of asset names.
    Compose `https://github.com/systemd/systemd/releases/download/<tag>/<name>` from them,
    with a name you actually saw.
4.  On the server,
    measure the reach,
    both hops included:
    ```sh
    curl --location --max-time 20 --output /dev/null \
      --write-out '%{http_code} %{remote_ip}\n' \
      '<the asset URL you composed>'
    ```
    Expected:
    `200` and an address inside `185.199.108.0/22`,
    for example `200 185.199.108.153`.
    A `404` means the name does not exist and proves nothing;
    pick another from the list of step 3.
    Exit if the code is not `200`:
    an agent widens `package/config/tofu/hetzner.tf` in a commit and you apply it,
    then repeat this step.

#### Step 5. Install the transfer file, the service and the timer

**Runs on the server as root.**

Write the three files verbatim,
with `<sysupdate path>` in `ExecStart`.

1.  Write the transfer file with `sudo` and your editor:
    ```ini
    # /etc/sysupdate.d/70-aquati.cat.conf
    # Reads the site build from the builds repository's newest release.
    # Named .conf because systemd 255 (Ubuntu 24.04) reads only .conf files from sysupdate.d (src/sysupdate/sysupdate.c:106 at v255),
    # and later releases read .transfer files first and fall back to .conf when there are none (sysupdate.c:230-236 at v257).
    # Verify=yes checks SHA256SUMS.gpg against the system keyring, which step 3 wrote
    # under both names systemd reads.
    [Transfer]
    Verify=yes

    [Source]
    Type=url-tar
    Path=https://github.com/Aquaticats/aquati.cat-builds/releases/latest/download
    MatchPattern=aquati.cat_@v.tar

    [Target]
    Type=directory
    Path=/srv/aquati.cat/releases
    MatchPattern=aquati.cat_@v
    CurrentSymlink=current
    InstancesMax=3
    ```
    Expected:
    the file exists and is readable by root,
    for example `sudo ls --format=long /etc/sysupdate.d/70-aquati.cat.conf`.
    If an earlier version of this step wrote `/etc/sysupdate.d/70-aquati.cat.transfer`,
    remove that file:
    systemd 257 and later read `.transfer` files first and skip `.conf` while one is there.
2.  Write the service,
    with the full path step 4 printed:
    ```ini
    # /etc/systemd/system/aquati.cat-sysupdate.service
    [Unit]
    Description=Install the newest aquati.cat site build
    After=network-online.target
    Wants=network-online.target

    [Service]
    Type=oneshot
    ExecStart=<sysupdate path> update
    ```
    Expected:
    the file exists under `/etc/systemd/system/`.
3.  Write the timer:
    ```ini
    # /etc/systemd/system/aquati.cat-sysupdate.timer
    [Unit]
    Description=Check for a new aquati.cat site build every five minutes

    [Timer]
    OnBootSec=2min
    OnUnitActiveSec=5min
    RandomizedDelaySec=30s
    Unit=aquati.cat-sysupdate.service

    [Install]
    WantedBy=timers.target
    ```
    Expected:
    the file exists under `/etc/systemd/system/`.
4.  Reload the manager's unit files:
    `sudo systemctl --no-ask-password daemon-reload`.
    Expected:
    no output.
5.  Prove the updater reads the transfer file and reaches GitHub:
    `sudo mkdir --parents /srv/aquati.cat/releases`,
    then `sudo <sysupdate path> list`.
    The folder must exist first
    (step 6 seeds it):
    without it systemd 255 answers `Failed to resolve '/srv/aquati.cat/releases' (relative to '/'): No such file or directory`.
    Expected while no release exists:
    it ends nonzero,
    with a line ending `releases/latest/download/SHA256SUMS failed with code 404.`;
    `No transfer definitions found.` means the file is missing or its name does not end in `.conf`.
    Measured on systemd 255 (Ubuntu 24.04,
    in a container) against this exact file on 2026-12-04.
    This check fetches,
    because systemd 255 has no `--offline`
    (it answers `unrecognized option '--offline'`).
6.  Optional,
    and an inference this step's own run settles:
    start the service once by hand with `sudo systemctl --no-ask-password start aquati.cat-sysupdate.service`,
    then read `sudo journalctl --unit aquati.cat-sysupdate.service --since=-5min --lines=40`.
    Expected while no release exists:
    it ends nonzero with a journal line beginning `HTTP request to` and ending `failed with code 404.`,
    beside a line beginning `Failed to retrieve image file.`,
    and nothing installs.
    Measured on this machine on 2026-12-03 against the same transfer file and address.
7.  Do not enable the timer.
    Step 15 enables it at the first publish,
    once a release exists;
    a timer enabled now would log that failed fetch every five minutes until then.

#### Step 6. Seed the releases directory, then paste the site block

**Runs on the server as root and in the repository for the block.**

Do the seed first:
the site must never answer empty.

1.  Make the directory tree and the seed:
    ```sh
    sudo mkdir --parents /srv/aquati.cat/releases
    sudo cp --archive /srv/ssg-test /srv/aquati.cat/releases/aquati.cat_0.0.0-seed
    sudo ln --symbolic aquati.cat_0.0.0-seed /srv/aquati.cat/releases/current
    sudo chmod 0755 /srv/aquati.cat /srv/aquati.cat/releases
    ```
    Expected:
    `readlink /srv/aquati.cat/releases/current` prints `aquati.cat_0.0.0-seed`,
    and `sudo ls --format=long /srv/aquati.cat/releases` lists the symlink and one directory.
    The name must sort older
    than the first real build,
    which `0.0.0-seed` does,
    and it must satisfy `aquati.cat_@v`.
2.  Find the server's Caddyfile and keep a copy of it before you touch it:
    `sudo systemctl --no-ask-password show --property=ExecStart caddy` prints the `--config` path,
    or read `sudo systemctl --no-ask-password cat caddy.service`.
    Expected:
    a path such as `/etc/caddy/Caddyfile`.
    Then `sudo cp --archive <that path> <that path>.before-the-aquati.cat-site-update`.
    Expected:
    no output,
    and `sudo ls --format=long <that path>.before-the-aquati.cat-site-update` names one file.
    That copy is what Restore uses.
3.  In that file,
    replace the whole `aquati.cat { ... }` block with exactly this,
    and nothing else:
    ```caddyfile
    # package/ssg/aquati.cat/caddy-site-block/Caddyfile
    # The site block the server must hold. Paste only this file's content, not the stand-in beside it.
    aquati.cat {
    	log
    	import tls13

    	root * /srv/aquati.cat/releases/current
    	try_files {path} {path}.html {path}/index.html

    	# Written order is load bearing: an unfiltered header route sorts after a
    	# matcher-bearing one, so without route the immutable value loses to no-cache.
    	route {
    		header Cache-Control "no-cache"
    		@hashed path_regexp \.[0-9a-f]{10}\.
    		header @hashed Cache-Control "public, max-age=31536000, immutable"
    		file_server {
    			precompressed
    		}
    	}

    	handle_errors {
    		header Cache-Control "no-store"
    		rewrite * /404.html
    		file_server
    	}
    }
    ```
    Expected:
    the file is the same shape as the repository's `package/ssg/aquati.cat/caddy-site-block/Caddyfile` at
    the commit you publish.
    That repository file is the source;
    the copy here exists so this step needs no other window.
    If they differ,
    stop and follow the repository's file.
4.  Check the configuration before reloading:
    `sudo caddy validate --config <that path>`.
    Expected:
    a line ending `Valid configuration`,
    and no error.
    `import tls13` resolves because the server already defines that snippet for today's block.
5.  Reload Caddy:
    `sudo systemctl --no-ask-password reload caddy`.
    Expected:
    no output and exit 0.
6.  Prove the origin serves from the seed,
    with the four classes:
    ```sh
    curl --include https://aquati.cat/
    curl --include https://aquati.cat/styles.e19e90530e.css
    curl --include https://aquati.cat/en/no-such-page
    curl --include --header 'Accept-Encoding: zstd' https://aquati.cat/en/about
    ```
    Expected,
    in order:
    the old homepage with `Cache-Control: no-cache`;
    the stylesheet with `Cache-Control: public, max-age=31536000, immutable`;
    `404` with `Cache-Control: no-store` and an empty body,
    because the seed (today's tree) holds no `404.html`:
    measured 2026-12-03,
    `https://aquati.cat/404.html` answered `404`,
    and the not-found body arrives with the first publish;
    `Content-Encoding: zstd` on the about page,
    which proves the companions are served and not only present.
    If the first answers anything but the old homepage,
    stop:
    Caddy may not follow the symlinked root,
    and that question returns to the session.

### Phase C, once: AWS, the throwaway access, the Fastly service and the token (steps 7 to 12)

Status:
TODO | DONE

#### Step 7. The live bucket, its OAC and the OIDC provider

**Runs in the AWS console and through `gh` for the two variables.**

Create no role in this step.
Step 8 creates the live role,
after an agent has proven the same trust shape on a throwaway one.

1.  In the AWS console,
    open **S3** and select **Create bucket**.
    **Bucket name**:
    `aquaticats-aquati-cat-site`.
    **AWS Region**:
    the region you choose,
    written down as `<bucket region>`.
    Leave **Block all public access** on,
    and leave versioning off.
    Expected:
    the bucket page opens and the **Permissions** tab says public access is blocked.
2.  In the repository's variables,
    record the bucket and the region:
    ```sh
    gh variable set AWS_SITE_BUCKET --repo Aquaticats/Monochromatic --body aquaticats-aquati-cat-site
    gh variable set AWS_SITE_REGION --repo Aquaticats/Monochromatic --body <bucket region>
    ```
    Expected:
    two lines,
    each beginning with a check mark and naming the variable you set.
    A region is required:
    CloudFront's own "global" is not a region any S3 call accepts.
3.  In CloudFront,
    open **Origin access** and select **Create control setting**.
    **Name**:
    `aquaticats-aquati-cat-site-oac`.
    **Signing behavior**:
    **Sign requests**.
    **Origin type**:
    **S3**.
    Expected:
    the list of origin access controls shows the new entry.
4.  In S3,
    open the bucket's **Permissions** tab and edit **Bucket policy** to grant CloudFront read and list only,
    so a missing key answers 404 rather than 403:
    ```json
    {
      "Version": "2012-10-17",
      "Statement": [
        {
          "Sid": "AllowCloudFrontReadThroughOac",
          "Effect": "Allow",
          "Principal": { "Service": "cloudfront.amazonaws.com" },
          "Action": ["s3:GetObject", "s3:ListBucket"],
          "Resource": [
            "arn:aws:s3:::aquaticats-aquati-cat-site",
            "arn:aws:s3:::aquaticats-aquati-cat-site/*"
          ],
          "Condition": {
            "StringEquals": {
              "AWS:SourceArn": "<the distribution's ARN>"
            }
          }
        }
      ]
    }
    ```
    Expected:
    the policy saves without an error.
    This shape is what the design's two permissions require;
    the distribution ARN is the one of the distribution step 17 edits,
    and step 9 adds its own statement for the throwaway distribution.
5.  In **IAM**,
    open **Identity providers** and select **Add provider**.
    **Provider type**:
    **OpenID Connect**.
    **Provider URL**:
    `https://token.actions.githubusercontent.com`.
    **Audience**:
    `sts.amazonaws.com`.
    Expected:
    the provider list names `token.actions.githubusercontent.com`.
6.  Write down the trust policy step 8 uses for the live role,
    since the throwaway role proves this shape first:
    ```json
    {
      "Version": "2012-10-17",
      "Statement": [
        {
          "Effect": "Allow",
          "Principal": {
            "Federated": "arn:aws:iam::<your account id>:oidc-provider/token.actions.githubusercontent.com"
          },
          "Action": "sts:AssumeRoleWithWebIdentity",
          "Condition": {
            "StringEquals": {
              "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
              "token.actions.githubusercontent.com:sub": "repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main",
              "token.actions.githubusercontent.com:job_workflow_ref":
                "Aquaticats/Monochromatic/.github/workflows/site-publish.yml@refs/heads/main"
            }
          }
        }
      ]
    }
    ```
    Expected:
    it is saved in your values file.
    The subject names the **branch** and not an environment,
    because the `aws` job carries no environment and therefore presents `ref:refs/heads/main`;
    a trust naming an environment would never match.
    The subject carries the owner and repository IDs
    because this repository has GitHub's immutable subject on
    (`gh api repos/Aquaticats/Monochromatic/actions/oidc/customization/sub` answers `"use_immutable_subject":true`);
    the name-only `repo:Aquaticats/Monochromatic:ref:refs/heads/main` failed the first publish's `aws` job
    with `Could not assume role with OIDC: Not authorized to perform sts:AssumeRoleWithWebIdentity`
    (run 47337251580,
    2026-12-04;
    `doc/troubleshooting/pnpr-oidc-github-actions-subject-claim.md`).
7.  Check the two AWS facts from the terminal:
    `aws s3api head-bucket --bucket aquaticats-aquati-cat-site` and `aws iam list-open-id-connect-providers`.
    Expected:
    the first prints nothing and exits 0;
    the second prints an ARN containing `oidc-provider/token.actions.githubusercontent.com`.

#### Step 8. The throwaway access, the live role and the environment

**Runs in the consoles and on your workstation.**
One message to the session follows.

Nothing live is published in this step.

1.  Create the throwaway bucket and distribution.
    In **S3**,
    create one bucket,
    written down as `<test bucket>`,
    in a region written down as `<test region>`.
    In CloudFront,
    create one distribution whose origin is that bucket through its own OAC statement,
    with a domain written down as `<test domain>`.
    The distribution's id is `<test distribution id>`.
    Expected:
    the throwaway distribution answers at `<test domain>` with an `AccessDenied` or a missing-object answer,
    not a 502,
    which is what proves the OAC statement works before any publish writes to it.
2.  In **IAM**,
    create one role for the tests,
    `aquaticats-aquati-cat-site-throwaway`,
    with the trust policy of step
    7's item 6 (the same subject and `job_workflow_ref`) and a policy limited to this bucket and this distribution:
    `s3:PutObject`,
    `s3:DeleteObject`,
    `s3:GetObject`,
    `s3:ListBucket`,
    `s3:AbortMultipartUpload` on the throwaway bucket,
    and `cloudfront:CreateInvalidation` and `cloudfront:GetInvalidation` on the distribution.
    Expected:
    the role's **Trust relationships** tab shows the federated principal and the three conditions.
3.  Create the throwaway Compute service in the Fastly control panel,
    so the app and its KV Store are bound before any content publish:
    a new **Compute** service whose name and id you write down as `<test service id>`,
    keeping its `*.edgecompute.app` default domain as `<test service domain>`.
    Then deploy the app to it from your workstation,
    which is what creates and binds the KV Store:
    ```sh
    cd package/ssg/aquati.cat/fastly-serve
    ./node_modules/.bin/fastly compute publish --service-id <test service id>
    ```
    Expected:
    the CLI ends by naming the deployed version and the default domain.
    If `./node_modules/.bin/fastly` is missing,
    run `pnpm install --frozen-lockfile` at the repository root first,
    which is the workspace install that brings the app's own dependencies.
    `curl --include https://<test service domain>` then answers the publisher's own `Settings not found` error,
    with the status its source returns for it,
    which is what a deployed service with a bound store answers before any content is published.
    The exact status and body on a deployed service are unmeasured,
    and this line is where they are read.
4.  Create the throwaway Fastly token:
    in the Fastly control panel's **Account** **API tokens** page,
    select **Create token**,
    scope it to the throwaway service alone,
    and give it `global` and `purge_select`.
    Expected:
    the token is shown once;
    write it down as `<test Fastly token>` and give it to no one but the agent of the next item.
5.  Hand the agent its access,
    which is the runbook's one exception to "no agent holds a credential".
    From your workstation:
    ```sh
    aws sts assume-role --role-arn <the throwaway role's ARN> \
      --role-session-name throwaway-site-publish --duration-seconds 3600
    ```
    Expected:
    three values under `Credentials`,
    `AccessKeyId`,
    `SecretAccessKey` and `SessionToken`,
    and an `Expiration` an hour ahead.
    Give the agent those three values,
    the `<test region>`,
    the `<test bucket>`,
    `<test domain>` and `<test Fastly token>` in the session's own terminal,
    as `AWS_ACCESS_KEY_ID`,
    `AWS_SECRET_ACCESS_KEY`,
    `AWS_SESSION_TOKEN`,
    `AWS_REGION` and `FASTLY_API_TOKEN`.
    Nothing of that goes into a commit or a file in this repository.
    If an hour is too short for steps 9 and 10,
    set the role's
    **Maximum session duration** to four hours first and repeat the call with `--duration-seconds 14400`.
6.  Create the live role,
    now that the same trust shape exists to be proven in steps 9 and 10:
    in **IAM**,
    create `aquaticats-aquati-cat-site-publisher` with step 7's item 6 trust policy,
    and a policy limited to the live bucket's `s3:PutObject`,
    `s3:DeleteObject`,
    `s3:GetObject`,
    `s3:ListBucket` and `s3:AbortMultipartUpload`.
    Record its ARN
    as `<role ARN>`:
    `gh variable set AWS_SITE_ROLE_ARN --repo Aquaticats/Monochromatic --body <role ARN>`.
    Expected:
    a line beginning with a check mark and naming `AWS_SITE_ROLE_ARN`,
    and `aws iam get-role-policy` names the five actions.
    The two reads are in the policy because the publish reads objects back after the prune and a rollback
    reads the `builds/` copies.
7.  Create the environment that holds the release token:
    open `https://github.com/Aquaticats/Monochromatic/settings/environments`,
    select **New environment**,
    type `site-publish`,
    leave **Required reviewers** off
    (a publish asks no approval since 2026-12-04,
    at the owner's request),
    and under **Deployment branches and tags** choose **Selected branches and tags** and add the branch `main`,
    so a workflow edited on another branch cannot reach the token.
    Expected:
    the environments list names `site-publish`,
    and its page shows one branch rule,
    `main`,
    and no required reviewer.

#### Step 9. CloudFront: the throwaway distribution with the live policies

**Runs in the AWS console for the settings and by the agent for the two publishes.**

This step answers the one open risk:
whether an S3 origin accepts a forwarded viewer `Host`.

1.  On your workstation,
    render the viewer-request function:
    `mise run //package/ssg/aquati.cat:publish:cloudfront-function`.
    Expected:
    exit 0,
    and `package/ssg/aquati.cat/cloudfront/clean-url-rewrite.js` rewritten from its template.
2.  In CloudFront,
    open **Functions**,
    select **Create function**,
    name it `aquaticats-aquati-cat-site-clean-url`,
    paste the rendered file's whole content,
    select **Save changes**,
    then select **Publish function**.
    Expected:
    the function's stage reads `LIVE`.
3.  Open the throwaway distribution and copy the live distribution's settings into it:
    the same cache policy
    (`UseOriginCacheControlHeaders`) and the same origin request policy the live one keeps.
    Record that origin request policy's name in your values file.
    Expected:
    the throwaway distribution's default cache behavior names those two policies.
4.  Edit the throwaway distribution's origin to the throwaway bucket through its OAC,
    and leave the origin protocol at HTTPS only.
    Expected:
    the origin's **Origin access control** field names the throwaway OAC.
5.  Turn compression on in the default cache behavior:
    **Compress objects automatically** set to **Yes**.
    Expected:
    the behavior's summary reads `Compress objects automatically: Yes`.
6.  Add the error mapping,
    and only this one:
    **Error pages**,
    **Create custom error response**,
    **HTTP error code** `404`,
    **Customize error response** `Yes`,
    **Response page path** `/404.html`,
    **HTTP response code** `404`.
    Expected:
    the list holds one entry,
    for `404`.
    Do not map `403`:
    a forbidden key must stay forbidden.
7.  Attach the function to the default cache behavior as a **Viewer request** function,
    then wait for the distribution to reach **Deployed**.
    Expected:
    the distribution's status reads `Deployed`.
8.  Give the agent the commands of its part,
    which it runs from the repository root with the access of step 8:
    ```sh
    # The archive, its checksum manifest, and a stand-in signature (the 2026-12-03 run signed it
    # with the real key instead, which the session then held).
    mise run //package/ssg/aquati.cat:build
    # The id must have the shape the build job stamps (the version job until 2026-12-06): 2026.12.03.041500-4f3a1b2c9d0e.
    mise run //package/ssg/aquati.cat:publish:manifest -- --build <build id for this throwaway run>
    mkdir --parents throwaway-release-assets
    tar --create --file "throwaway-release-assets/aquati.cat_<build id>.tar" \
      --directory dist --sort=name --owner=0 --group=0 --numeric-owner .
    sha256sum --binary "throwaway-release-assets/aquati.cat_<build id>.tar" \
      > throwaway-release-assets/SHA256SUMS
    printf 'stand-in signature for a throwaway publish, never a real one\n' \
      > throwaway-release-assets/SHA256SUMS.gpg

    mise run //package/ssg/aquati.cat:publish:aws -- --build <build id> --bucket <test bucket> \
      --region <test region> --release-assets throwaway-release-assets
    mise run //package/ssg/aquati.cat:publish:verify -- --base https://<test domain> --build <build id> --mirrors-only
    ```
    Expected:
    `publish:aws` prints one `aws` command per line and ends
    `<n> aws commands sent for build <build id> into <test bucket>`;
    `publish:verify` prints one line per assertion,
    every one beginning `ok `.
    `--mirrors-only` is what lets that last line hold:
    this distribution is a mirror and not the origin,
    so the two assertions only the origin can pass
    (its error page's `no-store`,
    and the `zstd` control) are left out,
    and every other assertion is still made.
    Without it the first `--base` is taken as the origin and those two lines fail.
    The two overrides are load bearing:
    without `--bucket` and `--region` the task writes the live bucket,
    and `--release-assets` is required,
    because the publish reads `builds/<build>/SHA256SUMS` back and only a directory
    holding the release's three assets provides it.
9.  Read the agent's answer against these expectations:
    the clean URL `/en/about` answers the page,
    the fingerprinted asset answers `immutable`,
    HTML answers `no-cache`,
    and a missing path answers the not-found body.
    A mirrors-only run makes no line for the error header this distribution sends,
    because a mirror is not the origin,
    so read that header here and write it in your values file:
    ```sh
    curl --silent --show-error --include --max-time 20 \
      https://<test domain>/en/this-page-holds-a-made-up-word
    curl --silent --show-error --include --max-time 20 \
      --header 'Accept-Encoding: zstd' https://<test domain>/en/about
    ```
    Expected:
    every `verify` line begins `ok `;
    the first answer is `404` with the not-found body and a `Cache-Control` header,
    whose value you write down;
    the second names a `Content-Encoding` of `gzip` or `br`,
    or none,
    which you also write down.
    A `FAILED ` line naming the status or the digest is a stop.
10. Exit if the S3 origin refuses a forwarded `Host`:
    change the throwaway distribution's origin request policy to the managed `AllViewerExceptHostHeader`,
    repeat item 8,
    and if that still fails,
    stop and return to the session,
    because a custom policy is not in the Free plan.

#### Step 10. Fastly: the live Compute service, and the agent's throwaway publish

**Runs on the Fastly panel and on your workstation.**
The agent runs the two publishes.

1.  In the Fastly control panel,
    create the Compute service that will serve `fastly.aquati.cat`:
    a new **Compute** service,
    a different one from step 8's,
    keeping its own `*.edgecompute.app` default domain.
    Copy its **Service ID** and write it down as `<service id>`.
    Expected:
    the service's page shows the new service and its default domain.
2.  Record the id,
    not the name:
    `gh variable set FASTLY_SERVICE --repo Aquaticats/Monochromatic --body <service id>`.
    Expected:
    a line beginning with a check mark and naming `FASTLY_SERVICE`.
    The value must be the id,
    because the publish task passes it straight to the publisher's `--fastly-service-id`.
3.  Give the agent its part,
    which it runs with the throwaway token of step 8:
    ```sh
    mise run //package/ssg/aquati.cat:publish:fastly -- --build <build id> --service <test service id>
    mise run //package/ssg/aquati.cat:publish:verify -- --base https://<test service domain> --build <build id> --mirrors-only
    ```
    Expected:
    three lines beginning `Running publish:fastly step:`,
    then a line beginning `Fastly serves build <build id> from collection live;` and ending `as the rollback.`,
    then one `ok ` line per assertion from `verify`.
    That run is the first place the app's three cache classes are read on a real service,
    so a `FAILED ` line here names the app,
    not the publisher,
    and `--mirrors-only` leaves out the two assertions only the origin can pass:
    no line here reads an error page's `no-store` or asks for `zstd`.
4.  Read the agent's answer against these expectations:
    one build id on the default domain,
    both content header classes,
    and the `Cache-Control` that this name sends for a missing path.
    That last one is a mirror's own header and is not asserted,
    so read it yourself:
    ```sh
    curl --silent --show-error --include --max-time 20 \
      https://<test service domain>/en/this-page-holds-a-made-up-word
    ```
    Expected:
    every `verify` line begins `ok `,
    `curl --include https://<test service domain>/en` answers the index page with `Cache-Control: no-cache`,
    and the read above answers `404` with the not-found body and a `Cache-Control` header,
    whose value you write down.
    The live name does not move in this step.

#### Step 11. The Fastly token, and the app's one deploy

**Runs on the Fastly panel and on your workstation.**

Only a superuser account can create an automation token.
The secret is stored through `gh`.

1.  In the control panel,
    create an automation token limited to the one service `<service id>`,
    with `global` for publishing content and activating a version,
    and with `purge_select` for the purge.
    Expected:
    the token is shown once;
    copy it.
2.  Store it:
    `gh secret set FASTLY_API_TOKEN --repo Aquaticats/Monochromatic`,
    and paste it at the prompt.
    Expected:
    a line beginning with a check mark and naming `FASTLY_API_TOKEN`.
3.  Deploy the app to the live service once.
    This is one deploy of the Wasm module and not one per publish,
    and it creates and binds the KV Store the app names,
    through the `[setup.kv_stores]` section of `fastly.toml`:
    ```sh
    cd package/ssg/aquati.cat/fastly-serve
    FASTLY_API_TOKEN=<the token> ./node_modules/.bin/fastly compute publish --service-id <service id>
    ```
    Expected:
    the CLI offers to create the `site-content` KV Store,
    then ends by naming the deployed version and the service's default domain.
    Answer yes to the store;
    a content publish cannot create that binding,
    and a publish against a service without it writes a store no request reads.
    The service id is passed on the command line on purpose:
    the committed `fastly.toml` holds no live identifier,
    and nothing of that file needs editing for this deploy.
4.  Check the three things this step owns:
    `gh secret list --repo Aquaticats/Monochromatic` names `FASTLY_API_TOKEN`;
    `curl --include https://<the service's default domain>` answers the publisher's own `Settings not found` error;
    and the first publish's `fastly` job is where that error is replaced by a build id.
    Expected:
    the secret row,
    and the error response.
    The status and body a deployed service returns for that error are unmeasured,
    and this line is where they are read.

#### Step 12. Revoke the throwaway access

**Runs in the AWS console and on the Fastly panel.**

Do this as soon as steps 9 and 10 pass.
Do it before step 14.
Nothing of the throwaway set should survive a successful first publish,
so that a later agent cannot write to a live bucket by accident.

1.  In IAM,
    delete the throwaway role `aquaticats-aquati-cat-site-throwaway`.
    Expected:
    the roles list no longer names it.
2.  In IAM,
    check that no access key or user was created for the tests:
    `aws iam list-users --query 'Users[].UserName'`.
    Expected:
    no name of yours appears besides ones you already had.
    The access of step 8 was a temporary assumed session and it expires by itself;
    revoking means the role no longer exists.
3.  In Fastly,
    delete the throwaway service's token from step 8.
    Expected:
    the token list no longer names it.
4.  In S3,
    empty and delete the throwaway bucket;
    in CloudFront,
    disable and delete the throwaway distribution.
    Expected:
    neither appears in its list.
    **Keep the Compute service**:
    it is the service step 18 moves `fastly.aquati.cat` onto,
    so it is the live one and its id is what `FASTLY_SERVICE` holds.
5.  Check the revocation with the agent's old values:
    `AWS_ACCESS_KEY_ID=<old> AWS_SECRET_ACCESS_KEY=<old> AWS_SESSION_TOKEN=<old> aws s3 ls`.
    Expected:
    an error naming `AccessDenied` or `ExpiredToken`,
    and `fastly` refusing the old token on any call.

### Phase D, each publish: steps 13 to 16

Status:
TODO | DONE

Every publish after the first runs this phase alone.

#### Step 13. Confirm the inputs

**Runs on your workstation in the repository checkout.**

1.  Fetch and pick the commit:
    `git fetch origin`,
    then `git rev-parse origin/main`.
    Expected:
    forty hexadecimal characters.
    Write it down:
    this is the `commit` input of step 14,
    and it must be the remote branch's head,
    because the workflow compares the commit with `origin/main` before it builds anything.
2.  Confirm the content and both PDFs are in it:
    `git log --format=%cI -- public/resume-no-pii.pdf public/cv-no-pii.pdf | head -2`.
    Expected:
    two dates,
    both after `2026-12-01T00:00:00`.

#### Step 14. Dispatch the publish

**Runs in GitHub in the browser.**

No approval prompt appears:
the `site-publish` environment has no required reviewer since 2026-12-04,
at the owner's request.

1.  Open `https://github.com/Aquaticats/Monochromatic/actions/workflows/site-publish.yml` and select **Run workflow**.
    Expected:
    the run form appears,
    with a **Use workflow from** selector reading `main`.
2.  Paste the commit into **Full commit hash to publish (must be on main)**.
    Expected:
    the field holds forty characters.
3.  Clear the **Build and sweep only,
    no release,
    no mirror write** checkbox.
    It is checked by default,
    and a dispatch with it checked stops after `sweep` and writes nothing.
    Expected:
    the checkbox is empty.
4.  Select **Run workflow**.
    Expected:
    a new run appears at the top of the list,
    and it starts with `build`
    (with `version` until 2026-12-06).
5.  Watch the run.
    Expected:
    `build` finishes green
    (three jobs until 2026-12-06:
    `version`,
    `build` and `sweep`),
    then `release`,
    then `aws` and `fastly` side by side
    (one after the other until 2026-12-05),
    then `verify`,
    which waits for the origin
    (the `wait-origin` job until 2026-12-06),
    with no approval asked.
6.  Read the log of the `build` job's step **Stamp the commit and the build id,
    then check the commit out**
    (the `version` job's log until 2026-12-06) and write the build id down as `<build id>`.
    Expected:
    one line shaped `build 2026.12.03.041500-4f3a1b2c9d0e`,
    and the same id on the `build` job's manifest step.
7.  Read the `release` job's log.
    Expected:
    a line shaped:
    ```text
    Released <build id> into Aquaticats/aquati.cat-builds with aquati.cat_<build id>.tar, SHA256SUMS and SHA256SUMS.gpg.
    ```
    On the first publish,
    the `aws` job may still stop on a call the task refuses:
    step 17's first item says which two refusals mean the workflow and the task have drifted apart.

#### Step 15. Enable the origin's timer, at the first publish only

**Runs on your workstation for the release check and on the server as root for the timer.**

Do this once the `release` job has finished and its release answers.

1.  Confirm the release exists:
    `gh release view --repo Aquaticats/aquati.cat-builds --json tagName --jq .tagName`.
    Expected:
    the build id,
    and not an error.
    If it answers `release not found`,
    wait for the `release` job to finish.
2.  On the server,
    enable and start the timer:
    `sudo systemctl --no-ask-password enable --now aquati.cat-sysupdate.timer`.
    Expected:
    at least one line reading `Created symlink` and naming `/etc/systemd/system/timers.target.wants/`,
    and no error.
    Then install the release at once instead of waiting for a tick:
    `sudo systemctl --no-ask-password start aquati.cat-sysupdate.service`,
    then `readlink /srv/aquati.cat/releases/current`.
    Expected:
    the start prints nothing,
    and `readlink` prints `aquati.cat_<build id>`.
3.  Check it:
    `systemctl --no-ask-password is-enabled aquati.cat-sysupdate.timer` and
    `systemctl --no-ask-password list-timers aquati.cat-sysupdate.timer`.
    Expected:
    `enabled`,
    then a row naming the next activation within five minutes.
4.  If the origin wait gave up before this step ran
    (the `verify` job's step since 2026-12-06,
    the `wait-origin` job before),
    its twenty minutes are gone and no tick can rescue that run:
    start the unit by hand with `sudo systemctl --no-ask-password start aquati.cat-sysupdate.service`,
    then re-dispatch the publish for the same commit.
    Expected:
    the second run's origin wait finds the build already installed,
    and its `aws` and `fastly` jobs write the mirrors.
    Re-dispatching writes the same build a second time,
    which is harmless:
    every key it writes already holds that build's bytes.

#### Step 16. Watch the origin

**Runs nowhere while the job passes.**

The server's two reads are needed only by a failure.

1.  Wait for the `verify` job's step **Wait for the origin to answer the new build**
    (the `wait-origin` job until 2026-12-06).
    Expected:
    it succeeds within twenty minutes,
    and its log names the build.
2.  Check the origin from your workstation:
    `curl --silent https://aquati.cat/site-build.json | jq --raw-output .build`.
    Expected:
    `<build id>`.
3.  If it fails,
    read the timer and the journal on the server:
    ```sh
    systemctl --no-ask-password status aquati.cat-sysupdate.timer
    sudo journalctl --unit aquati.cat-sysupdate.service --since=-1h --lines=80
    ```
    Expected on a healthy tick:
    lines naming the version it acquired and installed,
    and no line containing `Failed to retrieve image file`.
    A signature failure would show here too,
    which is step 3's second check.

### Phase E, after the first publish only: steps 17 to 20

Status:
TODO | DONE

Steps 17 and 18 point the two mirrors at the copies the first publish wrote,
and step 19's four-name check is what proves all four agree.
Steps 17 to 19 run only after the first publish;
later publishes rewrite the mirrors and check all four names themselves,
so none of these steps runs again.
The design's [After the first publish only][design-after-first-publish] section gives the jobs that do it.

#### Step 17. CloudFront: the live switch, with the old configuration saved

**Runs in the AWS console and on your workstation.**

1.  Read this first,
    because the first publish's `aws` job is where a stopped run shows.
    That job runs,
    from the repository root of the runner:
    ```sh
    task-run //package/ssg/aquati.cat:publish:aws -- \
      --build <build id> --bucket <vars.AWS_SITE_BUCKET> \
      --release-assets <the site-release-assets artifact's folder>
    ```
    and the three options are the three the task refuses to run without.
    A log holding `UsageError: --bucket is required` or `UsageError: --release-assets is required`
    means the workflow and the task have drifted apart again:
    stop here and return to the session,
    because the fix belongs to `.github/workflows/site-publish.yml`
    and to the suite that compares the two,
    not to this runbook,
    and nothing of steps 17 to 19 can be proven until the job writes the bucket.
2.  Save the live distribution's configuration before changing anything,
    in a folder you keep:
    ```sh
    mkdir --parents cloudfront-before && cd cloudfront-before
    aws cloudfront get-distribution-config --id <distribution id> > distribution-before.json
    jq --raw-output '.ETag' distribution-before.json > etag.txt
    jq '.DistributionConfig' distribution-before.json > distribution-config-before.json
    ```
    Expected:
    three files,
    and `cat etag.txt` prints a value beginning `E`.
    The ETag is a field of this call's own output,
    and the configuration to send back is the inner object,
    not the whole answer.
3.  Make the same six edits on the live distribution that the throwaway one passed with on 2026-12-03:
    its origin to the bucket `aquaticats-aquati-cat-site.s3.us-east-1.amazonaws.com` through the OAC `aquaticats-aquati-cat-site-oac`,
    the cache policy to the managed `Managed-CachingOptimized`
    (`658327ea-f89d-4fab-a63d-7e88639e58f6`),
    the origin request policy to the managed `Managed-AllViewerExceptHostHeader`
    (`b689b0a8-53d0-40ab-baf2-68738e2966ac`),
    the function `aquaticats-aquati-cat-site-clean-url` attached as the viewer-request function in place of `AquatiCat-OriginHost`,
    only `404` mapped to `/404.html` with response code `404`,
    and compression on.
    Both "UseOriginCacheControlHeaders" cache policies put `host` in the cache key,
    which CloudFront forwards to the origin whatever the origin request policy says,
    and the S3 origin then answers `<Code>NotFound</Code>` for every path
    (measured on the throwaway distribution);
    the two managed policies are inside the Free plan,
    which refuses only custom ones.
    Expected:
    the distribution's **Origins** names the bucket,
    its **Behaviors** names the two managed policies and the function,
    its **Error pages** holds one `404` entry,
    and compression reads `Yes`.
4.  Wait until the distribution's status reads `Deployed`.
    Expected:
    this prints `Deployed`:
    ```sh
    aws cloudfront get-distribution --id <distribution id> --query 'Distribution.Status' --output text
    ```
5.  Check both AWS names:
    ```sh
    mise run //package/ssg/aquati.cat:publish:verify -- --build <build id> \
      --base https://amazon.aquati.cat --base https://mirror.amazon.aquati.cat --mirrors-only
    dig +short amazon.aquati.cat
    ```
    Expected:
    every `verify` line begins `ok `,
    `--mirrors-only` leaves out the two assertions only the origin can pass,
    because neither of these names is the origin,
    and `dig` still answers CloudFront's addresses.
    A failure here costs only the two AWS names;
    the design's [After the first publish only][design-after-first-publish] section gives what they still answer.

#### Step 18. Fastly: move `fastly.aquati.cat` to the Compute service

**Runs on the Fastly panel and on your workstation.**

Wait until the publish run's `fastly` job has finished,
so the service holds this build's collection.

1.  Save what you are about to replace,
    in your values file and in a file of your own:
    the VCL service's **active version number**,
    and the domain's configuration as the panel shows it.
    Expected:
    the version number is written down,
    for example `active version 43`,
    and it is what Restore points the name back at.
2.  Move `fastly.aquati.cat` from the VCL service to the Compute service of step 10,
    and confirm the certificate covers the name.
    The name is an account-level domain (Fastly's Domains API),
    linked to a service and not listed on any service version,
    so the move is one call with no gap
    (measured 2026-12-04:
    the VCL service's active version 4 lists no domains):
    ```sh
    fastly domain list --fqdn fastly.aquati.cat --json
    fastly domain update --domain-id <the id it printed> --service-id <Compute service id>
    ```
    Expected:
    `SUCCESS: Updated domain 'fastly.aquati.cat'`,
    and a second `fastly domain list` shows the Compute service's id.
    `fastly domain update` takes no `--json`;
    a run that passes one fails and leaves the domain where it was.
    `mirror.fastly.aquati.cat` is a second domain on the VCL service;
    the owner chose on 2026-12-04 to move it to the Compute service the same way,
    so it no longer depends on the server.
    Whether the certificate carries over is not checked by anything before this step;
    the first `curl` of item 3 is
    where it is read.
3.  Check the name,
    three classes and the check task:
    ```sh
    curl --include https://fastly.aquati.cat/en/about
    curl --include https://fastly.aquati.cat/styles.ff45fb5dc8.css
    curl --include https://fastly.aquati.cat/en/no-such-page
    mise run //package/ssg/aquati.cat:publish:verify -- --build <build id> --base https://fastly.aquati.cat --mirrors-only
    ```
    Expected:
    the page with `Cache-Control: no-cache`;
    the stylesheet with `Cache-Control: public, max-age=31536000, immutable`;
    `404` with the not-found body;
    and every `verify` line beginning `ok `.
    `--mirrors-only` leaves out the two assertions only the origin can pass,
    which is why the missing-page `curl` above is what says what this name sends for an error.

#### Step 19. Read the check, on all four names

**Runs on your workstation.**

1.  Read the publish run's `verify` job output,
    one line per assertion.
    Expected:
    on the first publish it names the two AWS names and the Fastly name as `FAILED `,
    because that job ran
    while both mirrors still answered from their old origins.
    That failure is by design and is what steps 17 and 18 close.
2.  Run the four-name check yourself,
    now that both mirrors have moved:
    ```sh
    mise run //package/ssg/aquati.cat:publish:verify -- --build <build id> \
      --base https://aquati.cat \
      --base https://amazon.aquati.cat \
      --base https://mirror.amazon.aquati.cat \
      --base https://fastly.aquati.cat
    ```
    Expected:
    one `ok ` line per assertion and exit 0,
    covering four names,
    one build id,
    the six routes,
    the two content header classes,
    one 404,
    and `no-store` on the origin alone.
3.  If one name differs,
    roll that name back with Restore's item for it,
    then re-dispatch the publish for the previous commit.

#### Step 20. Retire the seed and the old tree, a week later

**Runs on the server as root.**

Do this once `current` has served a real build for a week.

1.  Confirm the seed is no longer what is served:
    `readlink /srv/aquati.cat/releases/current`.
    Expected:
    an `aquati.cat_<build id>` name and not `aquati.cat_0.0.0-seed`.
2.  Remove the seed:
    `sudo rm --recursive --force /srv/aquati.cat/releases/aquati.cat_0.0.0-seed`.
    Expected:
    no output.
    The path is written out on purpose;
    never delete it through a variable.
3.  Remove the tree the old block served:
    `sudo rm --recursive --force /srv/ssg-test`.
    Expected:
    no output.
    Nothing reads it any more,
    because the block's root is the symlink.
    The seed goes because it holds one of the three `InstancesMax` slots until it is pruned as the oldest version.
4.  Check what is left:
    `sudo ls --format=long /srv/aquati.cat/releases` and `sudo <sysupdate path> list`
    (systemd 255 has no `--offline`,
    so this fetches the newest release's manifest).
    Expected:
    only real `aquati.cat_*` directories and `current`,
    and no line naming the seed.

### Phase F, every two years: step 21

Status:
TODO | DONE

#### Step 21. Renew the signing key

**Runs on your workstation for the key and on the server for the checks.**

Do this before the issue of step 3's date,
not after it:
an expired key stops every install with no build arriving.

1.  In your own terminal,
    re-import the secret key from the copy step 3 kept,
    into a fresh keyring:
    ```sh
    export GNUPGHOME="$(mktemp --directory)"
    gpg --batch --import <the file you kept in step 3>
    FINGERPRINT="$(gpg --list-keys --with-colons | awk -F: '/^fpr/ {print $10; exit}')"
    ```
    Expected:
    the fingerprint is the same one step 3 printed.
    It is not regenerated on purpose:
    a new key would need every file of the builds repository signed again,
    which immutable releases forbid.
2.  Extend the expiry:
    `gpg --quick-set-expire "$FINGERPRINT" 2y`.
    Expected:
    no error,
    and `gpg --list-keys "$FINGERPRINT"` shows the new `[expires: ...]` date.
3.  Re-export the public key over both files on the server,
    as step 3 did:
    ```sh
    gpg --export "$FINGERPRINT" > site-builds-public.pgp
    scp site-builds-public.pgp <server>:/tmp/site-builds-public.pgp
    ```
    then,
    on the server,
    `sudo install --owner=root --group=root --mode=0644 /tmp/site-builds-public.pgp /etc/systemd/import-pubring.pgp`
    and the same line for `/etc/systemd/import-pubring.gpg`,
    then `sudo rm /tmp/site-builds-public.pgp`.
    Expected:
    no output from any of them.
4.  Repeat step 3's verification with both keyrings,
    and repeat step 3's storage of the secrets if the passphrase changed.
    Expected:
    both lines print `Good signature from "aquati.cat builds <an@aquati.cat>"`.
5.  Close the old reminder issue and open the next one,
    with the date the new expiry prints.
    Expected:
    the old issue is `closed`,
    and a new one names the next date.
6.  The first publish after the renewal is the second check:
    its install happens with no signature failure in the server's journal,
    which step 16's journal read names.

## What to check

Status:
TODO | DONE

Every check below names the exact string to look for.
Run them in this order after step 19,
and again after any later publish.

- **The builds repository.**
  `gh release list --repo Aquaticats/aquati.cat-builds` names one release per publish,
  newest first,
  titled `aquati.cat <build id>`;
  `gh api repos/Aquaticats/aquati.cat-builds/immutable-releases` prints `{"enabled":true}`.
- **The secrets and variables the workflow reads are all present:**
  `gh secret list --repo Aquaticats/Monochromatic` names `SITE_BUILDS_TOKEN`,
  `SITE_BUILDS_GPG_KEY`,
  `SITE_BUILDS_GPG_PASSPHRASE` and `FASTLY_API_TOKEN`;
  `gh variable list --repo Aquaticats/Monochromatic` names `AWS_SITE_BUCKET`,
  `AWS_SITE_REGION`,
  `AWS_SITE_ROLE_ARN` and `FASTLY_SERVICE`.
- **The key on the server.**
  `sudo gpg --no-default-keyring --keyring /etc/systemd/import-pubring.pgp --list-keys` and the same line for
  `/etc/systemd/import-pubring.gpg` each name one key,
  and the fingerprints match `<fingerprint>`.
- **The server's install never failed on a signature:**
  `sudo journalctl --unit aquati.cat-sysupdate.service --since=-7d --lines=200` holds no line containing
  `Failed to retrieve image file` and no line containing `Signature` beside a failure,
  and no line containing `429`.
  A `429` means GitHub is throttling the five-minute fetch,
  and the timer's `OnUnitActiveSec` then goes to `15min`.
- **The origin serves the current tree:**
  `readlink /srv/aquati.cat/releases/current` prints the newest build's directory,
  and `curl --silent https://aquati.cat/site-build.json | jq --raw-output .build` prints `<build id>`.
- **One build id on all four names.**
  This exits 0,
  and every line it prints begins `ok `:
  ```sh
  mise run //package/ssg/aquati.cat:publish:verify -- --build <build id> \
    --base https://aquati.cat \
    --base https://amazon.aquati.cat \
    --base https://mirror.amazon.aquati.cat \
    --base https://fastly.aquati.cat
  ```
- **The three cache classes.**
  `curl --include https://<name>/en/about` answers `Cache-Control: no-cache`;
  `curl --include https://<name>/styles.ff45fb5dc8.css` answers `public, max-age=31536000, immutable`;
  `curl --include https://<name>/en/no-such-page` answers `404` and the not-found body.
  Assert `no-store` on `https://aquati.cat` alone:
  the mirrors set headers per object.
- **Compression on the origin.**
  `curl --include --header 'Accept-Encoding: zstd' https://aquati.cat/en/about` answers `Content-Encoding: zstd` and
  a transferred length smaller than that page's `bytes` in `dist/site-build.json`.
- **The mirrors keep answering while the origin stops being asked:**
  `curl --include https://amazon.aquati.cat/` and `curl --include https://fastly.aquati.cat/` each answer the page
  with `no-cache`,
  which is what proves each serves its own copy rather than proxying.
- **The name the old page linked now answers the not-found page:**
  `curl --include https://aquati.cat/resume-no-pii.1b9eea04ad.pdf` answers `404` with the not-found body.
- **Restore's own materials still exist:**
  `cloudfront-before/` holds the three files of step 17,
  the server's Caddyfile copy from step 6 exists,
  and the Fastly VCL version number of step 18 is written down.

## Restore

Status:
TODO | DONE

Each item undoes one live change and nothing else.
Do them in any order except where an item says otherwise.

- **The origin's pointer.**
  Point it back at a version still on disk,
  which is the seed until step 20 removed it:
  ```sh
  sudo ln --symbolic --no-dereference --force aquati.cat_<older version> \
    /srv/aquati.cat/releases/.current.new
  sudo mv --force --no-target-directory /srv/aquati.cat/releases/.current.new \
    /srv/aquati.cat/releases/current
  ```
  The temporary name plus `mv` makes the swap one rename,
  so no request sees a missing `current`.
  Expected:
  `readlink /srv/aquati.cat/releases/current` prints the version you named.
  To hold that choice through a later publish,
  stop the timer with the next item,
  because a newer install prunes the oldest directory and a `current` pointing there would dangle.
- **The origin's timer and units.**
  `sudo systemctl --no-ask-password disable --now aquati.cat-sysupdate.timer`
  answers nothing and leaves the timer `disabled`;
  then remove the two unit files and the transfer file by their
  written paths (`/etc/systemd/system/aquati.cat-sysupdate.timer`,
  `/etc/systemd/system/aquati.cat-sysupdate.service`,
  `/etc/sysupdate.d/70-aquati.cat.conf`) and run `sudo systemctl --no-ask-password daemon-reload`.
  Expected:
  `systemctl --no-ask-password list-timers aquati.cat-sysupdate.timer` prints the line for no matching timers.
- **The server's Caddy block.**
  Put the kept copy back and reload:
  `sudo cp --archive <the path>.before-the-aquati.cat-site-update <the path>` then
  `sudo systemctl --no-ask-password reload caddy`.
  Expected:
  step 6's first `curl` answers the old homepage again,
  with no `Cache-Control` header,
  which is what today's block sends.
- **The server's public key files.**
  `sudo rm /etc/systemd/import-pubring.pgp /etc/systemd/import-pubring.gpg`.
  Expected:
  both are gone,
  and nothing else verifies with that key.
  If the key must never verify anything again,
  revoke it where the kept copy is,
  with `gpg --import` of the revocation certificate and `gpg --keyserver` upload,
  and say so in the issue of step 3.
- **The CloudFront switch.**
  Send the saved configuration back with the distribution's current ETag
  (the saved `etag.txt` named the configuration before step 17,
  and step 17's own update replaced it,
  so CloudFront refuses it with `PreconditionFailed`):
  ```sh
  cd cloudfront-before
  aws cloudfront update-distribution --id <distribution id> \
    --if-match "$(aws cloudfront get-distribution-config --id <distribution id> --query ETag --output text)" \
    --distribution-config file://distribution-config-before.json
  ```
  Expected:
  the call answers a new `ETag` and `Distribution.Status` reads `InProgress`,
  then `Deployed` within about fifteen minutes.
  Both AWS names then answer from their old origin again.
  The `--if-match` read just before the call is what makes this a rollback and not a race against another change.
- **The Fastly switch.**
  Point `fastly.aquati.cat` and `mirror.fastly.aquati.cat` back at the VCL service,
  one call each:
  `fastly domain update --domain-id <the id from step 18> --service-id <VCL service id>`,
  and confirm the certificate still covers the name.
  Expected:
  `curl --include https://fastly.aquati.cat/en/about` answers the page from the old service,
  and the Compute service no longer lists the domain.
- **The Fastly service and token.**
  Delete the live Compute service and its `FASTLY_API_TOKEN` secret
  (`gh secret delete FASTLY_API_TOKEN --repo Aquaticats/Monochromatic`).
  Expected:
  the service list no longer names it,
  and `gh secret list` no longer names the token.
- **The AWS resources.**
  Delete the live role,
  then empty and delete the bucket,
  then delete the origin access control,
  then the OIDC provider.
  Expected:
  none of them appears in its list,
  and `gh variable delete AWS_SITE_ROLE_ARN --repo Aquaticats/Monochromatic` removes the variable.
- **The GitHub side.**
  Delete the `site-publish` environment,
  delete the three `SITE_BUILDS_*` secrets,
  and revoke the fine-grained token on your **Personal access tokens** page.
  Expected:
  the environments list is empty,
  and the token page names the token as revoked.
  The builds repository itself is the one thing that cannot be undone quietly:
  its releases are immutable,
  so its content stays as it was created.
  Deleting the repository is a separate decision,
  and its history goes with it.
- **The seed and the old tree.**
  If step 20 has not run,
  they are still what Restore's first item points at.
  Once `current` points at the seed and Caddy serves the old block,
  `/srv/aquati.cat` can be removed by its written path
  (`sudo rm --recursive --force /srv/aquati.cat`).
  Expected:
  `ls /srv` no longer names it and the old site answers.

## What this runbook could not verify

- **Nothing here was run end to end.**
  No AWS call,
  no Fastly call,
  no server command and no workflow dispatch was made by the run that wrote it.
- **Where the console labels come from.**
  GitHub documents the control as **Enable release immutability**,
  in the **Releases** section of a repository's **Settings** page,
  and that wording is used here.
  AWS's and Fastly's console wording in steps 7 to 12,
  17 and 18 comes from the design and from the providers' page names,
  not from a captured screen,
  so a label may read slightly differently in your account.
  Each step says what the page must show as a result,
  which is what to match on.
- **`aws` and `fastly` were not called by the run.**
  Their command shapes come from the installed `gh`,
  `aws` and `fastly` help texts on this machine and from the AWS CLI reference for `get-distribution-config`.
- **The two secrets of step 8's hand-over** are the first credentials an agent of this project is given.
  The mechanism named there is `aws sts assume-role`,
  and no run has used it for a site publish.
- **The first publish's `aws` job** passes `publish:aws` the `--bucket` and `--release-assets` the task requires,
  and the folder it hands over is the `site-release-assets` artifact the `release` job uploads.
  No run has dispatched that workflow,
  so the call is read from the file and from the tasks' own parsers,
  and `package/ssg/aquati.cat/publish/site-publish-workflow-task-invocations.unit.test.ts`
  is the control that keeps the two agreeing.
  The task itself ran on this machine on 2026-12-03 against a stand-in `aws`
  with the very command line the job builds (245 commands,
  no bucket touched).
- **The Fastly certificate's carry-over.**
  Whether the certificate covers the name after the move is unmeasured,
  and so is the exact status a deployed Compute service returns for its `Settings not found` error.
  Steps 11 and 18 read both.

[design-after-first-publish]: DESIGN.site-update-of-2026-12.md#after-the-first-publish-only
