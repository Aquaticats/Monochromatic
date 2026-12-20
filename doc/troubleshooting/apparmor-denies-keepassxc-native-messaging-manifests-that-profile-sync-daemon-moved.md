# KeePassXC 2.8.0 cannot save its Chrome manifests once profile-sync-daemon links them into `/run/user/<uid>/psd`

## Symptom

KeePassXC showed a modal dialog titled `Browser Plugin Failure`:

```text
# KeePassXC 2.8.0 dialog, first seen 2026-12-20
Could not save the native messaging script file for chrome.
```

The journal holds one line per failing browser.
The Chrome line came ten seconds after profile-sync-daemon finished its login sync,
and the Chromium line came the second the owner brought KeePassXC to the front the next day:

```text
# journalctl --boot --grep 'native message file'
Dec 19 20:52:30 <host> keepassxc[6335]: Browser Plugin: Failed to open native message file at  "/home/user/.config/google-chrome/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json"
Dec 20 11:00:32 <host> keepassxc[6335]: Browser Plugin: Failed to open native message file at  "/home/user/.config/chromium/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json"
```

The audit log names a different path for the same open:

```text
# /var/log/audit/audit.log, 2026-12-20T11:00:32-05:00
apparmor="DENIED" operation="open" class="file" profile="keepassxc" name="/run/user/1000/psd/user-chromium/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json" comm="keepassxc" requested_mask="wc" denied_mask="wc"
apparmor="DENIED" operation="open" class="file" profile="keepassxc" name="/run/user/1000/psd/user-chromium/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json" comm="keepassxc" requested_mask="r" denied_mask="r"
```

The audit log on this machine rotates within minutes,
so the Chrome denial of the evening before was no longer in it.
The same denial for the Chrome path was reproduced on 2026-12-20 (see "Verification").

Helium's KeePassXC-Browser extension was installed in two profiles,
yet no `keepassxc-proxy` process was running,
so the extension had no connection to KeePassXC either.

## Root cause

### profile-sync-daemon turns each browser folder into a link to its overlay

profile-sync-daemon 8.0 names each browser's overlay after the account and the browser,
in [`common/profile-sync-daemon.in:847-852`][psd-847]:

```bash
# common/profile-sync-daemon.in:847-852 (v8.0)
  local suffix=
  [[ -n "$check_suffix" ]] && suffix="-${1##*/}"
  DIR=$1
  BACKUP=$1-backup
  BACK_OVFS=$1-back-ovfs
  TMP=$VOLATILE/$user-$browser$suffix
```

and replaces the browser's own folder with a link to it,
in [`common/profile-sync-daemon.in:1015`][psd-1015]:

```bash
# common/profile-sync-daemon.in:1015 (v8.0)
  ln -sT "$TMP" "$DIR" &&
```

This machine's `~/.config/psd/psd.conf` leaves `#BROWSERS=()` commented out,
and at the login of 2026-12-19T20:52:20-05:00 the service mounted an overlay for each browser folder it supports and found,
Chromium and Chrome among them.
That made these links,
among others:

```text
# ls -la --directory ~/.config/chromium ~/.config/google-chrome
~/.config/chromium -> /run/user/1000/psd/user-chromium
~/.config/google-chrome -> /run/user/1000/psd/user-google-chrome
```

Each target is a `fuse.fuse-overlayfs` mount whose lower layer is `~/.config/<browser>-backup`.

### AppArmor matches the link's target, and the stock rules name only the home path

KeePassXC asks for `~/.config/google-chrome/...` and AppArmor checks `/run/user/1000/psd/user-google-chrome/...`:
the journal line and the audit line in "Symptom" are the same open.
The stock apparmor.d 0.4918.0 `keepassxc` profile grants the manifests only under the home path:

```apparmor
# /etc/apparmor.d/keepassxc
owner @{user_config_dirs}/chromium/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json rw,
owner @{user_config_dirs}/google-chrome{,-beta,-unstable}/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json rw,
```

No stock profile under `/etc/apparmor.d` names a `psd` path;
the only ones are this machine's `local/fusermount`,
`local/firefox` and `local/helium`.

### KeePassXC rewrites every enabled manifest and shows one blocking dialog per failure

KeePassXC builds the Linux paths from these folder names,
in [`src/browser/NativeMessageInstaller.cpp:67-68`][nmi-67]:

```cpp
# src/browser/NativeMessageInstaller.cpp:67-68
    const QString TARGET_DIR_CHROME = QStringLiteral("/google-chrome/NativeMessagingHosts");
    const QString TARGET_DIR_CHROMIUM = QStringLiteral("/chromium/NativeMessagingHosts");
```

A browser counts as enabled when its manifest exists,
in [`src/browser/NativeMessageInstaller.cpp:90`][nmi-90]:

```cpp
# src/browser/NativeMessageInstaller.cpp:90
    return QFile::exists(getNativeMessagePath(browser));
```

At startup,
[`src/browser/BrowserService.cpp:99-105`][service-99] calls `updateBinaryPaths()`:

```cpp
# src/browser/BrowserService.cpp:99-105
void BrowserService::setEnabled(bool enabled)
{
    if (enabled) {
        // Update KeePassXC/keepassxc-proxy binary paths to Native Messaging scripts
        if (browserSettings()->updateBinaryPath()) {
            browserSettings()->updateBinaryPaths();
        }
```

which rewrites each enabled browser in turn,
in [`src/browser/NativeMessageInstaller.cpp:131-138`][nmi-131]:

```cpp
# src/browser/NativeMessageInstaller.cpp:131-138
void NativeMessageInstaller::updateBinaryPaths()
{
    for (int i = 0; i < SupportedBrowsers::MAX_SUPPORTED; ++i) {
        if (isBrowserEnabled(static_cast<SupportedBrowsers>(i))) {
            setBrowserEnabled(static_cast<SupportedBrowsers>(i), true);
        }
    }
}
```

The write opens the file for writing,
then for reading as a fallback,
and fails when both are refused,
in [`src/browser/NativeMessageInstaller.cpp:366-379`][nmi-366]:

```cpp
# src/browser/NativeMessageInstaller.cpp:366-379
bool NativeMessageInstaller::createNativeMessageFile(SupportedBrowsers browser)
{
    auto path = getNativeMessagePath(browser);

    // Make the parent directory path if necessary
    QDir().mkpath(QFileInfo(path).absolutePath());

    QFile scriptFile(path);
    if (!scriptFile.open(QIODevice::WriteOnly)) {
        if (!scriptFile.open(QIODevice::ReadOnly)) {
            qWarning() << "Browser Plugin: Failed to open native message file at " << scriptFile.fileName();
            qWarning() << scriptFile.errorString();
            return false;
        }
```

Each failure raises a modal `QMessageBox::critical` inside that loop,
in [`src/browser/NativeMessageInstaller.cpp:100-116`][nmi-100]:

```cpp
# src/browser/NativeMessageInstaller.cpp:100-116
void NativeMessageInstaller::setBrowserEnabled(SupportedBrowsers browser, bool enabled)
{
    if (enabled) {
#ifdef Q_OS_WIN
        // Create a registry key
        QSettings settings(getTargetPath(browser), QSettings::NativeFormat);
        settings.setValue("Default", getNativeMessagePath(browser));
#endif
        // Always create the script file
        if (!createNativeMessageFile(browser)) {
            QMessageBox::critical(
                nullptr,
                QObject::tr("Browser Plugin Failure"),
                QObject::tr("Could not save the native messaging script file for %1.").arg(getBrowserName(browser)),
                QMessageBox::Ok);
        }
    } else {
```

So the Chrome dialog of the login waited until the owner pressed OK the next day;
the loop then reached Chromium,
failed again within the same second,
and wrote the Firefox manifest,
whose modification time is 2026-12-20T11:00:35-05:00.
The settings page takes the same path when it is saved,
in [`src/browser/BrowserSettingsWidget.cpp:249-250`][widget-249]:

```cpp
# src/browser/BrowserSettingsWidget.cpp:249-250
    settings->setBrowserSupport(BrowserShared::CHROME, m_ui->chromeSupport->isChecked());
    settings->setBrowserSupport(BrowserShared::CHROMIUM, m_ui->chromiumSupport->isChecked());
```

### Helium reads the Chrome manifest through the same link

Helium has no manifest of its own and falls back to Chrome's folder,
as [the earlier KeePassXC record][helium-fallback] traces in Helium's source.
`local/helium` granted that manifest only at `@{user_config_dirs}/google-chrome/...`,
so the `helium` profile also refused the read once the folder became a link.

## Verification

### Versions and harness

KeePassXC 2.8.0-6.1,
built from tag `2.8.0` at commit `1c2f23ef5914c0f442a00533def1689857afb5a7`;
profile-sync-daemon 1:8.0-1,
from tag `v8.0` at commit `1d923bc162c3d1dae17737779d1394f57c3e4908`;
apparmor 5.0.2-2 and apparmor.d 0.4918.0-2.

The harness runs small programs under each profile with `aa-exec`,
as the account,
so the `owner` rules apply as they do to the real programs.
`dd conv=notrunc` with `/dev/null` as input opens the file the way KeePassXC does,
for writing and creating,
and writes nothing;
the file sizes and modification times were the same before and after each run.

```sh
# run as the account; GC and CR are the two psd manifests
GC=/run/user/1000/psd/user-google-chrome/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json
CR=/run/user/1000/psd/user-chromium/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json
aa-exec --profile keepassxc -- /usr/bin/cat "$GC" >/dev/null; echo "exit=$?"
aa-exec --profile keepassxc -- /usr/bin/dd if=/dev/null of="$GC" conv=notrunc status=none; echo "exit=$?"
aa-exec --profile keepassxc -- /usr/bin/dd if=/dev/null of="$CR" conv=notrunc status=none; echo "exit=$?"
aa-exec --profile helium -- /usr/bin/cat "$GC" >/dev/null; echo "exit=$?"
sudo rg 'DENIED' /var/log/audit/audit.log | rg 'comm="(dd|cat)"'
```

### Before the rules, 2026-12-20T11:04:25-05:00 to 11:06:52-05:00

Failing:

- `keepassxc` reading either psd manifest:
  `Permission denied`,
  audit `requested_mask="r"`.
- `keepassxc` opening either psd manifest for writing:
  `Permission denied`,
  audit `requested_mask="wc"`,
  the mask the real KeePassXC open was refused.
- `helium` reading the Chrome psd manifest:
  `Permission denied`,
  audit `requested_mask="r"`.

Working (controls):

- `keepassxc` reading `~/.config/keepassxc/keepassxc.ini`:
  exit 0.
- `keepassxc` opening `~/.mozilla/native-messaging-hosts/org.keepassxc.keepassxc_browser.json` for writing,
  a folder profile-sync-daemon does not move:
  exit 0.

### After the rules, loaded 2026-12-20T11:07:18-05:00

Working:

- `keepassxc` reading and opening for writing both psd manifests:
  exit 0 for all four.
- `helium` reading the Chrome psd manifest:
  exit 0.

Still refused (negative controls):

- `keepassxc` opening `com.hydra.host.json` in the same psd folder for writing:
  `Permission denied`,
  audit `requested_mask="wc"`.
- `helium` opening the Chrome psd manifest for writing:
  `Permission denied`,
  audit `requested_mask="wc"`.

No other denial from these runs reached the audit log.

### In the running applications

The rules apply to running processes when the profile is replaced;
KeePassXC was not restarted.
A watcher polled both manifests,
the process list and the audit log every ten seconds from 2026-12-20T11:08:08-05:00.
The owner was asked to save KeePassXC's browser-integration settings and to reconnect the Helium extension.
The watcher then saw:

- At 11:10:01-05:00 both psd manifests got a new modification time,
  so KeePassXC's write succeeded and no dialog was raised.
- At 11:10:14-05:00 Helium started `/usr/bin/keepassxc-proxy chrome-extension://oboonakemofpalcgghocfoadofidjkkk/`,
  confined as `helium (enforce)`.
- No native-messaging or `psd` denial from `keepassxc` or `helium` reached the audit log.

The original trigger,
KeePassXC starting right after profile-sync-daemon at login,
has not run since the rules were loaded;
the settings save calls the same `createNativeMessageFile` for each enabled browser.

### The same settings save also writes the autostart entry

The save logged one more denial,
on a path profile-sync-daemon does not touch:

```text
# /var/log/audit/audit.log, 2026-12-20T11:10:01-05:00
apparmor="DENIED" operation="open" class="file" profile="keepassxc" name="/home/user/.config/autostart/org.keepassxc.KeePassXC.desktop" comm="keepassxc" requested_mask="wc" denied_mask="wc"
```

KeePassXC rewrites the entry with a plain open whenever autostart is on,
and only logs a warning when that fails,
in [`src/gui/osutils/nixutils/NixUtils.cpp:152-157`][nix-152]:

```cpp
# src/gui/osutils/nixutils/NixUtils.cpp:152-157
    if (enable) {
        QFile desktopFile(getAutostartDesktopFilename(true));
        if (!desktopFile.open(QIODevice::WriteOnly)) {
            qWarning("Failed to create autostart desktop file.");
            return;
        }
```

The entry written on 2026-11-19 stayed in place and kept starting KeePassXC,
so nothing visible failed;
turning autostart off would have failed the same way,
because the removal needs write permission too.
The stock profile has no rule for this file.
With the rule in "Verified workarounds" loaded at 11:11:08-05:00,
the `dd` write-open of the entry under `keepassxc` changed from `Permission denied` to exit 0,
the same open of `cachyos-hello.desktop` in the same folder stayed refused,
and the entry's size and modification time did not change.

## Verified workarounds

### Name the psd manifest paths in the local overrides

```apparmor
# /etc/apparmor.d/local/keepassxc (appended)
owner @{run}/user/@{uid}/psd/*-{chromium,google-chrome{,-beta,-unstable}}/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json rw,
```

```apparmor
# /etc/apparmor.d/local/helium (appended)
owner @{run}/user/@{uid}/psd/*-google-chrome/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json r,
```

```apparmor
# /etc/apparmor.d/local/keepassxc (appended), for the autostart entry
owner @{user_config_dirs}/autostart/org.keepassxc.KeePassXC.desktop rw,
```

Reload only the two profiles:

```sh
# run as root
apparmor_parser --replace --write-cache /etc/apparmor.d/keepassxc
apparmor_parser --replace --write-cache /etc/apparmor.d/helium
```

The browser set mirrors the stock home-path rule,
so the profile grants the same file in both places and nothing else.
The leading `*-` stands for the account name profile-sync-daemon puts first,
so the rule carries no user name.
The stock home-path rules stay:
when profile-sync-daemon stops it removes the links and the home paths are real folders again.

Tradeoffs:

- KeePassXC may rewrite or remove its own autostart entry,
  and no other file in that folder.
- KeePassXC may write,
  and Helium may read,
  one more copy of the same manifest,
  in a folder only the account owns.
- A write lands in the overlay's upper layer in memory,
  and reaches `~/.config/<browser>-backup` at profile-sync-daemon's next sync;
  a crash before then loses it,
  and the next KeePassXC start writes it again.
- Brave and Edge are not in profile-sync-daemon's browser list ([`common/psd.conf:23-55`][psd-conf]),
  so their home-path rules still match.
- Vivaldi is not covered:
  the stock profile grants no Vivaldi manifest anywhere,
  and the Vivaldi folder here holds no KeePassXC manifest.

## What does not work

These were judged from the source and this machine's policy;
none of them was tried.

- Granting only read:
  KeePassXC accepts a read-only manifest only when its contents equal what it would write,
  in [`src/browser/NativeMessageInstaller.cpp:381-390`][nmi-381],
  so a changed proxy path would still fail;
  and the stock rule is `rw`.
- Copying the manifest into Helium's own `NativeMessagingHosts` folder:
  the KeePassXC dialog comes from KeePassXC's own write,
  which that copy does not change.
- Moving the work out of profile-sync-daemon's reach,
  or turning the profile off:
  this machine widens the `local/` file instead,
  and the narrow rule was enough.

## Upstream filing decision

`.out-of-scope/` holds no entry for AppArmor,
apparmor.d,
KeePassXC or profile-sync-daemon.
On 2026-12-20,
`gh search issues 'profile-sync-daemon' --repo roddhjav/apparmor.d`
and `gh search issues 'psd' --repo roddhjav/apparmor.d` returned five issues.
Their bodies and comments name profile-sync-daemon only once,
as an installed package in a path list of #559.
`gh search prs` with the same two terms returned one pull request,
#1168,
merged 2026-07-09:
its log quotes a Firefox `psd` path,
and its KeePassXC change is the browser socket,
not a `psd` path.
The `keepassxc` profile on apparmor.d's default branch still names the manifests only under the home paths,
in `apparmor.d/profiles-g-l/keepassxc:55-57`.
Only apparmor.d was searched;
KeePassXC's and profile-sync-daemon's trackers were not.

1.  **Is it really upstream's fault?**
    No.
    KeePassXC writes the documented path,
    profile-sync-daemon links it as designed,
    and the stock profile is right for a home folder that is not a link.
    The gap is this machine's combination of the two.
2.  **Can upstream fix it?**
    apparmor.d could add psd paths to every browser-adjacent profile,
    so this holds.
3.  **Are they supporting this use case?**
    No evidence:
    no stock profile here names a `psd` path,
    and the searches found no request for one.
4.  **Would the repo welcome our contribution?**
    Not evaluated,
    because the first and third constraints fail.
5.  **Will they likely fix it?**
    Not evaluated for the same reason.
6.  **Have we prototyped a compatible fix?**
    Only the consumer-side rule,
    which is local policy and not an upstream patch.

### Upstream artifact: nothing to add

No issue or comment is drafted:
the cause and the fix are local to this machine's policy,
and a report would ask apparmor.d to support a layout it does not claim to support.
Filing would be the poster's decision,
and would carry account-reputation and trust-list risks that are not assessed here.

[nmi-67]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L67-L68
[nmi-90]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L90
[nmi-100]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L100-L116
[nmi-131]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L131-L138
[nmi-366]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L366-L379
[service-99]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/BrowserService.cpp#L99-L105
[widget-249]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/BrowserSettingsWidget.cpp#L249-L250
[psd-847]: https://github.com/graysky2/profile-sync-daemon/blob/1d923bc162c3d1dae17737779d1394f57c3e4908/common/profile-sync-daemon.in#L847-L852
[nix-152]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/gui/osutils/nixutils/NixUtils.cpp#L152-L157
[nmi-381]: https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/browser/NativeMessageInstaller.cpp#L381-L390
[psd-conf]: https://github.com/graysky2/profile-sync-daemon/blob/1d923bc162c3d1dae17737779d1394f57c3e4908/common/psd.conf#L23-L55
[psd-1015]: https://github.com/graysky2/profile-sync-daemon/blob/1d923bc162c3d1dae17737779d1394f57c3e4908/common/profile-sync-daemon.in#L1015
[helium-fallback]: keepassxc-state-lock-native-messaging-stall.md#the-native-host-manifest-was-already-discoverable
