# Git doctor counted an unmount receipt as the answer to a mount

## Symptom

At 2026-12-13T00:16:02+00:00,
Codex reproduced a false pass in Git `0.6.1-alpha.85` on an encrypted OpenZFS guest.
This report is unapproved.
The command `git monochromatic-git-policy-cli doctor` reported 28 answered requests
under `zfs: unresolved-requests:` even with an unmount receipt for one of the mounts.
Codex supplied that disagreement in a private mount namespace.
No spontaneous nonce reuse was observed.

## Root cause

The reader selected a receipt by dataset ID,
then kept only its nonce and boot ID.
It also discarded the operation from the request.
The check could therefore accept either direction when the IDs matched.
The command waiting for a mount used `standing_of`,
which also checks the operation.
The discrepancy could mislead someone investigating a timeout.
The check has no authority to mount or remove a folder.

## Verification

Codex compared the installed result with copies visible only inside a private mount namespace.
The original receipt passed.
A changed nonce produced a finding for the affected clone.
An unmount receipt under the original nonce passed.
Restoring the original view passed again.
The guest's original file stayed byte for byte intact.

The test at `008a21e7c7` wrote a valid unmount receipt through the real store.
It passed the unmount check and failed because the mount check also passed.
The change at `6372586060` kept both typed values and used the waiting command's comparison.
All 538 selected checks passed,
including both operations under the same nonce.
Codex then checked the worker build at `6c93b8ad41` by digest in the guest.
The same private view now produced a finding that named both operations.
The original 28 requests passed again after restoring the mount view.
In a separate mount namespace at 2026-12-13T00:33:33+00:00,
Codex also removed a private copy of one receipt,
substituted a foreign boot,
replaced success with a well formed refusal and limited another copy to its owner.
Absence and the foreign boot each left one unanswered.
The refusal answered its request.
A file the account could not read made the result unknown.
All 28 ordinary receipts passed again and the mounted checkout kept its original receipt.
The mixed versions and full waits are in the [integration record][checks].

## Verified workarounds

With the affected release,
compare the operation in the local desired state with the operation in the current boot's receipt.
This requires access to the dataset and its receipt.
Check the dataset ID,
nonce,
outcome and mounted state before acting.
A refusal can match a request without having carried it out.

## What does not work

A matching nonce and boot ID alone gave the false pass in this control.
A finding also leaves the command's exit status at zero.
Inspect the check's text.

[checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md
