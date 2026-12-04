# KService 6.32.0 on Plasma 6.8.3: Dolphin opens PDFs in PDF Arranger when Okular is not installed

Record pending owner review.
Claude Code diagnosed and changed the default on 2026-12-04T10:03:33-05:00
and checked the result through KService's own lookup.
The owner double-clicked a PDF in Dolphin afterwards and reported at 2026-12-04T10:34:31-05:00 that it opened in Helium.

## Symptom

Double-clicking a PDF in Dolphin opened PDF Arranger
(`com.github.jeromerobert.pdfarranger.desktop`),
a tool for reordering pages,
and not a viewer.
At the same moment `gio mime application/pdf` named `firefox.desktop` as the default,
so GIO's answer did not predict what Dolphin opened.

## Root cause

### The user's list has no PDF default, and the Plasma default names an absent app

`~/.config/mimeapps.list` had no `application/pdf` line in any group.
The only PDF default on the machine came from Plasma:
`/usr/share/applications/kde-mimeapps.list`,
owned by `plasma-desktop 6.8.3-1.1`,
has this line in its `[Default Applications]` group:

```ini
# /usr/share/applications/kde-mimeapps.list, line 107
application/pdf=org.kde.okular.desktop
```

`pacman -Q okular` reports that Okular is not installed.

### KService skips a listed app it cannot find

While building its database,
KService reads every `mimeapps.list` and looks up each named app by desktop ID.
An ID with no desktop file is logged and skipped,
so the Okular line raises no app's rank
([`kmimeassociations.cpp:118-127`][kmimeassociations-unknown]):

```cpp
// src/sycoca/kmimeassociations.cpp
            for (const QString &service : services) {
                KService::Ptr pService = m_serviceFactory->findServiceByStorageId(service);
                if (!pService) {
                    qCDebug(SYCOCA) << file << "specifies unknown service" << service << "in" << group.name();
                } else {
                    // qDebug() << "adding mime" << resolvedMimeName << "to service" << pService->entryPath() << "pref=" << pref;
                    m_offerHash.addServiceOffer(resolvedMimeName, KServiceOffer(pService, pref, 0));
                    --pref;
                }
            }
```

### The remaining apps tie, and the tie goes to the alphabetically first desktop ID

An app that only declares the type in its own `MimeType=` key gets preference 1
([`kbuildservicefactory.cpp:233`][kbuildservicefactory-preference]):

```cpp
// src/sycoca/kbuildservicefactory.cpp
            KServiceOffer offer(service, 1 /* preference; always 1 here, may be higher based on KMimeAssociations */, 0);
```

The offers for each type are sorted with `std::stable_sort`
([`kbuildservicefactory.cpp:320`][kbuildservicefactory-sort]),
and the comparison falls back to the desktop ID
when inheritance level and preference are equal
([`kserviceoffer.cpp:59-76`][kserviceoffer-order]):

```cpp
// src/services/kserviceoffer.cpp
    // if the above is all equal, use storageId as last sorting
    return service()->storageId() < _o.service()->storageId();
```

`KApplicationTrader::preferredService` returns the first offer
([`kapplicationtrader.cpp:87-94`][kapplicationtrader-preferred]):

```cpp
// src/services/kapplicationtrader.cpp
    const KService::List offers = queryByMimeType(mimeType);
    if (!offers.isEmpty()) {
        return offers.at(0);
    }
```

Among the installed PDF apps,
`com.github.jeromerobert.pdfarranger.desktop` sorts first,
so PDF Arranger won only because its desktop ID starts with a reverse domain name.
The probe in the verification section calls this same function and named PDF Arranger,
which matches what Dolphin opened.

### `InitialPreference=` does not break the tie

`libreoffice-draw.desktop` sets `InitialPreference=5`
and still ranked after PDF Arranger.
A search of the KService 6.32.0 `src` folder for `InitialPreference` finds no match,
and the `KService` class has no `initialPreference()` method to call,
so that key does not take part in this order.

### Not traced

Why GIO named `firefox.desktop` was not traced:
GIO does not read KService's database and keeps its own order.

## Verification

### Versions

- `kservice 6.32.0-1.1`,
  upstream tag `v6.32.0`,
  commit `db76d6a61922c2d2b6977615f7c148c17df53bac`.
- `plasma-desktop 6.8.3-1.1`,
  `dolphin 26.08.3-1.1`,
  `kio 6.32.0-1.1`.
- `pdfarranger 1.14.0-1`,
  `helium-browser-bin 0.22.5.1-1`;
  Okular not installed.

### Harness

The program prints KService's ranked apps for a type;
its first line is what `KApplicationTrader::preferredService` returns.

```cpp
// offers.cpp
#include <KApplicationTrader>
#include <QCoreApplication>
#include <cstdio>
int main(int argc, char **argv) {
  QCoreApplication app(argc, argv);
  const auto offers = KApplicationTrader::queryByMimeType(QString::fromLocal8Bit(argv[1]));
  for (const auto &service : offers) {
    std::printf("%s\n", qPrintable(service->storageId()));
  }
  return 0;
}
```

```sh
# Build and run against the real configuration
g++ -std=c++20 -fPIC offers.cpp -o offers \
  $(pkg-config --cflags --libs Qt6Core) \
  -I/usr/include/KF6/KService -I/usr/include/KF6/KCoreAddons \
  -lKF6Service -lKF6CoreAddons
./offers application/pdf

# Reproduce the no-default state without touching the real configuration:
# an empty config folder, and a separate cache so KService builds a separate database
mkdir --parents fixture-config fixture-cache
XDG_CONFIG_HOME="$PWD/fixture-config" XDG_CACHE_HOME="$PWD/fixture-cache" ./offers application/pdf
```

A second program printing only `KApplicationTrader::preferredService(argv[1])->storageId()`
gave the first line of each listing in every state recorded here.
A third printed the winning entry's `entryPath()` and `exec()` after the workaround:

```text
helium.desktop
/home/user/.local/share/applications/helium.desktop
/usr/bin/node /home/user/.local/lib/helium/launcher.ts %U
```

`kmimetypefinder /usr/share/doc/speexdsp/manual.pdf` printed `application/pdf`,
so a real PDF on disk resolves to the type the default now covers.

### Types that open the intended app

- `text/html` printed `monochromatic.browser-selector.desktop`,
  the app its `[Default Applications]` line names.
  This was the probe's control:
  it shows the probe reads the user's defaults.
- `application/pdf` after the workaround printed `helium.desktop` first:

  ```text
  helium.desktop
  com.github.jeromerobert.pdfarranger.desktop
  euro-office-euro-office.desktop
  firefox-developer-edition.desktop
  firefox.desktop
  gimp.desktop
  krita_pdf.desktop
  libreoffice-draw.desktop
  org.inkscape.Inkscape.desktop
  ```

### Types that fall back to the alphabetical order

- `application/pdf` with no user default,
  before the workaround on the real configuration,
  printed `com.github.jeromerobert.pdfarranger.desktop` as the preferred app.
- The same type under the empty fixture configuration printed:

  ```text
  com.github.jeromerobert.pdfarranger.desktop
  euro-office-euro-office.desktop
  firefox-developer-edition.desktop
  firefox.desktop
  gimp.desktop
  helium.desktop
  krita_pdf.desktop
  libreoffice-draw.desktop
  org.inkscape.Inkscape.desktop
  ```

## Verified workarounds

### Set a user default with `gio mime`

```sh
gio mime application/pdf helium.desktop
```

The command added `application/pdf=helium.desktop`
to both `[Added Associations]` and `[Default Applications]` in `~/.config/mimeapps.list`.
KService's next lookup returned `helium.desktop` without a manual `kbuildsycoca6` run.
`package/browser-selector/desktop-app/mise.toml` uses the same command for the types its picker declares,
after KDE opened Calibre for an `.html` file with no default set.

The desktop ID `helium.desktop` resolves to the user's own `~/.local/share/applications/helium.desktop`,
which shadows the packaged entry and starts Helium through `~/.local/lib/helium/launcher.ts`
(see [Helium window freezes](helium-window-freezes.md)).

Tradeoffs:

- The setting is per user;
  a fresh home directory falls back to the alphabetical order again.
- Other types whose only default names an uninstalled app keep falling back;
  this fixes PDFs alone.
- If `helium.desktop` disappears,
  KService skips the line and the alphabetical order returns without any message.
- An app that Dolphin already has open may keep its old answer until KService notices the change.
  The owner's double-click opened Helium,
  but whether that Dolphin window was opened before or after the change was not recorded.

## What does not work

- Reading `gio mime` to predict Dolphin:
  it named `firefox.desktop` while Dolphin opened PDF Arranger.
- Raising an app with `InitialPreference=` in its desktop file:
  KService 6.32.0 does not read that key.
- `xdg-mime query default` from an agent shell in this repository:
  it failed with `/home/user/Monochromatic/.cache/search-shadow-bin/grep: Permission denied`
  and printed no default,
  so its output says nothing about the desktop.

## Upstream filing decision

Nothing to file.

- `.out-of-scope/` has no entry for KService,
  KDE,
  Plasma or MIME defaults.
- Is it upstream's fault?
  No defect was found.
  KService skips an uninstalled app and breaks ties by desktop ID on purpose,
  as the comment in `kserviceoffer.cpp` says.
  Plasma names Okular as its PDF default,
  and the distribution lets that default exist without Okular installed;
  that is a packaging choice,
  not a KService bug.
- Can upstream fix it,
  do they support the case,
  would they welcome it,
  will they fix it,
  has a fix been prototyped?
  Not reached:
  with no defect,
  there is no change to propose.
- No duplicate search ran,
  because there is no report to make.

[kmimeassociations-unknown]: https://github.com/KDE/kservice/blob/db76d6a61922c2d2b6977615f7c148c17df53bac/src/sycoca/kmimeassociations.cpp#L118-L127
[kbuildservicefactory-preference]: https://github.com/KDE/kservice/blob/db76d6a61922c2d2b6977615f7c148c17df53bac/src/sycoca/kbuildservicefactory.cpp#L233
[kbuildservicefactory-sort]: https://github.com/KDE/kservice/blob/db76d6a61922c2d2b6977615f7c148c17df53bac/src/sycoca/kbuildservicefactory.cpp#L320
[kserviceoffer-order]: https://github.com/KDE/kservice/blob/db76d6a61922c2d2b6977615f7c148c17df53bac/src/services/kserviceoffer.cpp#L59-L76
[kapplicationtrader-preferred]: https://github.com/KDE/kservice/blob/db76d6a61922c2d2b6977615f7c148c17df53bac/src/services/kapplicationtrader.cpp#L87-L94
