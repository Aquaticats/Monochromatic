# Helium 0.22 crashes on a location prompt answer while the approximate-geolocation flag is on

## Status

Recorded 2026-12-04T10:36:11-05:00 by an agent session;
incomplete and not approved by the owner.

The cause is the `helium://flags` entry **Approximate geolocation permission**
(`approximate-geolocation-permission`),
which the owner's `Local State` lists as enabled.
On a scratch copy of the owner's profile,
answering the location prompt crashed Helium in every run with the flag
and in no run without it.
The real browser still has the flag enabled;
resetting it is the owner's step,
in [Reset the approximate-geolocation flag](#reset-the-approximate-geolocation-flag).
Nobody has yet confirmed the fix on the real browser.

This record replaces `doc/troubleshooting/helium-geolocation-never-allow-embedded-reprompt.md`
(renamed 2026-12-04).
Its diagnosis,
Chromium's embedded-prompt re-creation bug,
and its workaround,
`--disable-features=GeolocationElement`,
were wrong;
see [Correction of the 2026-11-27 record](#correction-of-the-2026-11-27-record).

## Symptom

Answering a site's location prompt terminates the whole browser with `SIGTRAP`.
Two crashes are on record:

- 2026-11-27T19:39:03-05:00 on www.bestbuy.ca,
  after the owner clicked **Never allow**.
- 2026-12-04T10:02:15-05:00 on app.jobvite.com.
  That process ran with `--disable-features=GeolocationElement` on its command line.

Both cores hold the strings of the ordinary prompt anchored to the address bar,
not of an embedded `<geolocation>` element:

```text
app.jobvite.com wants to: Know your location
Allow while visiting the site
Allow this time
Never allow
```

The browser main thread dies on `ud2` while running a posted task.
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

Closing the prompt with its close button does not crash:
after the 2026-12-04 restart,
app.jobvite.com's `permission_autoblocking_data` gained a `dismiss_count`
at 2026-12-04T10:02:49-05:00 with no new core.

## Root cause

The owner's `~/.config/net.imput.helium/Local State` lists
`approximate-geolocation-permission@1` in `browser.enabled_labs_experiments`.
That turns on Chromium's `features::kApproximateGeolocationPermission`.

With the feature on,
Chromium 158 moves the profile's location settings from the `GEOLOCATION` type to `GEOLOCATION_WITH_OPTIONS`
and records `profile.default_content_setting_values.migrate_geolocation: true`;
with it off,
it moves them back and records `false`.
Source at tag `158.0.8127.88`:
`components/content_settings/core/browser/content_settings_default_provider.cc` lines 434 to 468
(`DefaultProvider::MigrateGeolocationDefaultValue`)
and `components/content_settings/core/browser/content_settings_pref_provider.cc` lines 535 to 563
(`PrefProvider::MigrateGeolocationExceptions`).
The owner's Default profile holds `migrate_geolocation: true`,
and no decision under the old `geolocation` exceptions.

Answering the prompt under this feature fails a fatal check in the browser process.
The binary is stripped,
so the failing check is not named.
Chromium's desktop prompt for this feature was still being built after the 158 branch:
`659dd8d3b5e1` "[ApproxLocation] Add Precise/Approximate choice to desktop permission prompt"
landed on the main branch on 2026-12-01 at version 161.0.8196.0.

## Verification

### Reproduction harness

- The official helium-linux release tarballs for 0.22.4.1,
  0.22.5.1 and 0.22.6.1,
  each checked against its GitHub release asset digest.
  The 0.22.5.1 tarball's `helium` has the same sha256 as the installed
  `/opt/helium-browser-bin/helium` (`abf3f340c15a77fb72c6c5fa9d9c130d07696eff0be5b90cc3a93dbc89dc9c7e`).
  Running from the scratch folder leaves the binary outside the enforcing `helium` AppArmor profile,
  which would deny a throwaway `--user-data-dir`.
- `monochromatic-nested-wayland-session --headless`,
  driven through its control socket with `click`,
  `key`,
  `title` and `screenshot`,
  so no input reached the desktop.
- A page on `http://localhost` that calls `navigator.geolocation.getCurrentPosition` on a click
  and writes the outcome into the title.
- Each arm in its own transient user unit with memory,
  CPU,
  task and IO limits.
- Owner-profile arms used a scratch copy of `Local State`
  plus the Default profile's `Preferences`,
  `Secure Preferences` and extension folders,
  never the live folder;
  every copy was deleted afterwards.

### Results

Fresh profiles never crashed:
every prompt button,
a page that requests location several times at once,
output scale 1 and 2,
and the owner's vertical-tab layout setting (`helium.browser.layout` `2`).

With the copy of the owner's profile,
**Never allow** crashed Helium in every arm that kept the flag:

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
- 0.22.6.1 (Chromium 158.0.8127.107).
- 0.22.4.1 (Chromium 158.0.8127.88).

With only `approximate-geolocation-permission@1` removed from the copied `Local State`,
**Never allow** completed and the page received `PERMISSION_DENIED`,
on 0.22.5.1 twice and on 0.22.6.1 once.
Helium rewrote `migrate_geolocation` to `false` at startup.

A fresh profile seeded with `migrate_geolocation: true` but no flag did not crash,
so the stored marker alone does not trigger it.

## Verified workaround

### Reset the approximate-geolocation flag

1.  Open `helium://flags` in Helium.
2.  Search for `Approximate geolocation permission`.
3.  Set it to **Default**.
4.  Click **Relaunch**;
    every Helium window closes and reopens.

`Local State` is shared by all three profiles,
so this covers them all.
Afterwards,
the Default profile's `profile.default_content_setting_values.migrate_geolocation` reads `false`.

The tradeoff is losing the approximate-location permission type.
Helium 0.22 has no desktop control for choosing it anyway;
that control arrived in Chromium 161.0.8196.0.
Re-test with the flag only on a Helium built on Chromium 161 or newer.

The ineffective `~/.config/helium-browser-flags.conf`,
which held only `--disable-features=GeolocationElement` and its comment,
was deleted on 2026-12-04;
it stops being passed at the next Helium start.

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
on the owner's report that **Never allow** then completed on Best Buy.

That check cannot be shown to have exercised the prompt:

- No profile holds a stored block for www.bestbuy.ca,
  which a completed **Never allow** writes.
- www.bestbuy.ca's `permission_autoblocking_data` shows `ignore_count: 4`
  and an ignore embargo starting 2026-11-27T19:46:39-05:00,
  half a minute after the flags file was written (2026-11-27T19:46:09-05:00).
  Four ignores place a site under a seven-day embargo,
  during which its requests are denied without a prompt
  (`components/permissions/permission_decision_auto_blocker.cc` lines 36,
  54,
  288 to 292 and 455 to 456 at tag `158.0.8127.88`).
  That embargo ends 2026-12-04T19:46:39-05:00,
  after which Best Buy prompts again.

The 2026-11-27 core no longer lists in `coredumpctl`,
and its scratch folder is gone,
so only the trap address `0x5631ae6efedd` survives;
its low twelve bits match the 2026-12-04 trap offset.

## Reading a core without `coredumpctl`

A core under `/var/lib/systemd/coredump/` carries an ACL entry that lets its owner read it,
so `zstdcat` streams it without extraction
and without the `coredumpctl` AppArmor grants.
Chromium keeps prompt text both as UTF-8 and UTF-16LE:

```sh
# Search both encodings; prompt strings showed up in each.
zstdcat /var/lib/systemd/coredump/core.helium.<...>.zst \
  | rg --text --only-matching '[ -~]{0,100}(wants to|Never allow)[ -~]{0,100}'
zstdcat /var/lib/systemd/coredump/core.helium.<...>.zst \
  | rg --text --encoding utf-16le --only-matching '[ -~]{0,100}(wants to|Never allow)[ -~]{0,100}'
```

The earlier record's AppArmor additions in `/etc/apparmor.d/local/coredumpctl`
and `/etc/apparmor.d/local/coredumpctl_gdb` still name a deleted folder:
`/home/user/temp/agent/helium-bestbuy-never-allow-crash-2026-11-27/`.
They now match nothing.

## Upstream filing decision

No issue is filed or recommended now.

1.  **Is it really upstream's fault?**
    Probably:
    the crash needs an experimental Chromium flag,
    and Helium 0.22.4.1,
    0.22.5.1 and 0.22.6.1 all crash the same way.
    No plain Chromium 158 build was run,
    so a contributing Helium patch is not ruled out.
2.  **Can upstream fix it?**
    Chromium owns the feature and was still building its desktop prompt
    when the 158 branch was cut.
3.  **Are they supporting this use case?**
    Not yet on desktop:
    the precise or approximate choice landed on main at 161.0.8196.0.
4.  **Would the repo welcome our contribution?**
    Unknown;
    a report against Chromium 158 would describe a flag state upstream has already moved past.
5.  **Will they likely fix it?**
    The desktop work is in progress on main;
    whether it removes this crash is untested.
6.  **Have we prototyped a compatible fix?**
    Resetting the flag passed on a copy of the owner's profile.

Filing would need the owner's approval;
re-test on a Chromium 161 based Helium first.
