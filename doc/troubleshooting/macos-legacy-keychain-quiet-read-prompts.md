# macOS 26.7.5 Security.framework: a quiet legacy Keychain read opens the Keychain password dialog

## Symptom

At start,
after an update whose ad-hoc signature differs from the one that made the item,
Music Player shows SecurityAgent's dialog:

> Music Player wants to use your confidential information stored in "dev.monochromatic.music-player" in your keychain.

On macOS 26.7.5 (Tahoe) and the Sequoia runner,
a quiet `SecItemCopyMatching` with `kSecUseAuthenticationUI = kSecUseAuthenticationUIFail`
against an item created by another ad-hoc signature still showed the dialog.
Dismissing it returned `-128` (`errSecUserCanceled`);
the pre-mend app repeated the dialog,
eight to eleven times in the trial launches,
because several startup paths asked the keystore.

## Root cause

`kSecUseAuthenticationUIFail` is translated for the data-protection path:
[SecItem.m](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/sec/Security/SecItem.m#L1545-L1550)
sets `kLAOptionNotInteractive` on an `LAContext`.

On macOS the same lookup can target the legacy file-based keychain:
[SecItem.cpp](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/SecItem.cpp#L4982-L4991)
calls `SecItemCopyMatching_osx`.
That path builds its parameters in `_CreateSecItemParamsFromDictionary`
(`SecItem.cpp:2963`),
which never reads `kSecUseAuthenticationUI`,
and reads data through
[SecItemSearchCopyNext and SecItemCopyMatching_osx](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/SecItem.cpp#L5201-L5206)
into
[SecKeychainItemCopyContent](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/Item.cpp#L1818-L1820),
where the credentials are `globals().itemCredentials()`.
`Globals` starts with
[mUI(true)](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/Globals.cpp#L41-L42)
and `itemCredentials()` returns `promptCred()` while `mUI` is true
(`Globals.cpp:66-69`).
`promptCred()` carries
[CSSM_SAMPLE_TYPE_KEYCHAIN_PROMPT](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_cdsa_client/lib/aclclient.cpp#L150-L152),
and
[authorizesUI](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_cdsa_utilities/lib/cssmcred.cpp#L72-L77)
treats that sample as permission to show the dialog.
Only the process-global
[SecKeychainSetUserInteractionAllowed](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/SecKeychain.cpp#L867-L882)
changes `mUI` (also used by
[StorageManager.cpp](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/StorageManager.cpp#L2306-L2313)).

The old reading in `doc/planning/music-player-peak-cache-privacy-design.md`
said the query refused authentication UI and was "not measured on macOS".
The probe below disproved it for the legacy keychain.

The app now holds the process-global switch around each quiet call and restores it on drop.
The one automatic system ask that `doc/planning/music-player-peak-cache-privacy-design.md` keeps
("the player lets the system ask the person once",
and "a dismissed prompt forbids another automatic ask for the rest of the launch")
still calls the normal read with UI allowed;
the Unlock button does too.
A read refused with `errSecAuthFailed` (`-25293`) while quiet is treated as an unreadable item
(`Lost`),
not `NeedsYou`,
so the private cache rolls to a new generation and the levels are measured silently;
no automatic ask follows from that answer.
In the trial logs after the mend on the unwritable folder,
both quiet reads returned `-25293` (`errSecAuthFailed`),
the listing fallback logged `opened=New`,
and no SecurityAgent prompt appeared at that start.
Sealing updates the item with the same quiet guard;
a failed seal is logged and tried again at the next occasion.
The legacy delete guard would return `errSecInvalidOwnerEdit` (`-25244`) when the caller's app name
differs from the stored one
([SecItem.cpp:2283-2288](https://github.com/apple-oss-distributions/Security/blob/db15acbe6a7f257a859ad9a3bb86097bfe0679d9/OSX/libsecurity_keychain/lib/SecItem.cpp#L2283-L2288)),
so the mend keeps quiet `SecItemUpdate` alone and has no delete-and-add fallback.

## Verification

The temporary trial workflow ran its last run as `51956959718` before deletion.
macOS 26.7.5 (Tahoe) and the Sequoia runner,
Apple Security source tag `Security-61901.0.87.0.1` commit
`db15acbe6a7f257a859ad9a3bb86097bfe0679d9`.

A Swift/Rust FFI probe split into two ad-hoc signed app bundles `Probe.app`
in separate folders made one generic-password item as `probe_a`,
then `probe_b` tried these modes while the harness watched for frontmost `SecurityAgent`:

- `make`:
  `SecItemAdd` returned `0`,
  no prompt.
- `read-uifail`:
  `SecItemCopyMatching` with `kSecUseAuthenticationUIFail` showed one prompt and returned `-128` after Escape.
- `read-legacyoff`:
  `SecKeychainSetUserInteractionAllowed(0)` around the same query showed no prompt and returned `-25293` (`errSecAuthFailed`).
- `read-legacyoff-only`:
  same without `kSecUseAuthenticationUIFail`,
  no prompt,
  `-25293`.
- `update-quiet`:
  `SecItemUpdate` under the legacy switch showed no prompt and returned `0`.
- `delete-quiet`:
  `SecItemDelete` under the legacy switch showed no prompt and returned `-25244` (`errSecInvalidOwnerEdit`) while the two bundles had different app names;
  the same-name rerun did not build its probe,
  so quiet deletion by a matching-name caller is not proven in this record.

The app trial used release 0.1.21 first,
then the pre-mend branch build (`7da3e0d16ec`) and the mended build,
with a writable folder whose cache held levels and an unwritable folder:

- Old 0.1.21 opened both folders with no prompt.
- Pre-mend branch on the writable folder showed eight prompts on both systems.
- Mended branch on the writable folder showed no prompt and its log named no Keychain read (`w_green_cached`);
  the first green run on Tahoe saw one lingering `SecurityAgent` window from the red launch (`pid` unchanged),
  and the Sequoia run saw none.
- Mended branch on the unwritable folder showed no prompt,
  logged quiet reads returning `-25293`,
  measured the four tracks again,
  and sealed the new item with `sealed_ok=true`.
- Pre-mend branch on the unwritable folder showed no prompt in this trial;
  the dialog before the mend on that folder kind is therefore not reproduced here.

## Verified workarounds

- Hold `SecKeychainSetUserInteractionAllowed(0)` around every quiet Keychain call and restore the previous value in a guard,
  serialized by a mutex because the flag is process-wide.
  Tradeoff:
  a dialog cannot appear from that process during the quiet call;
  a signature mismatch becomes `errSecAuthFailed` (`Lost`) and the new generation measures the levels again,
  while the old private cache files stay;
  notification dedupe history keyed by the old secret also resets once.
- Keep the design's one automatic ask and the Unlock button reading with UI allowed.
  Tradeoff:
  a locked keyring or a keychain that still answers `NeedsYou` may show its system dialog once per launch,
  as the design allows;
  a signature change answers `Lost`,
  so it does not trigger that ask.
- Seal with quiet `SecItemUpdate` when the item already exists.
  Tradeoff:
  a failed seal leaves the item as it was and is logged;
  the next occasion tries again.

## What does not work

- `kSecUseAuthenticationUI = kSecUseAuthenticationUIFail` alone on the legacy macOS keychain item:
  the probe showed `SecurityAgent` and returned `-128` after dismiss.
- `kSecUseAuthenticationUIFail` plus `SecKeychainSetUserInteractionAllowed(0)` on a read:
  no dialog,
  but it does not make the item readable (`-25293`);
  the item is not opened by the quiet path.
- `SecItemDelete` from another app name:
  returns `-25244` without a prompt;
  it was removed from the mend because quiet `SecItemUpdate` already works on an item of another signature.

## Upstream filing decision

No upstream issue or comment was filed.
For the six-constraint check:
the behavior is an architectural restriction of the legacy file-based keychain shim (constraints 1 and 2),
the data-protection keychain is Apple's documented path for this use case (constraint 3),
we did not complete a contribution-policy or maintainer-movement search (constraints 4 and 5),
and the minimal workaround was prototyped and verified only in this repository's app boundary (constraint 6).
Because constraints 4 and 5 were not checked,
the decision is not to file;
the local workaround above is the durable record.
