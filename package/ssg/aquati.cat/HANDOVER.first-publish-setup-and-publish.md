# The first publish: your part

**Unapproved and non-final.**
Trimmed on 2026-12-03 to the steps only you run:
the server steps and the one approval.
Everything else
(GitHub,
AWS,
Fastly,
the signing key,
dispatching each publish,
the two mirror switches)
the session runs with the access you handed over,
from `HANDOVER.first-publish-session-steps.md`.
The step numbers in brackets are the design's
(`DESIGN.site-update-of-2026-12.md`,
Part 4).

## What this proves

When your part and the session's are done,
`https://aquati.cat/` serves a build from one signed release of `Aquaticats/aquati.cat-builds`,
installed by the server's own `systemd-sysupdate` after it checked the signature,
and the two mirrors serve their own copies of the same build.
After the first publish,
nothing on the server runs by hand,
except the key renewal every two years.

## Setup

Status:
TODO | DONE

- A terminal on this machine,
  where the session left three files for you:
  `/home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/site-builds-public.pgp`,
  `/home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/check.txt`,
  `/home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/SHA256SUMS` and
  `/home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/SHA256SUMS.gpg`.
  They sit in agent scratch,
  which is cleared a day after its last change (2026-12-03T08:37-05:00),
  so run part A before then;
  if they are gone,
  ask the session to export them again.
- SSH to the server with `sudo`:
  `ssh <server> sudo --validate`.
  Expected:
  it exits with no output and no password prompt left standing.
- Somewhere to write two values you carry between steps:
  `<sysupdate path>` (step 4) and `<Caddyfile path>` (step 6).

## Steps

Status:
TODO | DONE

### Part A, once: the key on the server, its tool, the timer's files, the seed and the Caddy block

Status:
TODO | DONE

#### Put the public key on the server and check a signature [step 3, items 6 to 10]

**Runs on this machine for the copies and on the server for the rest.**
The public key is the binary export,
because `systemd-pull` hands the keyring file to `gpg --keyring=`,
which reads no armored file.

1.  Copy the public key to the server:
    `scp /home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/site-builds-public.pgp <server>:/tmp/site-builds-public.pgp`.
    Expected:
    no output and exit 0.
2.  On the server,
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
3.  Copy the signed check files the session made with the key:
    `scp /home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/check.txt /home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/SHA256SUMS /home/user/temp/agent/aquati-cat-site-builds-signing-key-2026-12-03/real-key/check/SHA256SUMS.gpg <server>:/tmp/`.
    Expected:
    no output and exit 0.
4.  On the server,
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
5.  On the server,
    remove the check files:
    `sudo rm /tmp/check.txt /tmp/SHA256SUMS /tmp/SHA256SUMS.gpg`.
    Expected:
    no output.
    Do not skip this,
    and do not remove anything else from `/tmp`.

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
    Write the path you saw into your values file as `<sysupdate path>`.
    Exit if the version is below 251:
    upgrade the server's `systemd` first,
    and if it cannot be upgraded,
    stop and return to the session,
    because the alternative is a program of ours on the server and that route is ruled out.
2.  Check the signing programs:
    `command -v gpg` and `ls --format=long /usr/lib/systemd/systemd-pull`.
    Expected:
    `/usr/bin/gpg`,
    and one `-rwxr-xr-x` line for `systemd-pull`.
    If either is missing,
    install the `systemd` package its version needs and repeat this step.
3.  On the server,
    measure the reach to GitHub's release downloads,
    both hops included,
    with a release asset the session checked exists:
    ```sh
    curl --location --max-time 20 --output /dev/null \
      --write-out '%{http_code} %{remote_ip}\n' \
      'https://github.com/cli/cli/releases/download/v2.106.0/gh_2.106.0_checksums.txt'
    ```
    Expected:
    `200` and an address inside `185.199.108.0/22`,
    for example `200 185.199.109.133`,
    which is what this machine measured on 2026-12-03.
    Exit if the code is not `200`:
    an agent widens `package/config/tofu/hetzner.tf` in a commit and you apply it,
    then repeat this step.

#### Step 5. Install the transfer file, the service and the timer

**Runs on the server as root.**

Write the three files verbatim,
with `<sysupdate path>` in `ExecStart`.

1.  Write the transfer file with `sudo` and your editor:
    ```ini
    # /etc/sysupdate.d/70-aquati.cat.transfer
    # Reads the site build from the builds repository's newest release.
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
    for example `sudo ls --format=long /etc/sysupdate.d/70-aquati.cat.transfer`.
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
5.  Prove the transfer file parses,
    without a network fetch:
    `sudo <sysupdate path> --definitions=/etc/sysupdate.d list --offline`.
    Expected:
    the lines `Determining installed update sets…` and `  VERSION INSTALLED AVAILABLE ASSESSMENT`,
    and nothing else,
    with exit 0.
    Measured on systemd 262 against this exact file on 2026-12-03.
6.  Do not enable the timer.
    Part B enables it at the first publish,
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


When part A is done,
tell the session in plain text,
pasting anything that differed from an **Expected** line,
especially step 4's version and path and step 6's four `curl` answers.
The session then dispatches the first publish.

### Part B, at the first publish: the approval and the timer

Status:
TODO | DONE

#### Approve the release [step 14, items 5 and 6]

**Runs in GitHub in the browser.**

1.  When the session says the run waits for approval,
    open `https://github.com/Aquaticats/Monochromatic/actions/workflows/site-publish.yml` and select that run.
    Expected:
    `version`,
    `build` and `sweep` finished green,
    and the run shows a waiting approval for the `site-publish` environment.
2.  Select **Review deployments**,
    tick **site-publish**,
    and select **Approve and deploy**.
    Expected:
    `release` starts.
    Every later publish asks for this same one approval and nothing else of you.

#### Enable the origin's timer, at the first publish only [step 15]

**Runs on the server as root,
once the session says the release exists.**

1.  Enable and start the timer:
    `sudo systemctl --no-ask-password enable --now aquati.cat-sysupdate.timer`.
    Expected:
    at least one line reading `Created symlink` and naming `/etc/systemd/system/timers.target.wants/`,
    and no error.
2.  Check it:
    `systemctl --no-ask-password is-enabled aquati.cat-sysupdate.timer` and
    `systemctl --no-ask-password list-timers aquati.cat-sysupdate.timer`.
    Expected:
    `enabled`,
    then a row naming the next activation within five minutes.
3.  Only if the session says `wait-origin` gave up:
    `sudo systemctl --no-ask-password start aquati.cat-sysupdate.service`,
    then
    `sudo journalctl --unit aquati.cat-sysupdate.service --since=-1h --lines=80`,
    and paste the journal to the session.
    Expected on a healthy run:
    lines naming the version it acquired and installed,
    and no line containing `Failed to retrieve image file`.

### Part C, a week after the first publish: retire the seed [step 20]

Status:
TODO | DONE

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
    `sudo ls --format=long /srv/aquati.cat/releases` and
    `sudo <sysupdate path> --definitions=/etc/sysupdate.d list --offline`.
    Expected:
    only real `aquati.cat_*` directories and `current`,
    and no line naming the seed.

### Part D, every two years: a new signing key [step 21]

Status:
TODO | DONE

No copy of the secret key is kept:
on 2026-12-03 you chose to make a new key at renewal instead
("How about regnerating it in two years?").
A new key works because the server only ever verifies the newest release,
and a rollback republishes as a new release signed by the key of its day.
The reminder is issue #6907,
due by 2028-12-02.

1.  Ask the session to make the new key.
    It stores the two GitHub secrets and leaves the new `site-builds-public.pgp` and a signed check set on this machine.
    Expected:
    the session names the new fingerprint and the files' paths.
2.  Run part A's key items 1 to 5 with those files.
    Expected:
    both verifications print `gpg: Good signature from "aquati.cat builds <an@aquati.cat>"`.
3.  Tell the session,
    which publishes once at once:
    until a release signed by the new key exists,
    each timer tick fails to verify the old release's `SHA256SUMS`
    and logs it without installing anything.
    Expected:
    after that publish,
    step 15's journal read names the new version and no signature failure.

## What to check

Status:
TODO | DONE

- `readlink /srv/aquati.cat/releases/current` prints `aquati.cat_<build id>` after the first publish,
  and `aquati.cat_0.0.0-seed` before it.
- `systemctl --no-ask-password is-enabled aquati.cat-sysupdate.timer` prints `enabled` after part B.
- `curl --silent https://aquati.cat/site-build.json | jq --raw-output .build` prints the build id the session names.
- `sudo journalctl --unit aquati.cat-sysupdate.service --since=-1h` holds no line containing `Failed to retrieve image file`
  and no signature failure.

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
  `/etc/sysupdate.d/70-aquati.cat.transfer`) and run `sudo systemctl --no-ask-password daemon-reload`.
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
  No copy of the secret key is kept,
  so nothing else can sign for it.
- **The seed and the old tree.**
  If step 20 has not run,
  they are still what Restore's first item points at.
  Once `current` points at the seed and Caddy serves the old block,
  `/srv/aquati.cat` can be removed by its written path
  (`sudo rm --recursive --force /srv/aquati.cat`).
  Expected:
  `ls /srv` no longer names it and the old site answers.
