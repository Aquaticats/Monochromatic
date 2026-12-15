# OpenSnitch timed out during the first chromapm update

At 2026-12-14T13:49:31Z,
the new installer timed out while fetching the GitHub release list.
The project and account commands refused to write their locks.
The log at `/var/log/opensnitchd.log` recorded a denial for the exact program path.
The source was the signed GNU x86-64 archive from
[the 0.3.0-alpha.2 release](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.2).
The extracted binary's SHA-256 was `f22f1170a98ce2eac8138c46c8483965d81cb6f2eb6078fadf608bcb35ab6952`.

At 13:52:03Z OpenSnitch reloaded `/etc/opensnitchd/rules/allow-chromapm-alpha-2-verified-bootstrap-https.json`.
The allowance matches the case-sensitive path of that extracted copy and destination port 443.
It has no precedence over a deny.
The checksum identifies the file checked at setup time.
The firewall itself matches the path and port.

The signed binary ran again from the same path.
Both updates completed at 13:52:26Z and both frozen offline lock checks passed.
All 18 project archive entries for the five clients and the two account Git entries matched the downloads.

Keep the rule copy,
commands and undo instructions in `~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.

## Withdrawal at 2026-12-14T15:40:18+00:00

After both frozen installs,
the temporary rule matched its saved copy byte for byte.
The two release bootstrap allowances and nine rules for absent scratch programs were removed.
The existing checkout rule now names `chromapm` at the build and launcher paths.
The existing installed-tool rule already covered the active directories.
Its description now names the current installer.
OpenSnitch remained active.

The private `rule-review` directory holds the original files,
hashes and modes.
A future bootstrap at a different path needs its own review.
