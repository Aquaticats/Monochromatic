# Helium 0.23.3.1 reports ERR_ACCESS_DENIED on a saved agent HTML comparison

## Symptom (2026-12-18T18:38:33-05:00)

The owner saw "Access to the file was denied in Helium" and `ERR_ACCESS_DENIED`
when opening the local Music Player comparison.
The URL named an existing file at `~/temp/agent/deck-heading-implementation-20261218/keep/installed-headings.html`.
Its mode was `0600` and the opening account owned it.
A separate test browser had rendered the page in both color schemes.
That test did not exercise Helium's confinement.

## Root cause

The application launcher and the browser each opened the same file.
The kernel logged two denials in `/var/log/audit/audit.log`.
The relevant fields of the records were as follows.

```text
# /var/log/audit/audit.log, events 16832278 and 16832305
apparmor="DENIED" operation="open" class="file" profile="kstart" comm="kstart" requested_mask="r" denied_mask="r"
apparmor="DENIED" operation="open" class="file" profile="helium" comm="ThreadPoolForeg" requested_mask="r" denied_mask="r"
```

The browser's existing grant covered the owner's synced files.
It did not cover this private run directory.

```apparmor
# /etc/apparmor.d/local/helium:10-11
# Dolphin supplies original file URLs for dragged files in the owner-approved synced tree.
owner @{HOME}/Plain/{,**} r,
```

The local policy for each application is read by its parent.

```apparmor
# /etc/apparmor.d/helium:46
  include if exists <local/helium>
```

```apparmor
# /etc/apparmor.d/kstart:28
  include if exists <local/kstart>
```

## Verified workaround (2026-12-18T18:42:07-05:00)

The owner said "Change my apparmor rules permanently."
Codex appended the following rule to both local files on the workstation.

```apparmor
# /etc/apparmor.d/local/helium:22 and /etc/apparmor.d/local/kstart:5
owner @{HOME}/temp/agent/*/keep/*.html r,
```

The rule applies to owner-matched HTML files directly under a run's `keep` directory.
The report embeds the images.
Separate images,
other sidecars and nested folders receive no permission from this rule.
The tested report still has mode `0600` in a run directory with mode `0700`.
The rule survives a profile reload.
It does not change the retention time of temporary reports.

Codex parsed and replaced just the two parents with AppArmor 5.0.2.

```sh
# Workstation, per changed profile
for profile in /etc/apparmor.d/helium /etc/apparmor.d/kstart
do
    sudo apparmor_parser --skip-kernel-load --skip-read-cache "$profile"
    sudo apparmor_parser --replace --write-cache --skip-read-cache --show-cache "$profile"
    sudo apparmor_parser --skip-kernel-load --show-cache "$profile"
done
```

Both cache checks reported a hit,
and the loaded profiles still showed `(enforce)`.
For rollback,
remove just the report line and its comment in each local file and reload both parent profiles.
Leave the other grants in place.

## Verification

Codex tested the original page in the running Helium session and used separate disposable controls.
An equivalent file-only check on this workstation uses the following commands.

```sh
# Workstation, as the account that will open the report
umask 077
base=$(mktemp --directory "$HOME/temp/agent/helium-read-$(date +%F).XXXXXXXX")
mkdir --parents "$base/keep"
printf '<!doctype html><title>Agent report</title>\n' > "$base/keep/next-report.html"
printf 'private scratch fixture\n' > "$base/keep/other.log"
printf 'other html\n' > "$base/private.html"
aa-exec --profile helium -- /usr/bin/sha256sum -- "$base/keep/next-report.html"
aa-exec --profile helium -- /usr/bin/sha256sum -- "$base/private.html"
aa-exec --profile helium -- /usr/bin/sha256sum -- "$base/keep/other.log"
printf 'disposable check\n' | aa-exec --profile helium -- /usr/bin/tee --append "$base/keep/next-report.html"
```

- Before the change the exact report read under `aa-exec --profile helium` failed with `Permission denied`.
  The unconfined read succeeded.
- After the change the report and a new `keep/next-report.html` produced the same hashes inside and outside the profile.
- Reading the neighboring log and the HTML outside `keep` still failed.
  An append to the disposable report failed.
  The kernel logged those controls against `helium` as events 16832407,
  16832408 and 16832409.
- Codex launched the original URL with `kstart --application helium --url`.
  KWin observed the title `Music Player · Installed heading comparison - Helium`.
  There was no new denial for that page.
  The owner has not supplied a separate confirmation of the reload.

### Browser check decision (2026-12-18T18:45:07-05:00)

The owner declined a proposed extra launch for every local handoff and chose "Keep the current rule."
Codex left the `AGENTS.md` browser rule unchanged.
The two machine-local read grants remain in effect.

## Repository HTML in Helium 0.23.4.1 at 2026-12-27T04:39:54-05:00

The owner asked for access to every HTML file under `~/Monochromatic`,
then reported “Oh,
I see.
I made a typo.
Helium shows it now.”
Codex checked the installed AppArmor 5.0.2 policy.
No profile changed and no privileged edit was started.

The installed local project list includes `Monochromatic`.
The Chromium abstraction includes the user read rule for that list.

```apparmor
# /etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local:2
@{XDG_PROJECTS_DIR}+="Monochromatic" "IdeaProjects" "xinyanchen-portfolio" "go"
# /etc/apparmor.d/abstractions/app/chromium:59
include <abstractions/user-read-strict>
# /etc/apparmor.d/abstractions/user-read-strict:27
owner @{user_projects_dirs}/{,**} rk,
```

All 185 tracked HTML files at the time belonged to the account.
The command read a byte from each without errors.

```sh
# From the repository root on the workstation
git ls-files -z -- '*.html' |
  xargs --null --no-run-if-empty aa-exec --profile helium -- head --quiet --bytes=1 -- |
  wc --bytes
```

The real Helium executable with a disposable browser profile rendered
[`compare.html`](../planning/agent-wall/compare.html) with the heading “One inbox,
selective notifications” and the first recording.
The separate `aa-exec --profile kstart` read of that page returned `Permission denied`.
That probe only checked the launcher profile.
The owner confirmed the browser already displayed the file.
The check did not cover files owned by other users or links outside the tree.

## What does not work

The launch command returned successfully even on the failing attempt.
A file check outside the application's profile cannot demonstrate the browser can read it.
Broad access to the rest of `~/temp` would expose unrelated work.

## Upstream filing decision

Nothing to file.
The access boundary is local to the machine.

- The recorded refusal came from the installed AppArmor policy.
- A local read rule sufficed without changing a program.
- The same browser opened the original local URL under the revised policy.
- There is no proposed change to Helium,
  KDE or AppArmor for a maintainer to review.
- No upstream decision is needed to maintain these local overrides.
- The tested policy is the complete local correction.
  Upstream sources,
  duplicate searches,
  filing automation and upstream prototypes do not apply to a machine-specific grant.
