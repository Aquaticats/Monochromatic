# Chromium browsers that stay silent on first launch, compared with Helium 0.23.4.1

- **Status:**
  comparison finished on 2026-12-25.
  It is not an adoption vet,
  and nothing was installed or switched.
- **Result:**
  ungoogled-chromium is the only browser checked that meets every requirement.
- **Written by Claude**,
  who also chose the candidates and ran the tests.
  The owner has not accepted or rejected the result.
- **Governing skill:**
  `choosing-technology` at commit `9524be5311b`.
- **Compatibility fingerprint:**
  `d59d3b6d39436c96a36cbd3a701c08a09a47f9f11df5511864a65de5057606e0`
- **Earlier report:**
  none on this subject.

## Requirements

The owner asked on 2026-12-25 for Chromium browsers "that do better and don't have the blanket AI ban",
and added:
"Public builds must be completely OSS.
This means things like VS Code doesn't qualify."

"Do better" is read from [the Helium record](../troubleshooting/helium-asks-google-for-system-registered-extensions-before-consent.md):

- An untouched first launch contacts nobody.
- An extension that a system package registers causes no request.
- The project does not ban AI-assisted reports or changes outright.
- The builds people download are completely open source,
  in their contents and in their license.

## Which browsers meet them

### ungoogled-chromium: meets every requirement

- **First launch:**
  contacted nobody.
- **Registered extension:**
  contacted nobody.
  One of its patches [deletes the call that starts extension update checks][ug-removed].
  Helium uses the same patch and then [puts the call back][helium-back].
- **AI:**
  no rule found in its [contribution guide][ug-contrib],
  support page,
  issue forms or pull request template.
  That is silence,
  not permission.
- **Build:**
  the project aims to [remove all pre-made binaries from the source][ug-pruning].
  Its settings allow the closed Widevine module,
  but neither tested package contains it.

### Cromite: fails on first launch

- **First launch:**
  sent a test lookup for `www.ripe.net` to `doh.opendns.com`.
- **Registered extension:**
  no request for it.
- **AI:**
  no rule found.
  The maintainer wrote that they have ["already put together a tool for AI-assisted semantic rebasing"][uazo-tool].
- **Build:**
  GPL-3.0,
  no closed part found.
- **Age:**
  the [latest release][cromite-release] is based on Chromium 153 from September,
  while stable Chromium is at 159.
  In July the maintainer wrote that [releases were paused][uazo-paused].

### Chromium from the Arch repository: fails on both network requirements

It contacted several Google addresses on first launch and asked Google for the registered extension.
Its AI rules were not checked,
because it had already failed.

### Brave and Brave Origin: fail on the network and the build

- **First launch:**
  both contacted Brave's servers.
  Brave also contacted its usage and advertising addresses.
- **Registered extension:**
  both asked Google for it.
- **AI:**
  [allowed][brave-ai],
  with the contributor responsible for understanding and testing the change.
- **Build:**
  the source is open,
  but Brave's terms give the finished program only a ["personal, non-exclusive license"][brave-terms].
  This is the VS Code situation.

### Not tested, because another requirement already failed

- **Trivalent:**
  its parent project says that ["contributing AI generated code or content of any kind is forbidden"][secureblue].
- **Thorium:**
  its Linux settings [bundle Widevine][thorium-args],
  which is closed.
- **Vivaldi:**
  its [license][vivaldi] forbids reverse engineering.
- **Iridium:**
  its repository was last changed in January 2024.

### Helium 0.23.4.1, for comparison

- **First launch:**
  requested only its own address that cannot exist.
- **Registered extension:**
  asked Google for it.
- **AI:**
  bans AI-written issue and pull request descriptions.

## What switching to ungoogled-chromium would cost

- **Extension updates go straight to Google.**
  The browser has no working Web Store of its own.
  The helper it suggests asks `clients2.google.com` directly,
  [every hour by default][cws-period].
  Helium sends these through its own servers.
  For someone who uses Web Store extensions,
  Helium is the more private of the two in this respect.
- **The convenient package is behind.**
  On 2026-12-25 the CachyOS package was at 159.0.8154.58,
  while stable Chromium had been at 159.0.8154.112 since 2026-12-17.
  The project's own [portable Linux build][ug-release] and the Flathub package were current.
  CachyOS repackages the project's separate Arch build,
  whose newest finished release was 159.0.8154.58.
  Its [159.0.8154.107 build][arch-run] stopped at the checksum check,
  because the recipe [still held the checksum of the 159.0.8154.58 source][arch-checksum].
  No newer build had been started by 2026-12-25.
- **Spellcheck needs a manual download.**

## How it was tested

Each browser started with an empty profile in a `bwrap` sandbox,
in a normal window on a virtual screen,
and kept its own network log.
Nobody clicked anything.
Nothing could be downloaded,
because the sandbox had no way out.

- **Plain:**
  no network,
  once for each browser.
- **Registered extension:**
  a file for the made-up ID `abcdefghijklmnopabcdefghijklmnop` with Google's address,
  in `/usr/share/chromium/extensions` and the matching folders of the other browsers.
  Twice for each browser,
  with the same result.
- **Long:**
  seven minutes on a network that leads nowhere,
  so that the browser believes it is online.
  Once each for Chromium,
  Cromite,
  Helium and both ungoogled-chromium builds.

Helium,
Chromium and Brave asked Google for the registered extension in the same sandbox,
so the test can show the request when it happens.
A first attempt at these runs was thrown away because the sandbox could not place the file.

Versions:

- ungoogled-chromium 159.0.8154.58-1 from CachyOS and 159.0.8154.112-1 from the project.
- Cromite 153.0.8010.37-2,
  Brave and Brave Origin 1.101.67-1 from CachyOS.
- Chromium 159.0.8154.112-1 from Arch.
- Helium 0.23.4.1.

## Limits

- The candidates are the ones Claude knew,
  plus one web search and a search of the installed package repositories.
  Another suitable browser may exist.
- Closed parts were looked for by file name,
  build settings and license text.
  No browser was built from source and compared.
- Cromite's window was not confirmed,
  because it does not open the debugging port the test uses.
  Its network log shows that it ran.
- In the long run this computer still answered name lookups,
  so a browser's lookups could leave the computer.
- Security keys,
  KeePassXC and the owner's extensions were not tried in ungoogled-chromium.
- No scores were calculated:
  only one candidate passed.

[ug-removed]: https://github.com/ungoogled-software/ungoogled-chromium/blob/f14b2da7fafc8546ae2b303fcbb5df360ecb04a3/patches/core/ungoogled-chromium/disable-webstore-urls.patch#L133-L136
[helium-back]: https://github.com/imputnet/helium/blob/e90dedf85ec38c4fdf6baf7374faedf627c8c736/patches/helium/core/reenable-update-checks.patch#L28-L31
[ug-contrib]: https://github.com/ungoogled-software/ungoogled-chromium/blob/f14b2da7fafc8546ae2b303fcbb5df360ecb04a3/docs/contributing.md?plain=1#L36-L45
[ug-pruning]: https://github.com/ungoogled-software/ungoogled-chromium/blob/f14b2da7fafc8546ae2b303fcbb5df360ecb04a3/README.md?plain=1#L40
[ug-release]: https://github.com/ungoogled-software/ungoogled-chromium-portablelinux/releases/tag/159.0.8154.112-1
[arch-run]: https://github.com/ungoogled-software/ungoogled-chromium-archlinux/actions/runs/50159348401
[arch-checksum]: https://github.com/ungoogled-software/ungoogled-chromium-archlinux/blob/d26402703b5eb71fa03902008cceb11b7466b617/PKGBUILD#L120
[uazo-tool]: https://github.com/uazo/cromite/issues/2976#issuecomment-5467511236
[uazo-paused]: https://github.com/uazo/cromite/issues/2976#issuecomment-4954877720
[cromite-release]: https://github.com/uazo/cromite/releases/latest
[brave-ai]: https://github.com/brave/brave-core/blob/ae3cd857c10bb0a07832a335217738b8df912dbd/CONTRIBUTING.md?plain=1#L115-L123
[brave-terms]: https://brave.com/terms-of-use/#:~:text=The%20executable%20code%20version%20of%20the%20Brave%20browser
[secureblue]: https://secureblue.dev/contributing#:~:text=contributing%20AI%20generated%20code%20or%20content%20of%20any%20kind%20is%20forbidden
[thorium-args]: https://github.com/Alex313031/thorium/blob/3d1ebb6677ee6756db32d48297213360cece3e85/args.gn#L43-L44
[vivaldi]: https://vivaldi.com/privacy/vivaldi-end-user-license-agreement/
[cws-period]: https://github.com/NeverDecaf/chromium-web-store/blob/207fded21203b686896d8ab1b6d1ce818770a0fa/src/scripts/util.js#L5-L9
