# Helium 0.23.4.1 asks Google for a system-registered extension on first launch, before anyone answers its setup page

## Symptom

On a computer with KDE's `plasma-browser-integration` package,
a new Helium profile contacts `clients2.google.com` while its "Meet Helium" setup page is still waiting for an answer.
A firewall that asks about each program shows it as a connection from Helium.

Helium's network log shows what was asked:

```text
https://clients2.google.com/service/update2/crx?os=win&arch=x64&prod=chromecrx&acceptformat=crx3,puff&x=id=cimiefiiaegbelhefglklhhakcgmhkai&v=0.0.0.0&installsource=notfromwebstore&installedby=external&uc
```

The ID belongs to KDE's Plasma browser integration.
Google learns that this address runs a Chromium browser on a computer where something registered that extension.
Accepting Helium's services does not change the request,
and neither does turning off its "Proxy extension downloads and updates" setting.

## Why this matters for a browser sold as private

Helium's site says that it ["makes zero web requests on first launch (unless you've told it to)"][zero]
and that requests to the Chrome Web Store go through its services,
["so Google can't track your extension downloads/updates"][anonymized].
Its privacy policy asks for a bug report about [network requests without your consent][policy].

The owner's reading,
on 2026-12-25:
"Private also means good defaults and sometimes blocking before user interaction."
Here the default is a request to the one company the browser says it removed,
sent before the first question is answered.
Another program's file is enough to cause it,
so the person at the computer has no reason to expect it.

## Root cause

1.  Chromium on Linux reads extension registrations from a system folder,
    which [`chrome/common/chrome_paths.cc`][folder] names:

    ```cpp
    // chrome/common/chrome_paths.cc line 62, Chromium 159.0.8154.112
    FILE_PATH_LITERAL("/usr/share/chromium/extensions");
    ```

2.  `plasma-browser-integration` puts one there:

    ```json
    // /usr/share/chromium/extensions/cimiefiiaegbelhefglklhhakcgmhkai.json
    {
        "external_update_url": "https://clients2.google.com/service/update2/crx"
    }
    ```

3.  Chromium [takes that address from the file][provider] and queues the extension for download:

    ```cpp
    // chrome/browser/extensions/external_provider_impl.cc line 563
    GURL update_url(*external_update_url);
    ```

4.  Helium replaces the Web Store address that is compiled into Chromium with [a placeholder][placeholder]:

    ```diff
    -    "https://clients2.google.com/service/update2/crx";
    +    "https://update-url-to-be-replaced.qjz9zk";
    ```

5.  Before an update check it redirects or skips a queued extension only [if the address has the placeholder's host][compare]:

    ```cpp
    // patches/helium/core/proxy-extension-downloads.patch lines 195 to 215
    const GURL baseUrl = extension_urls::GetWebstoreUpdateUrl();
    // ...
    if (it.second.update_url().host() == baseUrl.host()) {
      // ...
      if (prefs && helium::ShouldAccessExtensionService(*prefs)) {
        it.second.OverrideURL(helium::GetExtensionUpdateURL(*prefs));
      } else {
        continue;
      }
    }
    ```

    The file holds Google's real address.
    Its host is not the placeholder's,
    so the check for consent inside that block never runs
    and the extension goes to the downloader with Google's address.

The `installsource=notfromwebstore` part of the request fits this:
Helium no longer recognizes Google's address as the Web Store.

### Helium's own patch turned these checks back on

Helium is built on the ungoogled-chromium patches.
One of them [deletes the call that starts extension update checks][removed],
so a queued extension is never asked for:

```diff
-  for (auto& fetch_list : fetches_preparing) {
-    for (auto& fetch : fetch_list.second)
-      StartUpdateCheck(std::move(fetch));
-  }
```

Helium's `reenable-update-checks.patch` [puts the same lines back][reenabled],
because Helium updates extensions through its own servers.
That makes the host comparison in step 5 the only thing standing between a registered extension and Google.
ungoogled-chromium 159.0.8154.58 with a registered extension contacted nobody in the same kind of test,
which [the browser comparison](../audit/tech-chromium-browser-private-first-launch-vet-2026-12-25.md) records.

### The check that knows the real address

Helium does have code that recognizes the real address.
[`CanPatchUpdateUrl`][patcher] compares against `clients2.google.com`,
but it is used for the address in an installed extension's manifest,
not for a queued one.

### A wrong reading on the way

Claude first told the owner that a profile with Helium's services accepted would ask Helium's servers instead.
That came from reading [`GetExtensionUpdateURL`][helper],
which returns Helium's address after consent,
without checking that a registered extension reaches it.
The variants with the services accepted disproved it:
Helium's servers and Google were both contacted.

## Verification

Tested on 2026-12-25 with `helium-browser-bin` 0.23.4.1-1,
the latest release that day,
and `plasma-browser-integration` 6.8.4-1.1.
The installed `helium` program has the same SHA-256 digest as the one in the official Linux archive of that release.
The patch file is unchanged on Helium's default branch at `1e76334f58f`.

### Reproduction

No name resolves in this run,
so nothing leaves the computer:

```bash
# The profile folder is below Helium's own folder because the AppArmor profile on this computer allows no other.
profile="$(mktemp --directory "${HOME}/.config/net.imput.helium/probe.XXXXXXXX")"
timeout 15 /opt/helium-browser-bin/helium --user-data-dir="${profile}" --headless=new --no-first-run \
  --host-resolver-rules='MAP * ~NOTFOUND' --log-net-log="${profile}/net.json" about:blank
rg --only-matching '"url":"https?://[^/"]+' "${profile}/net.json" | sort | uniq --count
```

It prints `clients2.google.com` and Helium's own `helium-services-are-disabled.qjz9zk`,
an address that cannot exist and marks a request Helium held back.

### Which setups contact Google

Each variant started an empty profile in a `bwrap` sandbox without a network and kept Helium's network log.
Each ran twice with the same result.

These ask Google:

- KDE's file present,
  setup unanswered.
- KDE's file replaced by one for the made-up ID `abcdefghijklmnopabcdefghijklmnop`.
  The request then names that ID.
- KDE's file present,
  Helium's services accepted.
- KDE's file present,
  services accepted,
  extension proxy off.
- An extension forced by the `ExtensionInstallForcelist` policy,
  setup unanswered.
  The request says `installedby=policy`.

These do not:

- The folder `/usr/share/chromium/extensions` empty,
  setup unanswered.
- The same folder empty,
  services accepted.

A normal window on a virtual screen gave the same two results.
A screenshot shows the "Meet Helium" page with "Use defaults" and "Configure" both unanswered while the log already held the request.
This variant ran once for each state of the folder.

### On the owner's own profiles

All three Helium profiles on this computer remember `https://clients2.google.com` as a server they reached.
That shows a real connection.
It does not show which part of the browser made it.

## Verified workarounds

### Remove the package

```bash
sudo pacman --remove plasma-browser-integration
```

Done on this computer on 2026-12-25,
on the owner's choice "Remove it (Recommended)".
Nothing depended on the package,
and no Helium,
Firefox or Zen profile had its extension.
The reproduction then showed only Helium's own disabled address.
The tradeoffs:
Plasma loses its media controls,
tabs and downloads for browsers that do have the extension,
installing the `plasma` package group again brings the package back,
and a file from another package still gets through.

### Hide the folder from Helium alone

```text
# /etc/apparmor.d/local/helium
deny /usr/share/chromium/extensions/{,**} r,
```

Reload with `sudo apparmor_parser --replace --write-cache /etc/apparmor.d/helium`.
Tested with a temporary copy of the profile:
no request to Google in either run.
The tradeoffs:
it needs the `helium` AppArmor profile,
no system package can offer Helium an extension any more,
and a `deny` rule leaves no trace in the audit log.

### Keep pacman from installing the file

```ini
# /etc/pacman.conf
NoExtract = usr/share/chromium/extensions/cimiefiiaegbelhefglklhhakcgmhkai.json
```

Tested by installing the package into an empty root:
that one file was missing and the rest was there.
The tradeoffs:
the file already on the computer stays until the package is installed again,
no Chromium-based browser that reads this folder is offered KDE's extension any more,
and a file from another package still gets through.

### Block external extensions by policy

```json
// /etc/chromium/policies/managed/no-external-extensions.json
{ "BlockExternalExtensions": true }
```

Tested with the official release outside AppArmor:
no request to Google in either run.
The tradeoffs:
every Chromium-based browser that reads this folder follows it.
On this computer it does nothing for Helium,
because the AppArmor profile refuses Helium the policy folder.

## What does not work

- Accepting Helium's services,
  or turning the extension proxy off.
- Blocking the ID with the `ExtensionSettings` policy and `"installation_mode": "blocked"`:
  the request is still sent.
- Testing a policy with the installed Helium on this computer.
  AppArmor refuses it `/etc/chromium/policies/managed/`,
  so every policy looks useless there.

## Upstream filing decision

Do not file text written by an agent.
Helium's `CONTRIBUTING.md` says:
["Do not use AI to generate issue or PR descriptions. You will get banned for spam without review."][ban]
No exemption in `.out-of-scope/` covers Helium.

[Issue 235][issue],
"Helium talks to Google the second the browser opens for the first time",
reports the same symptom from macOS.
It was closed on 2025-10-10 because nobody could reproduce it on a clean computer.
The thread lacks what this page has:
a cause that can be switched on and off.

- A maintainer said there is ["no way it could be used for a web request"][noway].
- A maintainer asked whether an app might be [trying to install an extension into Helium][asked].
- A maintainer wrote afterwards that ["it would be good to make sure this never happens"][never].

Whether a registered extension caused that report is unknown:
the reporter named no such app,
and macOS keeps these files elsewhere.

1.  **Upstream's fault:**
    yes.
    KDE's file uses Chromium's documented mechanism,
    and Helium promises no such request.
2.  **Can upstream fix it:**
    yes,
    in the block of step 5.
3.  **Supported use:**
    yes,
    it is a promise on the front page.
4.  **Contributions welcome:**
    not from an agent.
    The issue forms also threaten a permanent ban for duplicates,
    and non-trivial changes need a confirmed issue first.
5.  **Likely to be fixed:**
    the last comment on issue 235 points that way.
6.  **Prototype:**
    none.
    The fourth constraint already fails,
    and testing one means building Chromium.
    An untested idea is to treat a queued address as the Web Store when `CanPatchUpdateUrl` accepts it as well.

Searches on 2026-12-25 of `imputnet/helium` and `imputnet/helium-linux` for "clients2.google.com",
"update2/crx",
"external extension",
"plasma browser integration",
"connects to google" and "onboarding consent services" found no other report of this.
[Issue 1737](https://github.com/imputnet/helium/issues/1737) is about policy-forced extensions that do not install.
No open pull request names this in its title.
A search of the checkout for a vouching or blocklist file found none.

A person can report this in their own words.
Their account carries the risk:
the maintainers ban for reports they judge machine-written or duplicate,
and other projects can see it.
Whether to post is that person's decision.
The facts the thread lacks,
do not file as-is:

```markdown
- Reproduced on Linux with 0.23.4.1 and an empty profile, setup page unanswered.
- Trigger: a JSON file in `/usr/share/chromium/extensions` with `external_update_url` set to Google's address. KDE's `plasma-browser-integration` ships one.
- Removing the file stops the request. A file with a made-up ID sends that ID to Google.
- Accepting Helium services does not change it.
- `GetPendingIdsForUpdateCheck` compares the queued address with the placeholder host, so Google's real address skips the consent check.
```

[zero]: https://helium.computer/#:~:text=Helium%20makes%20zero%20web%20requests%20on%20first%20launch
[anonymized]: https://helium.computer/#:~:text=so%20Google%20can%27t%20track%20your%20extension%20downloads
[policy]: https://helium.computer/privacy#:~:text=network%20requests%20without%20your%20consent
[folder]: https://github.com/chromium/chromium/blob/320e043c27115e490236803d38a3bac84239eff5/chrome/common/chrome_paths.cc#L58-L63
[provider]: https://github.com/chromium/chromium/blob/320e043c27115e490236803d38a3bac84239eff5/chrome/browser/extensions/external_provider_impl.cc#L553-L577
[placeholder]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/patches/helium/core/proxy-extension-downloads.patch#L6-L8
[compare]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/patches/helium/core/proxy-extension-downloads.patch#L195-L217
[patcher]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/chromium/extensions/common/manifest_handlers/manifest_url_patcher.cc#L14-L24
[removed]: https://github.com/ungoogled-software/ungoogled-chromium/blob/f14b2da7fafc8546ae2b303fcbb5df360ecb04a3/patches/core/ungoogled-chromium/disable-webstore-urls.patch#L133-L136
[reenabled]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/patches/helium/core/reenable-update-checks.patch#L28-L31
[helper]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/chromium/components/helium_services/helium_services_helpers.cc#L126-L132
[ban]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/CONTRIBUTING.md?plain=1#L19-L20
[issue]: https://github.com/imputnet/helium/issues/235
[noway]: https://github.com/imputnet/helium/issues/235#issuecomment-3388892461
[asked]: https://github.com/imputnet/helium/issues/235#issuecomment-3389786517
[never]: https://github.com/imputnet/helium/issues/235#issuecomment-3391324437
