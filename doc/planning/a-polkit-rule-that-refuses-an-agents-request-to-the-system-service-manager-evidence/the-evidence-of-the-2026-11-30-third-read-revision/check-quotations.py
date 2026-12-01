import re, subprocess, sys

W = "/home/user/Monochromatic/.claude/worktrees/pi-planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck"
PAGE = f"{W}/doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md"
REVIEW = f"{W}/doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/third-gate-read-of-2026-11-30-a-second-pass-read.md"

def norm(text):
    return re.sub(r"\s+", " ", text).strip()

def read(path):
    return norm(open(path, encoding="utf-8").read())

sources = {
    "AGENTS.md": read(f"{W}/AGENTS.md"),
    "decision": read(f"{W}/doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md"),
    "review": read(REVIEW),
    "page": read(PAGE),
    "troubleshooting": read(f"{W}/doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md"),
}

checks = [
    ("AAW text", "AGENTS.md",
     "Answer an AppArmor denial by widening its profile's `local/` file and reloading, never by moving the work; log it in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`."),
    ("ubuntu image sentence", "decision",
     '`ubuntu` on `d2-2` gives "Ubuntu 26.04"'),
    ("B1 quote 1", "review", "and the machine went down by seven different routes"),
    ("B1 quote 2", "review", "started with `sudo -u` from your account it is still authorized,"),
    ("B2 quote 1", "review", "and no launch has been shown"),
    ("B2 quote 2", "review", "while the easy ways to make one (`machinectl shell` for another user, enabling that account's linger) ask for your password first"),
    ("B3 quote", "review", "a broken rule gives back exactly today's dialogs"),
    ("F5 quote", "review", "the agent you use most"),
    ("F11 quote", "review", "It returns `NO` for every action of a run's process"),
    ("F11 quote 2", "review", "by any verb"),
    ("M2 quote", "review", "Both miss the desktop's own interface, and only the account closes it."),
    ("F12 quote", "review", "the four verbs that end the machine"),
    ("M3 quote", "review", "the fourth... the third question"),
    ("F1 heading", "page", "What the owner can run, with no dialog possible"),
]

fail = 0
for name, source, text in checks:
    ok = norm(text) in sources[source]
    if not ok:
        fail += 1
    print(f"{'ok  ' if ok else 'FAIL'} {name} in {source}")

man_polkit = subprocess.run(["sh", "-c", "man polkit 2>/dev/null | col -b"], capture_output=True, text=True).stdout
for name, text in [
    ("man polkit spawn sentence", "no other authorization check can be handled while the helper is running"),
    ("man polkit spawnly", "The spawn() method should be used sparingly"),
]:
    ok = norm(text) in norm(man_polkit)
    if not ok:
        fail += 1
    print(f"{'ok  ' if ok else 'FAIL'} {name} in man polkit")

print("failures:", fail)
sys.exit(1 if fail else 0)
