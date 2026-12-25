# nitropy 0.15.1 crashes and libfido2 1.17.0 drops to U2F when a Nitrokey FIDO2 has firmware 2.2.0

## Symptom

Every `nitropy fido2` command that opens the key ends with this error:

```text
ValueError('Non-canonical CBOR from Authenticator.
```

Programs built on `libfido2` print no error.
They treat the key as an older U2F key,
which `fido2-token -I` shows as `nocbor`:

```text
caps: 0x01 (wink, nocbor, msg)
```

## Root cause

A FIDO2 key answers the "get info" request with a map in CBOR,
a binary format.
FIDO2 requires the map's text keys sorted by length first.

Firmware 2.2.0 [writes the longer key before the shorter one][fw-old]:

```c
// nitrokey-fido2-firmware 2.2.0, fido2/ctap.c lines 203 and 210
ret = cbor_encode_text_stringz(&options, "credentialMgmtPreview");
ret = cbor_encode_text_string(&options, "clientPin", 9);
```

[Firmware 2.4.1 has them the other way round][fw-new],
as does 2.4.0,
whose [release note][release] reads "Add FIDO2 fields order correction".

Two readers reject the wrong order:

- `libfido2` [checks the order][libfido-check] in `ctap_check_cbor` (`src/cbor.c`),
  and on failure [falls back to U2F][libfido-fallback] in `src/dev.c`:

  ```c
  // libfido2 src/dev.c
  fido_log_debug("%s: falling back to u2f", __func__);
  fido_dev_force_u2f(dev);
  ```

- `python-fido2` 2.3.0 [compares the reply with its own encoding][pyfido] and raises `ValueError`.
  `nitropy` [catches only `CtapError` there][client]:

  ```python
  # pynitrokey/fido2/client.py
  try:
      self.ctap2: Optional[Ctap2] = Ctap2(self.dev)
  except CtapError:
      self.ctap2 = None
  ```

`nitropy fido2 update` [opens the key before it does anything else][update],
so the command that would install the corrected firmware stops at the same place.
This is read from the source:
the update command itself was not run.

## Verification

Observed on 2026-12-25 with one Nitrokey FIDO2,
`libfido2` 1.17.0-2.1,
`pynitrokey` 0.15.1 and `python-fido2` 2.3.0.

```bash
# prints the reply and the reason it was rejected
FIDO_DEBUG=1 fido2-token -I -d /dev/hidraw10
uvx --from pynitrokey==0.15.1 nitropy fido2 version
```

With firmware 2.2.0:

- `fido2-token -L` works.
- `fido2-token -I` reports `nocbor`.
- `nitropy fido2 version` and `nitropy fido2 list` exit with the `ValueError`.

With firmware 2.4.0,
the same key and the same programs:

- `fido2-token -I` reports `cbor` and lists `FIDO_2_0`.
- `nitropy fido2 version` prints `2.4.0 locked`.
- `nitropy fido2 list` lists the key.

## Verified workarounds

### Update the firmware in Firefox

[update.nitrokey.com](https://update.nitrokey.com/) installed 2.4.0 on this key from Firefox ESR 153.9 on Linux.
Its [compatibility list][web-readme] says Chrome and Chromium do not work on Linux.

Tradeoffs:

- Nitrokey's guide says [data is retained][docs],
  and also says to have another way to log in.
  After this update the key still reported that a PIN is set.
  Saved logins were not checked one by one.
- The guide says that disconnecting the key during the update will likely make it useless.
- The key cannot be used for logins until an update finishes.

Quit other programs that hold the key open,
reload the page,
check that it shows the current version,
then stay in that window until it reports success.

### Switch off the order check in nitropy

This change let `nitropy fido2 version` and `nitropy fido2 list` read the key on firmware 2.2.0:

```diff
--- a/pynitrokey/fido2/client.py
+++ b/pynitrokey/fido2/client.py
@@ -96,7 +96,7 @@ class NKFido2Client:
         try:
-            self.ctap2: Optional[Ctap2] = Ctap2(self.dev)
+            self.ctap2: Optional[Ctap2] = Ctap2(self.dev, strict_cbor=False)
         except CtapError:
             self.ctap2 = None
```

Tradeoffs:
it also accepts other badly ordered replies,
`pynitrokey/cli/fido2.py` opens keys in places this change does not reach,
and flashing firmware with it was not tried.

## What does not work

### Leaving the Firefox window right after starting the web update

The first attempt ended with "Update process failed" and gave the device state as "not available".
The owner had switched to another window.

Firefox [refuses a security key request][ff-refuse]
unless [the page is the visible tab of the focused window][ff-active].
Before it writes anything,
the updater [gives up after a few refusals in a row][web-retry]
and [reports the key as not available][web-unavailable].
Linux showed no USB disconnect,
and the key still answered as 2.2.0,
so nothing had been written.
The second attempt,
with the window left in front,
succeeded.
Between the attempts the key was also replugged,
and the owner had been asked to quit Helium,
which had held the key open,
so the window switch is the cause the source supports,
not one isolated by a test.

Once the updater is writing,
it retries without a limit,
so a lost focus then pauses it.

### Expecting the Nitrokey App to show the key afterwards

That app does not support this model:
see [the page on the Nitrokey App][app-page].

## Upstream filing decision

Do not file.
No exemption in `.out-of-scope/` covers these tools.

[Issue 73 in the firmware repository][issue] already reports the same bytes and the same `nitropy` crash,
and was open with no comments on 2026-12-25.
A new issue would be a duplicate.
Searches of `Nitrokey/pynitrokey` for "canonical",
"CBOR" and "strict_cbor" found no other report,
and no open pull request there names this crash.

1.  **Upstream's fault:**
    yes for the firmware,
    which already has the correction,
    and yes for `nitropy`,
    which cannot open the keys its update command is for.
2.  **Can upstream fix it:**
    yes,
    in `pynitrokey/fido2/client.py`.
3.  **Supported use:**
    yes,
    the `pynitrokey` readme names the Nitrokey FIDO2 first.
4.  **Contributions welcome:**
    no ban was found.
    A word search of the `pynitrokey` checkout for AI and vouching terms found nothing,
    and the firmware readme says contributors are welcome.
5.  **Likely to be fixed:**
    no sign against it.
6.  **Prototype:**
    partial.
    Reading the key works,
    updating it was not tried.

The comment is not ready to post.
The one key that showed the fault now has firmware 2.4.0,
so neither the crash nor the change can be run again here.
A key still on 2.2.0 would clear that.
Posting puts a person's account in front of maintainers,
who can judge an agent-written comment as low effort,
so posting stays the poster's decision.

Draft comment,
do not file as-is:

```markdown
Firmware 2.4.0 corrects the order: `clientPin` now comes before `credentialMgmtPreview` in `fido2/ctap.c`.

Keys still on 2.2.0 cannot get there with `nitropy` 0.15.1. `nitropy fido2 update` calls `find()` first, which raises the same `ValueError`, because `client.py` catches only `CtapError` around `Ctap2(self.dev)`.

Passing `strict_cbor=False` there let `nitropy fido2 version` and `nitropy fido2 list` read a key on 2.2.0. I did not try flashing with that change. The web updater in Firefox did install 2.4.0 on the same key.

This comment was written with AI assistance.
```

[fw-old]: https://github.com/Nitrokey/nitrokey-fido2-firmware/blob/5a6a5921e954377511e7ec645f748806fed4d6c4/fido2/ctap.c#L203-L210
[fw-new]: https://github.com/Nitrokey/nitrokey-fido2-firmware/blob/407553fea5f0e613c7d255dec8c6cf2b146936ef/fido2/ctap.c#L203-L210
[release]: https://github.com/Nitrokey/nitrokey-fido2-firmware/releases/tag/2.4.0.nitrokey
[libfido-check]: https://github.com/Yubico/libfido2/blob/b974e7cf2ee7392134cc12c08b76a068cf250dd8/src/cbor.c#L48-L59
[libfido-fallback]: https://github.com/Yubico/libfido2/blob/b974e7cf2ee7392134cc12c08b76a068cf250dd8/src/dev.c#L201-L208
[pyfido]: https://github.com/Yubico/python-fido2/blob/1559aa8d02c20f591e0c0f56cac62a4c0ec55cc3/fido2/ctap2/base.py#L290-L296
[client]: https://github.com/Nitrokey/pynitrokey/blob/3ff6136cde98261f01150f63b814b760a9111259/pynitrokey/fido2/client.py#L98-L101
[update]: https://github.com/Nitrokey/pynitrokey/blob/3ff6136cde98261f01150f63b814b760a9111259/pynitrokey/cli/update.py#L59-L86
[docs]: https://docs.nitrokey.com/nitrokeys/fido2/firmware-update#:~:text=User%20Data%20is%20retained%20during%20firmware%20update.
[web-readme]: https://github.com/Nitrokey/nitrokey-webupdate/blob/7415b7d3332714ca4350c392ca394218ab917a27/README.md?plain=1#L8-L14
[web-retry]: https://github.com/Nitrokey/nitrokey-webupdate/blob/7415b7d3332714ca4350c392ca394218ab917a27/js/main.js#L108-L140
[web-unavailable]: https://github.com/Nitrokey/nitrokey-webupdate/blob/7415b7d3332714ca4350c392ca394218ab917a27/js/main.js#L390-L398
[ff-active]: https://github.com/mozilla-firefox/firefox/blob/b92deba4d463cca482982b33778c684097053484/dom/credentialmanagement/CredentialsContainer.cpp#L31-L42
[ff-refuse]: https://github.com/mozilla-firefox/firefox/blob/b92deba4d463cca482982b33778c684097053484/dom/credentialmanagement/CredentialsContainer.cpp#L157-L165
[issue]: https://github.com/Nitrokey/nitrokey-fido2-firmware/issues/73
[app-page]: nitrokey-app-says-not-connected-for-a-nitrokey-fido2.md
