# Helium 0.22 with the approximate-geolocation flag on crashes when Never allow is clicked on a location prompt

Note 2026-12-16T23:25:58-05:00:
`doc/troubleshooting/helium-geolocation-never-allow-embedded-reprompt.md` left the tree on 2026-12-04 in `32e43627b9`.

## Status

Recorded 2026-12-04T10:43:00-05:00 by an agent session;
incomplete and not approved by the owner.

The cause is the `helium://flags` entry **Approximate geolocation permission**
(`approximate-geolocation-permission`),
which the owner's `Local State` lists as enabled.
On a scratch copy of the owner's profile,
clicking **Never allow** crashed Helium in every run with the flag
and in no run without it.
The owner reset the flag in `helium://flags` and relaunched;
the relaunched browser started at 2026-12-04T11:06:26-05:00.
At 2026-12-04T11:20:32-05:00 the passive half of the [Acceptance check](#acceptance-check) passed:
the entry is gone from `Local State`,
and the Default profile's default and per-site `migrate_geolocation` markers read `false`.
The active half passed at 2026-12-04T11:25:38-05:00 (stored-block time 2026-12-04T16:25:38.451Z):
the owner clicked **Never allow** on the harness test page served at `http://localhost:48731/`,
the page reported the denial,
the browser process started at 11:06:26 kept running,
`profile.content_settings.exceptions.geolocation` gained `"http://localhost:48731,*"` with `setting: 2` (block),
and `coredumpctl` listed no Helium core from `/opt/helium-browser-bin` after the relaunch.
The job-application site did not show a prompt for this check;
its profile state held no block or embargo,
so it most likely asks only at one step of its form.

This record replaces `doc/troubleshooting/helium-geolocation-never-allow-embedded-reprompt.md`
(renamed 2026-12-04).
Its diagnosis,
Chromium's embedded-prompt re-creation bug,
and its workaround,
`--disable-features=GeolocationElement`,
were wrong;
see [Correction of the 2026-11-27 record](#correction-of-the-2026-11-27-record).
Site names are left out of this public record.

## Symptom

Clicking **Never allow** on a site's location prompt terminates the whole browser with `SIGTRAP`.
Two crashes are on record:

- 2026-11-27T19:39:03-05:00 on a retail site,
  after the owner clicked **Never allow**.
- 2026-12-04T10:02:15-05:00 on a job-application site.
  Which button was clicked is not on record.
  That process ran with `--disable-features=GeolocationElement` on its command line.

Both cores hold the strings of the ordinary prompt anchored to the address bar,
not of an embedded `<geolocation>` element:

```text
<site> wants to: Know your location
Allow while visiting the site
Allow this time
Never allow
```

The browser main thread dies on `ud2`.
The 2026-12-04 core's first frames are:

```text
#0  helium + 0xb319edd
#1  helium + 0x6f187b9
#2  helium + 0x71f544d
#3  helium + 0xdb2f1ff
#4  helium + 0x6f01593
#5  helium + 0x72e2b1e
#6  helium + 0x366f4c5
```

Reading the unsymbolized frames that follow as the message loop running a posted task is an inference.

A dismissal did not crash:
after the 2026-12-04 restart,
the job-application site's `permission_autoblocking_data` gained a `dismiss_count`
at 2026-12-04T10:02:49-05:00 with no new core.

## Root cause

The owner's `~/.config/net.imput.helium/Local State` lists
`approximate-geolocation-permission@1` in `browser.enabled_labs_experiments`.
That turns on Chromium's `features::kApproximateGeolocationPermission`.

With the feature on,
Chromium 158 moves the profile's default location setting from the `GEOLOCATION` type to `GEOLOCATION_WITH_OPTIONS`
and records `profile.default_content_setting_values.migrate_geolocation: true`;
with the feature off,
it moves the setting back and records `false`
([`content_settings_default_provider.cc` lines 434 to 468 at tag `158.0.8127.88`][default-provider-migration]):

```cpp
  // Migrate when the feature gets enabled the first time.
  if (base::FeatureList::IsEnabled(
          features::kApproximateGeolocationPermission) &&
      !prefs_->GetBoolean(kGeolocationMigrateDefaultValue)) {
    ...
    ChangeSetting(ContentSettingsType::GEOLOCATION_WITH_OPTIONS,
                  info->delegate().ToValue(geolocation_setting));
    prefs_->SetBoolean(kGeolocationMigrateDefaultValue, true);
  }

  // Migrate back when the feature is disabled the first time.
  if (!base::FeatureList::IsEnabled(
          features::kApproximateGeolocationPermission) &&
      prefs_->GetBoolean(kGeolocationMigrateDefaultValue)) {
    ...
    prefs_->SetBoolean(kGeolocationMigrateDefaultValue, false);
  }
```

Per-site decisions move the same way
([`content_settings_pref_provider.cc` lines 535 to 563][pref-provider-migration]):

```cpp
  if (base::FeatureList::IsEnabled(
          features::kApproximateGeolocationPermission) &&
      !prefs_->GetBoolean(kGeolocationMigrateExceptionsPref)) {
    auto* old_pref = GetPref(ContentSettingsType::GEOLOCATION);
    auto* options_pref = GetPref(ContentSettingsType::GEOLOCATION_WITH_OPTIONS);
    ...
    old_pref->ClearAllContentSettingsRules();
    prefs_->SetBoolean(kGeolocationMigrateExceptionsPref, true);
  }
```

The owner's Default profile holds `migrate_geolocation: true`
and no decision under the old `geolocation` exceptions.

Clicking **Never allow** under this feature fails a fatal check in the browser process.
The binary is stripped,
so the failing check is not named.
Chromium's desktop prompt for this feature was still being built after the 158 branch:
[`659dd8d3b5e1`][desktop-approximate-prompt-commit],
"[ApproxLocation] Add Precise/Approximate choice to desktop permission prompt",
landed on the main branch on 2026-12-01 at version 161.0.8196.0.

## Verification

### Versions under test

- helium-linux release tarballs 0.22.4.1,
  0.22.5.1 and 0.22.6.1,
  each checked against its GitHub release asset digest.
- The 0.22.5.1 tarball's `helium` has the installed `/opt/helium-browser-bin/helium`'s sha256,
  `abf3f340c15a77fb72c6c5fa9d9c130d07696eff0be5b90cc3a93dbc89dc9c7e`
  (CachyOS package `helium-browser-bin 0.22.5.1-1`).
- Helium 0.22.4.1 and 0.22.5.1 are Chromium 158.0.8127.88;
  0.22.6.1 is Chromium 158.0.8127.107.

### Harness

Running from a scratch folder keeps the binary outside the enforcing `helium` AppArmor profile,
which would deny a throwaway `--user-data-dir`.
The test page,
served by `python3 -m http.server` on `127.0.0.1`:

```html
<!doctype html>
<button id="ask" style="width:100%;height:100vh">Ask for location</button>
<script>
  document.getElementById('ask').addEventListener('click', () => {
    document.title = 'geo-asked';
    navigator.geolocation.getCurrentPosition(
      p => { document.title = 'geo-ok ' + p.coords.latitude; },
      e => { document.title = 'geo-err ' + e.code + ' ' + e.message; });
  });
</script>
```

Each arm ran in its own capped transient unit inside a headless nested Wayland session,
so no input reached the desktop:

```sh
# One arm; PROFILE is a scratch copy, never the live profile folder.
systemd-run --user --unit=helium-geolocation-repro-ARM --collect \
  --property=MemoryMax=6G --property=CPUQuota=800% --property=TasksMax=1024 --property=IOWeight=1 \
  --expand-environment=no --setenv=XDG_CONFIG_HOME=EMPTY_DIR --setenv=DISPLAY= -- \
  .cache/toolchain-bin/monochromatic-nested-wayland-session --headless --socket SOCK \
  --size 1080x1920 --scale 2 -- \
  TARBALL_DIR/helium --ozone-platform=wayland --user-data-dir=PROFILE \
  --no-first-run --no-default-browser-check --password-store=basic http://localhost:PORT/
# Then, through the control socket: leave fullscreen, raise the prompt, click Never allow, read the title.
printf 'key f11\n' | socat - UNIX-CONNECT:SOCK
printf 'click 640 960\n' | socat - UNIX-CONNECT:SOCK
printf 'click 311 273\n' | socat - UNIX-CONNECT:SOCK
printf 'title\n' | socat - UNIX-CONNECT:SOCK
coredumpctl list --since=-1min
```

Owner-profile arms copied `Local State`
and the Default profile's `Preferences`,
`Secure Preferences` and extension folders;
every copy was deleted afterwards.

### Patterns that work

- Fresh profiles,
  with no `helium://flags` entries:
  every prompt button,
  a page that requests location several times at once,
  output scale 1 and 2,
  and the owner's vertical-tab layout setting (`helium.browser.layout` `2`).
- The owner-profile copy with only `approximate-geolocation-permission@1` removed from `Local State`:
  **Never allow** completed and the page received `PERMISSION_DENIED`,
  on 0.22.5.1 twice and on 0.22.6.1 once.
  Helium rewrote `migrate_geolocation` to `false` at startup.
- A fresh profile seeded with `migrate_geolocation: true` but no flag:
  no crash,
  so the stored marker alone does not trigger it.

### Patterns that fail

Every owner-profile arm that kept the flag crashed on **Never allow** with `SIGTRAP`:

- 0.22.5.1,
  in three separate runs;
  the core's frames 0 to 6 match the 2026-12-04 core's offsets.
- 0.22.5.1 without the extension folders.
- 0.22.5.1 with `--disable-features=GeolocationElement`.
- 0.22.5.1 with `migrate_geolocation` deleted;
  the flag migrates the profile again at startup.
- 0.22.5.1 with the legacy `geolocation` default set to block;
  the prompt still appeared,
  because under the flag the setting lives in `geolocation_with_options`.
- 0.22.6.1.
- 0.22.4.1.

Only **Never allow** was clicked in the flagged arms;
**Allow while visiting the site** and **Allow this time** are untested with the flag on.

## Verified workaround

### Reset the approximate-geolocation flag

The measured route removes the entry from `Local State`,
as the passing arms did.
Every Helium window must be closed first,
because a running Helium rewrites `Local State`:

```sh
# Keep a copy, then drop only the approximate-geolocation entry.
cd ~/.config/net.imput.helium
cp --archive 'Local State' 'Local State.before-approximate-geolocation-reset'
jq '.browser.enabled_labs_experiments |= map(select(. != "approximate-geolocation-permission@1"))' \
  'Local State' > 'Local State.new'
mv 'Local State.new' 'Local State'
```

The same change through the UI,
not run in the harness but used on the owner's browser on 2026-12-04:
open `helium://flags`,
search for `Approximate geolocation permission`,
set it to **Default**,
and click **Relaunch**,
which closes and reopens every Helium window.

`Local State` is shared by all three profiles,
so either route covers them all.

The tradeoff is losing the approximate-location permission type.
Helium 0.22 has no desktop control for choosing it anyway;
that control arrived in Chromium 161.0.8196.0.
Re-test with the flag only on a Helium built on Chromium 161 or newer.

The ineffective `~/.config/helium-browser-flags.conf`,
which held only `--disable-features=GeolocationElement` and its comment,
was deleted on 2026-12-04.
**Relaunch** keeps the previous command line,
so the relaunched browser still carries `--disable-features=GeolocationElement`;
it drops at the next full quit and start.

### Acceptance check

- `approximate-geolocation-permission@1` is absent from `browser.enabled_labs_experiments` in `Local State`.
- The Default profile's `profile.default_content_setting_values.migrate_geolocation` reads `false`.
- **Never allow** on a site that actually shows the prompt leaves Helium running,
  stores a block for that origin under `profile.content_settings.exceptions.geolocation`,
  and adds no Helium core to `coredumpctl list`.
  The stored block is the evidence the 2026-11-27 check lacked.
- The retail site from 2026-11-27 cannot serve as the test
  until its ignore embargo ends at 2026-12-04T19:46:39-05:00.

## What does not work

- `--disable-features=GeolocationElement`:
  the 2026-12-04 crash and a reproduction arm both crashed with it.
- Upgrading to Helium 0.22.6.1,
  or downgrading to 0.22.4.1:
  both crash with the flag on.
- Blocking location by editing the legacy `geolocation` default while the flag is on:
  the prompt still appears.
- Treating Chromium `c00e3e4c171cabbd92ebcf0c91ba9b19b8a35096` as the fix:
  it repairs the embedded `<permission>` prompt flow,
  while both crashes came from the ordinary address-bar prompt.

## Correction of the 2026-11-27 record

The earlier record (commit `fe45f32b65`,
2026-11-27T19:50:10-05:00) named Chromium's embedded-prompt re-creation bug as the cause
and recorded `--disable-features=GeolocationElement` as verified,
on the owner's report that **Never allow** then completed on the retail site.

That check cannot be shown to have exercised the prompt:

- No profile holds a stored block for that site,
  which a completed **Never allow** writes.
- The site's `permission_autoblocking_data` shows `ignore_count: 4`
  and an ignore embargo starting 2026-11-27T19:46:39-05:00,
  half a minute after the flags file was written (2026-11-27T19:46:09-05:00).

Four ignores place a site under a seven-day embargo
([`permission_decision_auto_blocker.cc` lines 34 to 54][auto-blocker-constants],
[lines 455 to 458][auto-blocker-ignore-embargo]):

```cpp
constexpr int kDefaultIgnoresBeforeBlock = 4;
...
constexpr int kDefaultEmbargoDays = 7;
...
  if (current_ignore_count >= kDefaultIgnoresBeforeBlock) {
    PlaceUnderEmbargo(url, permission, kPermissionIgnoreEmbargoKey);
    return true;
  }
```

During the embargo the site's requests are denied without a prompt
([lines 288 to 292][auto-blocker-embargo-check]):

```cpp
  if (IsUnderEmbargo(permission_dict, kPermissionIgnoreEmbargoKey, current_time,
                     base::Days(kDefaultEmbargoDays))) {
    return content::PermissionResult(
        PermissionStatus::DENIED,
        content::PermissionStatusSource::MULTIPLE_IGNORES);
  }
```

The 2026-11-27 core no longer lists in `coredumpctl`,
and its scratch folder is gone,
so only the trap address `0x5631ae6efedd` survives;
its low twelve bits match the 2026-12-04 trap offset.

## Reading a core without `coredumpctl`

A core under `/var/lib/systemd/coredump/` carries an ACL entry that lets its owner read it,
so `zstdcat` streams it without extraction
and without the `coredumpctl` AppArmor grants.
Prompt text showed up both as UTF-8 and as UTF-16LE:

```sh
# Search both encodings.
zstdcat /var/lib/systemd/coredump/core.helium.<...>.zst \
  | rg --text --only-matching '[ -~]{0,100}(wants to|Never allow)[ -~]{0,100}'
zstdcat /var/lib/systemd/coredump/core.helium.<...>.zst \
  | rg --text --encoding utf-16le --only-matching '[ -~]{0,100}(wants to|Never allow)[ -~]{0,100}'
```

The earlier record's AppArmor additions in `/etc/apparmor.d/local/coredumpctl`
and `/etc/apparmor.d/local/coredumpctl_gdb` still name the deleted 2026-11-27 incident folder
under `/home/user/temp/agent/`.
They now match nothing.

## Upstream filing decision

Decision:
do not file.
No upstream issue or comment exists from this record.

`.out-of-scope/` holds no entry for Chromium or Helium (checked 2026-12-04).
On 2026-12-04 at about 10:12-05:00,
`gh search issues` over `imputnet/helium` and `imputnet/helium-linux`
for "location crash",
"geolocation",
"permission prompt crash",
"never allow" and "location permission" found no matching report.
The Chromium tracker was not searched,
and no trust-system search was run,
because nothing is to be filed.

1.  **Is it really upstream's fault?**
    Probably Chromium's:
    the crash needs an experimental Chromium flag,
    and Helium 0.22.4.1,
    0.22.5.1 and 0.22.6.1 all crash the same way.
    No plain Chromium 158 build was run,
    so a contributing Helium patch is not ruled out.
2.  **Can upstream fix it?**
    Yes;
    Chromium owns the feature.
3.  **Are they supporting this use case?**
    Not on desktop at 158:
    the desktop choice between precise and approximate location landed on main at 161.0.8196.0.
    This constraint fails.
4.  **Would the repo welcome our contribution?**
    Not checked,
    since constraint 3 already fails.
5.  **Will they likely fix it?**
    The desktop work is in progress on main;
    whether it removes this crash is untested.
6.  **Have we prototyped a compatible fix?**
    No.
    The prototype step does not apply while constraint 3 fails.

Filing is the poster's decision,
and a report under a real account carries reputational risk with maintainers;
nothing here recommends it.
Re-test on a Chromium 161 based Helium before reconsidering.

The kept draft (do not file as-is):

~~~md
# Browser crash (SIGTRAP) on "Never allow" with #approximate-geolocation-permission enabled (158, Linux)

Labels: none chosen

With chrome://flags/#approximate-geolocation-permission enabled on Linux,
clicking "Never allow" on the address-bar geolocation prompt crashes the browser process (ud2).
With the flag at Default, the same profile and page deny cleanly.

The flag moves geolocation settings to GEOLOCATION_WITH_OPTIONS
([content_settings_default_provider.cc#L434-L468](https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/content_settings/core/browser/content_settings_default_provider.cc#L434-L468)).
The desktop precise/approximate prompt landed later in
[659dd8d3b5e1](https://github.com/chromium/chromium/commit/659dd8d3b5e1d5a08dde61ccd5fc7ded6f657edc).

Reproduction: a page calling navigator.geolocation.getCurrentPosition() on click;
enable the flag; click the button; click "Never allow".

Suggested fix: none prototyped; re-test on 161.0.8196.0 or newer first.
~~~

[default-provider-migration]: https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/content_settings/core/browser/content_settings_default_provider.cc#L434-L468
[pref-provider-migration]: https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/content_settings/core/browser/content_settings_pref_provider.cc#L535-L563
[auto-blocker-constants]: https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/permissions/permission_decision_auto_blocker.cc#L34-L54
[auto-blocker-embargo-check]: https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/permissions/permission_decision_auto_blocker.cc#L288-L292
[auto-blocker-ignore-embargo]: https://github.com/chromium/chromium/blob/0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e/components/permissions/permission_decision_auto_blocker.cc#L455-L458
[desktop-approximate-prompt-commit]: https://github.com/chromium/chromium/commit/659dd8d3b5e1d5a08dde61ccd5fc7ded6f657edc
