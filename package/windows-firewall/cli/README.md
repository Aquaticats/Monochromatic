# wfwc

Manage Windows Firewall rules, and keep whole directories firewalled.

There is no built-in way to say *"everything in this folder is blocked from the
network, now and forever."* `netsh` and `New-NetFirewallRule` work one rule per
executable, so keeping a directory firewalled means re-running them by hand every
time an installer, updater, or game patcher drops a new `.exe`.

`wfwc` is a CLI for firewall rules plus a Windows Service that continuously
reconciles watched directories against them: an executable appears, it gets its
rules; it disappears, they go away.

## Quick start

```powershell
wfwc doctor                      # check this machine, and print what to do next
wfwc rule list --all             # every rule, including ones wfwc did not create

# Firewall a directory and everything that ever appears in it.
wfwc watch add "C:\Games\SomeGame" --direction out --action block

# Nesting is supported and expected: the deeper watch wins.
wfwc watch add "C:\Program Files"       --direction out --action allow
wfwc watch add "C:\Program Files\Adobe" --direction out --action block

wfwc watch list --tree           # see the nesting and each watch's policy
wfwc explain "C:\Program Files\Adobe\reader.exe"   # who owns this, and why
```

Mutating commands need Administrator. They **re-run themselves under `sudo`**
rather than refusing, announcing it each time — so you can work from a normal
shell. Reads never need elevation.

**`wfwc doctor` is the command to run when you do not know what to do.** It
inspects the machine and prints the remaining steps in dependency order. The rest
of this section is what it would have told you.

## Setting up on a new machine

### 0. Build

Needs a Rust MSVC toolchain, Visual Studio (for the linker), and
`cargo install cargo-nextest --locked`.

```powershell
mise run verify                  # clippy -D warnings, nextest, doctests, release build
```

### 1. Deploy wfwc

```powershell
.\target\release\wfwc.exe setup
```

Copies both binaries to `C:\Program Files\wfwc` and adds it to the machine
`PATH`. Idempotent, and it elevates itself. **Open a new terminal afterwards** —
existing ones keep the environment they started with.

`--prefix <dir>` chooses somewhere else; `--no-path` skips the PATH change.

Why not just run it from the build directory: a LocalSystem service whose binary
sits under `C:\Users` is a privilege-escalation path — anyone who can rewrite the
exe gets SYSTEM on the next restart. `service install` refuses such a path
outright, with no override flag, and `setup` refuses such a `--prefix`.

The previous `PATH` is saved to `%ProgramData%\wfwc\path-backup.txt` before any
change, and the value's registry type is preserved rather than assumed — writing
`REG_EXPAND_SZ` back as `REG_SZ` would stop `%SystemRoot%` expanding for every
other entry on the machine.

Everything below assumes `wfwc` now resolves on `PATH`.

### 2. Allowlist what must keep working — *before* denying anything

Order matters here more than anywhere else in this document. Each step assumes
the one before it.

```powershell
wfwc policy bootstrap            # DHCP, DNS, time — see the DoH note below
wfwc watch add "<dir>" --direction out --action allow   # ...and your own tools
```

Allow rules do nothing yet — outbound still defaults to Allow. That is expected;
you are building the allowlist before it becomes load-bearing.

**Allowlist the terminal or tooling you intend to fix things with.** If the only
way to reach the network is a program you forgot to allow, you get to discover
that with no network.

### 3. Install the service

```powershell
wfwc service install
wfwc service start
```

Not optional once you are going default-deny. Version-managed tools (mise, scoop,
nvm) move their executables on every update, and a rule naming the old path stops
matching. With the service that self-corrects in seconds; without it the program
loses network access until someone runs `wfwc watch sync` by hand — quite possibly
the person who just lost the network.

### 4. Flip the default

```powershell
wfwc policy set-default --direction out --action block
```

Refuses unless steps 2 and 3 are done, records the previous defaults first, and
asks you to type a confirmation phrase. Have console access when you do this.

### 5. Check

```powershell
wfwc doctor
```

## Three traps worth knowing before step 4

**DNS-over-HTTPS.** If Windows has DoH enabled — it is automatic for Cloudflare,
Google, and Quad9 addresses — name resolution runs over **TCP 443**, and
Windows' own `Core Networking - DNS (UDP-Out)` rule covers **UDP 53 only**. Going
default-deny therefore kills DNS while looking like a server fault, and once DNS
is down everything else is harder to diagnose. `wfwc policy bootstrap` fixes this
because its rules are service-scoped rather than port-scoped. Check with
`Get-DnsClientDohServerAddress`.

**Store/MSIX apps bypass your allowlist.** A stock Windows 11 ships dozens of
enabled outbound allow rules scoped to *app packages* rather than program paths —
Store Experience Host, Xbox Game UI, vendor utilities, and PowerShell 7 itself if
installed from the Store. They predate your flip and survive it. `wfwc doctor`
counts them; `wfwc rule list --all` shows them. wfwc never modifies them.

**Junctions.** Rules must name the *resolved* path — a rule naming a junction
does not match, even when the program is launched through that exact path. wfwc
handles this for you and reports what it followed. See
[docs/decisions/junctions.md](docs/decisions/junctions.md).

## Status

All eight milestones complete, verified against the real firewall on Windows 11
IoT Enterprise LTSC 2024.

| | |
|---|---|
| 1. COM read path — `rule list`, `policy show`, `doctor` | done |
| 2. Manual rules — `rule add/remove/update/prune` | done |
| 3. Watches, reconciling from the CLI — `watch …`, `explain` | done |
| 4. Default-deny outbound — `policy bootstrap/set-default/restore` | done |
| 5. The Windows Service — SCM lifecycle, recovery actions | done |
| 6. Live watching — `ReadDirectoryChangesW`, debounce, PE sniff | done |
| 7. Named-pipe IPC — ACL'd to LocalSystem + Administrators | done |
| 8. Event Log, docs | done |

The watch feature works entirely from the CLI at milestone 3. The service is a
latency improvement on a working tool, not a prerequisite for one — with it
stopped, `wfwc watch sync` still reconciles on demand.

## Tests

198 unit tests, none of which need Administrator or a real firewall — they run
against an in-memory backend, so the reconciler, ownership precedence, and the
guard rails are all exercised without touching the machine. The tests that *do*
touch the real firewall are separate:

```
mise run test:integration          # elevated shell required
mise run test:integration:clean    # removes anything an aborted run left behind
```

## Four things worth knowing

**wfwc only ever modifies rules it created.** Every rule it writes carries
`Grouping = wfwc` and a random 12-hex id in its display name. Pre-existing rules
are visible via `wfwc rule list --all` but never touched. That restriction is
what makes the design sound rather than merely cautious — the COM firewall API
exposes *no unique rule identifier*, so identity has to be synthesised, and
synthesising it is only safe for rules wfwc wrote.
See [docs/decisions/rule-identity.md](docs/decisions/rule-identity.md).

**Nested watches are resolved by wfwc, not by the firewall.** Windows Firewall
has no rule ordering — an explicit block always beats an explicit allow — so
allowlisting a subfolder inside a blocklisted tree is impossible to express with
rules alone. wfwc therefore gives each executable exactly one owning watch (the
deepest one that claims it) and emits only that watch's rules.
See [docs/decisions/nesting-precedence.md](docs/decisions/nesting-precedence.md).

**An outbound allow rule does nothing until you change the default.** Windows
ships with `DefaultOutboundAction = Allow`, so "allowlisting" a folder while
everything else stays permitted is not an allowlist at all. `wfwc policy show`
tells you where you stand, and `wfwc doctor` warns when allow rules have no
effect.

If you flip the default to Block, run `wfwc policy bootstrap` **first**. It
creates svchost-scoped allow rules for DHCP, DNS, and time sync — without them,
name resolution and address renewal stop, and diagnosing that is much harder once
DNS is down. `wfwc policy set-default` refuses to run until you have.

**Filesystem events are an optimisation, not the correctness mechanism.** No
released watcher library in any ecosystem reliably reports
`ReadDirectoryChangesW` buffer overflow. The five-minute full reconcile is what
guarantees a rule exists if and only if a claimed executable does.
See [docs/troubleshooting/watcher-overflow.md](docs/troubleshooting/watcher-overflow.md).

**Junctions are always followed, and rules name the resolved path.** Measured:
a firewall rule naming a junction path does not match, *even when the program is
launched through that exact path*. Since version-managed toolchains (mise, scoop,
nvm) install everything behind junctions, this is the common case, not an exotic
one — so there is no flag for it. A link into `C:\Windows` is refused with an
error instead. See [docs/decisions/junctions.md](docs/decisions/junctions.md).

### Escape hatch

If wfwc itself is the problem and the machine has no working network:

```
netsh advfirewall set allprofiles firewallpolicy allowinbound,allowoutbound
```

Or, less drastically, `wfwc policy restore` — it puts back the defaults recorded
before wfwc first changed them.

## Where things live

```
C:\Program Files\wfwc\                   the binaries, added to machine PATH
%ProgramData%\wfwc\watches.json          the watch list
%ProgramData%\wfwc\policy-backup.json    defaults as they were before wfwc
%ProgramData%\wfwc\path-backup.txt       machine PATH as it was before `setup`
%ProgramData%\wfwc\logs\                 service logs, daily, 14 kept
\\.\pipe\wfwc                            CLI <-> service, Administrators only
```

The ACL on `%ProgramData%\wfwc` is a security control, not housekeeping: the
service runs as LocalSystem and creates whatever rules the watch list describes,
so a writable watch list would be a privilege-escalation path. wfwc writes an
explicit protected DACL (SYSTEM and Administrators full, Users read) and the
service **refuses to start** if it is not in place.

## Licence

LGPL-3.0-or-later.
