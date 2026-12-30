# Owner answers of 2026-12-29 on version 152, the part that runs as root and the system log

This page was **written by Claude**.
The questions were asked in the conversation and on the page of open questions,
and the owner answered in the conversation on 2026-12-29 shortly after 20:00 (-05:00).

## Release and install Git wrapper 0.6.1-alpha.152, and update the part that runs as root

Asked:

```text
1. May I release and install version 152?
2. May I update the root part in the same go, with one touch of your key?
```

Answer:
"yes and yes".

The release starts from the newest commit of `main` whose whole run was green at that moment,
from 2026-12-29 19:28.
The part that runs as root goes from 0.6.1-alpha.149 to the same version.

## The system log waits for its folder at boot

The one touch had a small addition prepared that the two questions did not name:
a file under `/etc/systemd/system/systemd-journal-flush.service.d/`
that lets the system log write to `/var/log` only after ZFS has mounted it.
The owner was told that it would be asked about separately,
and answered at once:
"And yes to the small system-log addition too."

Why it is needed and how it was tried:
[the system journal stores nothing after an unclean shutdown](../troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md).
It takes effect at the next boot.

## Four small points in the question tool, the same evening at 20:07

Each answer is quoted as chosen;
the owner added no words.

- When the security key may blink:
  `When it is installed (Recommended)`.
- The leftovers `limit` and `.local/` in the main folder:
  `Delete both (Recommended)`.
  Done at 20:07;
  `.local/` held one file of 36 bytes,
  `state/gh/device-id`.
- Two archives of 2026-12-09 in `.cache/`,
  together about 1.9 GB,
  with the scripts,
  notes,
  reports and logs of the sessions that split the Git program:
  `Delete both (Recommended)`.
  The option said that they cannot be brought back
  and that not every file in them was checked for something kept nowhere else.
  Done at 20:07.
- The three videos in the README of `wfwc`:
  `Film again (Recommended)`,
  with PowerShell 7.
  The option said that the new videos are uploaded publicly to GitHub as a comment on issue 7260,
  that a throwaway Windows Server machine runs for the filming,
  and that the owner's computer is never filmed.
