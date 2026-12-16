# Setting up the origin's release webhook

**Unapproved and non-final.**
Written 2026-12-05 by the session that built it;
the owner has not run it yet.

## What this proves

After these steps,
a release published in `Aquaticats/aquati.cat-builds` makes GitHub send a webhook to
`https://aquati.cat/hooks/aquati-cat-sysupdate`,
and the origin starts fetching that build at once instead of at the next tick of its five-minute timer.
The owner chose this on 2026-12-05
("Webhook through Caddy (Recommended)",
receiver "Ubuntu's webhook package (Recommended)",
timer "Keep 5 minutes").

How it works:
Caddy passes that one path only from GitHub's webhook address ranges,
the `hooks` list of `api.github.com/meta`,
to Ubuntu's `webhook` program on `127.0.0.1:9741`;
`webhook` checks the `X-Hub-Signature-256` signature against a shared secret,
the event (`release`) and the action (`published`),
and that the release's tag is a build id,
then starts `aquati.cat-sysupdate-release@<build>.service`,
which runs the update and tries again every 15 seconds until the build is installed,
eight runs at most,
because GitHub's `releases/latest` can still name the previous release for some seconds after a publish
(the owner,
2026-12-06:
"Retry until it lands (Recommended)");
a polkit rule lets its user start that unit's instances and nothing else.
The server still downloads the release itself and checks its GPG signature,
so the webhook can only say "fetch now".
The timer stays as the backstop.

The firewall needs no new rule:
`package/config/tofu/hetzner.tf` (`base_firewall_rules`) already admits port 443 from everywhere,
and the receiver listens on loopback only.

Why the owner runs this and not the session:
the server's terminal stays with the owner,
and the webhook's secret must be typed in two places,
the server and GitHub's webhook form,
which only the owner reaches.
GitHub's API could create the webhook,
but the secret would then pass through the session,
so it is not used.

## Setup

Status:
TODO

- The server's virtual terminal,
  logged in as a user who can run `sudo`.
- A browser signed in to GitHub as an owner of `Aquaticats/aquati.cat-builds`.
- The site already installed by `HANDOVER.first-publish-setup-and-publish.md`:
  `/etc/caddy/aquati.cat.caddy` imported by `/etc/caddy/Caddyfile`,
  and `aquati.cat-sysupdate.timer` enabled.

```sh
B=https://raw.githubusercontent.com/Aquaticats/Monochromatic/main/package/ssg/aquati.cat
cd /tmp
```

## Steps

Status:
TODO

1.  Install the receiver and give it a user of its own:

    ```sh
    sudo apt update
    sudo apt install --yes webhook
    webhook -version
    sudo useradd --system --no-create-home --shell /usr/sbin/nologin aquati-cat-webhook
    ```

    **Expect** `webhook version 2.8.0` and no message from `useradd`.

2.  Check that nothing already listens on port 9741:

    ```sh
    ss -ltn 'sport = :9741'
    ```

    **Expect** only the header line,
    starting `State`.
    If a second line appears,
    stop and tell the session,
    which picks another port in the unit and the Caddy block.

3.  Fetch the hooks file,
    the two units and the polkit rule:

    ```sh
    sudo mkdir --parents /etc/webhook
    sudo curl --fail --location --output /etc/webhook/aquati.cat-sysupdate.json $B/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.json
    sudo curl --fail --location --output /etc/systemd/system/aquati.cat-sysupdate-webhook.service $B/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.service
    sudo curl --fail --location --output '/etc/systemd/system/aquati.cat-sysupdate-release@.service' "$B/server-files-for-sysupdate/aquati.cat-sysupdate-release@.service"
    sudo curl --fail --location --output /etc/polkit-1/rules.d/50-aquati.cat-sysupdate-webhook.rules $B/server-files-for-sysupdate/50-aquati.cat-sysupdate-webhook.rules
    ```

    **Expect** no output.

4.  Make the secret,
    readable by root alone:

    ```sh
    sudo sh -c 'umask 077; printf "AQUATI_CAT_WEBHOOK_SECRET=%s\n" "$(openssl rand -hex 20)" > /etc/aquati.cat-sysupdate-webhook.env'
    sudo cat /etc/aquati.cat-sysupdate-webhook.env
    ```

    **Expect** one line:
    `AQUATI_CAT_WEBHOOK_SECRET=` and 40 hex characters.
    Leave them on screen for step 7.

5.  Start the receiver:

    ```sh
    sudo systemctl daemon-reload
    sudo systemctl enable --now aquati.cat-sysupdate-webhook.service
    systemctl is-active aquati.cat-sysupdate-webhook.service
    curl --silent --request POST http://127.0.0.1:9741/hooks/aquati-cat-sysupdate; echo
    ```

    **Expect** `active`,
    then `Hook rules were not satisfied.`
    (an unsigned request is refused,
    measured with this hooks file under Ubuntu 24.04's `webhook` 2.8.0).

6.  Fetch the new site block,
    which adds the webhook route,
    and reload Caddy:

    ```sh
    sudo cp --archive /etc/caddy/aquati.cat.caddy /etc/caddy/aquati.cat.caddy.before-the-webhook
    sudo curl --fail --location --output /etc/caddy/aquati.cat.caddy $B/caddy-site-block/Caddyfile
    sudo caddy validate --config /etc/caddy/Caddyfile
    sudo systemctl reload caddy
    curl --silent --output /dev/null --write-out '%{http_code}\n' https://aquati.cat/hooks/aquati-cat-sysupdate
    ```

    **Expect** a line ending `Valid configuration`,
    then `404`:
    the server's own address is not a GitHub range,
    so Caddy answers as for a missing page.
    If `validate` fails,
    put the copy back with `sudo cp --archive /etc/caddy/aquati.cat.caddy.before-the-webhook /etc/caddy/aquati.cat.caddy`
    and tell the session.

7.  Create the webhook in the browser,
    at `https://github.com/Aquaticats/aquati.cat-builds/settings/hooks/new`:

    1.  **Payload URL**:
        `https://aquati.cat/hooks/aquati-cat-sysupdate`
    2.  **Content type**:
        `application/json`
    3.  **Secret**:
        the 40 hex characters from step 4
    4.  **SSL verification**:
        **Enable SSL verification**
    5.  **Which events would you like to trigger this webhook?**:
        **Let me select individual events.**,
        then tick **Releases** alone
    6.  **Active** ticked,
        then **Add webhook**

    **Expect** the new webhook's **Recent Deliveries** tab to list a `ping` delivery
    whose response is `403` with body `Hook rules were not satisfied.`.
    That proves the delivery passed Caddy and reached the receiver,
    which refused it because a ping is not a published release.
    A `404` instead means Caddy did not let GitHub's address through;
    a `500` with `Error occurred while evaluating hook rules.` means the secret differs between the two places.

8.  Clear the terminal so the secret leaves the screen:

    ```sh
    clear
    ```

## What to check

Status:
TODO

At the next publish:

- The webhook's **Recent Deliveries** lists a `release` delivery with response `200` and body `fetch requested`.
- The same publish also lists `release` deliveries for the actions `created`,
  `edited` and `released`,
  each with response `403`:
  the hooks file starts the update only on `published`,
  so these are expected,
  though GitHub marks them failed.
- On the server,
  `journalctl --unit aquati.cat-sysupdate-webhook.service --since -15min` shows
  `aquati-cat-sysupdate hook triggered successfully`,
  and `journalctl --unit aquati.cat-sysupdate.service --since -15min` shows the update starting in the same minute.
- In the publish run,
  the `verify` job's step **Wait for the origin to answer the new build**
  (the `wait-origin` job's step until 2026-12-06) ends in about the download's time,
  not up to five minutes after the release.

## The update that retries until the release lands

Status:
TODO

This section is for a server that already ran the Steps section.
The owner chose on 2026-12-06 that the webhook retry until the release lands
("Retry until it lands (Recommended)"):
in publish run 47641525550 the `published` delivery answered `200`,
yet the origin waited for its timer,
because GitHub's `releases/latest` can still name the previous release for some seconds after a publish.
The webhook now starts `aquati.cat-sysupdate-release@<build>.service`,
which starts the update and succeeds only once `/srv/aquati.cat/releases` holds that build,
and otherwise runs again 15 seconds later,
eight runs at most.
The hooks file also refuses a tag that is not a build id,
and the polkit rule lets the receiver's user start only that unit's instances.

Measured before handing over,
2026-12-06,
in an `ubuntu:24.04` container with systemd 255.4-1ubuntu8.19,
the four files below and a stand-in for the update:
a release that landed on the third update run made its instance fail twice and then succeed,
a release that never landed stopped its instance as `failed` after eight runs,
and the receiver answered `403` to an unsigned request,
to a tag that is not a build id and to an `edited` release.
In that container the receiver unit and `polkit.service` could not start under rootless podman,
so the receiver ran by hand as `aquati-cat-webhook` and `polkitd` by hand;
the units' own sandboxes were not part of the test.

On the server,
with `B` set as in the Setup section:

1.  Fetch the new unit,
    the changed hooks file and polkit rule,
    and the receiver's unit,
    whose comments changed:

    ```sh
    sudo curl --fail --location --output '/etc/systemd/system/aquati.cat-sysupdate-release@.service' "$B/server-files-for-sysupdate/aquati.cat-sysupdate-release@.service"
    sudo curl --fail --location --output /etc/webhook/aquati.cat-sysupdate.json $B/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.json
    sudo curl --fail --location --output /etc/polkit-1/rules.d/50-aquati.cat-sysupdate-webhook.rules $B/server-files-for-sysupdate/50-aquati.cat-sysupdate-webhook.rules
    sudo curl --fail --location --output /etc/systemd/system/aquati.cat-sysupdate-webhook.service $B/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.service
    ```

    **Expect** no output.

2.  Reload systemd and restart the receiver:

    ```sh
    sudo systemctl daemon-reload
    sudo systemctl restart aquati.cat-sysupdate-webhook.service
    systemctl is-active aquati.cat-sysupdate-webhook.service
    curl --silent --request POST http://127.0.0.1:9741/hooks/aquati-cat-sysupdate; echo
    ```

    **Expect** `active`,
    then `Hook rules were not satisfied.`.

3.  Check that the receiver's user may start the unit for the build already installed,
    and not the update itself:

    ```sh
    build=$(basename "$(readlink /srv/aquati.cat/releases/current)"); build=${build#aquati.cat_}; echo "$build"
    sudo -u aquati-cat-webhook systemctl start --no-ask-password "aquati.cat-sysupdate-release@$build.service"; echo "exit=$?"
    systemctl show --property=Result "aquati.cat-sysupdate-release@$build.service"
    sudo -u aquati-cat-webhook systemctl start --no-ask-password aquati.cat-sysupdate.service; echo "exit=$?"
    ```

    **Expect** the build id the site serves now,
    then `exit=0` and `Result=success`
    (that build is installed,
    so one run of the update succeeds),
    then `Failed to start aquati.cat-sysupdate.service: Interactive authentication required.` and `exit=1`.

At the next publish,
besides the What to check section:

- `systemctl list-units --all --no-legend 'aquati.cat-sysupdate-release@*'` lists the new build's instance,
  and `systemctl show --property=Result,NRestarts "aquati.cat-sysupdate-release@<build>.service"` shows `Result=success`;
  `NRestarts` counts the runs that came before the release reached `releases/latest`.
- The origin wait of the publish run's `verify` job
  (the `wait-origin` job until 2026-12-06) ends within about the time those runs took.

To undo this update alone,
fetch the previous hooks file and polkit rule and remove the new unit:

```sh
P=https://raw.githubusercontent.com/Aquaticats/Monochromatic/10475103b3/package/ssg/aquati.cat
sudo curl --fail --location --output /etc/webhook/aquati.cat-sysupdate.json $P/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.json
sudo curl --fail --location --output /etc/polkit-1/rules.d/50-aquati.cat-sysupdate-webhook.rules $P/server-files-for-sysupdate/50-aquati.cat-sysupdate-webhook.rules
sudo rm '/etc/systemd/system/aquati.cat-sysupdate-release@.service'
sudo systemctl daemon-reload
sudo systemctl restart aquati.cat-sysupdate-webhook.service
```

## Restore

Status:
TODO

The timer keeps working through every step below,
so removing the webhook only brings back the wait.

1.  Delete the webhook at `https://github.com/Aquaticats/aquati.cat-builds/settings/hooks`.
2.  Stop the receiver and remove its files and user:

    ```sh
    sudo systemctl disable --now aquati.cat-sysupdate-webhook.service
    sudo rm /etc/systemd/system/aquati.cat-sysupdate-webhook.service /etc/webhook/aquati.cat-sysupdate.json /etc/polkit-1/rules.d/50-aquati.cat-sysupdate-webhook.rules /etc/aquati.cat-sysupdate-webhook.env
    sudo systemctl daemon-reload
    sudo userdel aquati-cat-webhook
    sudo apt remove --yes webhook
    ```

3.  Put the old block back and reload Caddy:

    ```sh
    sudo cp --archive /etc/caddy/aquati.cat.caddy.before-the-webhook /etc/caddy/aquati.cat.caddy
    sudo systemctl reload caddy
    ```
