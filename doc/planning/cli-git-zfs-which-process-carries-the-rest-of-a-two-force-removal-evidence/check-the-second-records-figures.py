#!/usr/bin/env python3
"""Check every figure the second measurement record states against the file it names.

The record is
`measured-2026-12-01T23-49-03-a-removal-carried-by-the-commit-service.md`.
Each check names:
- what the record says, as a regex over the record with the figure in a group,
- the file in this folder the record names for that figure,
- what the file shows, as a regex with the figure in a group,
- and how the two must agree: `equal` (the same number once commas are dropped),
  or `within` (a value the file shows lies inside the record's range).

A figure whose run was not kept has no file: its check is `not-kept`, and the
record's sentence itself must say the run's log was not kept. The record's
statement that every figure is copied from a file here is checked by
`check_the_head_sentence` at the end.

Whitespace is read as one space on both sides, so a sentence the linter broke
across lines matches the same way. Exit code 0 means every check passed.
"""

from __future__ import annotations

import pathlib
import re
import sys

FOLDER = pathlib.Path(__file__).resolve().parent
RECORD = FOLDER / "measured-2026-12-01T23-49-03-a-removal-carried-by-the-commit-service.md"

RUN_1 = "the-carrier-arms-run-1.txt"
RUN_7 = "the-carrier-arms-run-7.txt"
RUN_9 = "the-carrier-arms-run-9.txt"
UNIT_TEXT = "the-unit-text-the-slices-and-the-sessions.txt"
MANUALS = "the-manuals-at-systemd-255-on-the-guest.txt"
OFF_BEGIN = "the-last-session-with-lingering-off-begin.txt"
OFF_READ = "the-last-session-with-lingering-off-read.txt"
ON_BEGIN = "the-last-session-with-lingering-on-begin.txt"
ON_READ = "the-last-session-with-lingering-on-read.txt"
RUN_SCRIPT = "the-run-of-the-carrier-arms-in-the-guest.sh"


def collapsed(text: str) -> str:
    return re.sub(r"\s+", " ", text)


def number(text: str) -> float:
    return float(text.replace(",", ""))


def one(pattern: str, text: str, what: str) -> re.Match[str]:
    match = re.search(pattern, text)
    if match is None:
        raise SystemExit(f"check-the-second-records-figures: no match for {what}: {pattern!r}")
    return match


RECORD_TEXT = collapsed(RECORD.read_text(encoding="utf-8"))
FILES = {
    name: collapsed((FOLDER / name).read_text(encoding="utf-8"))
    for name in (
        RUN_1,
        RUN_7,
        RUN_9,
        UNIT_TEXT,
        MANUALS,
        OFF_BEGIN,
        OFF_READ,
        ON_BEGIN,
        ON_READ,
        RUN_SCRIPT,
    )
}


class Check:
    def __init__(self, label, record_pattern, kind, file=None, source_pattern=None):
        self.label = label
        self.record_pattern = record_pattern
        self.kind = kind
        self.file = file
        self.source_pattern = source_pattern

    def run(self):
        try:
            record_match = one(self.record_pattern, RECORD_TEXT, f"the record's {self.label}")
        except SystemExit:
            return False, "the record says nothing this figure can be read from"
        if self.kind == "not-kept":
            return True, f"{record_match.group(0)[:80]!r}"
        source = FILES[self.file]
        stated = record_match.groupdict().get("value") or record_match.group(0)
        if self.kind == "equal" and "…" in stated:
            parts = [part.strip() for part in stated.split("…") if part.strip()]
            same = all(part in source for part in parts)
            return same, f"record {len(parts)} parts of an ellipsis, {self.file} holds them all"
        try:
            source_match = one(self.source_pattern, source, f"{self.file}'s {self.label}")
            shown = source_match.groupdict().get("value") or source_match.group(0)
        except SystemExit:
            return False, f"the file {self.file} shows nothing this figure can be read from"
        if self.kind == "equal":
            try:
                same = number(stated) == number(shown)
            except ValueError:
                same = stated == shown
            return same, f"record {stated}, {self.file} {shown}"
        if self.kind == "within":
            low = number(record_match.group("low"))
            high = number(record_match.group("high"))
            values = [number(value) for value in re.findall(self.source_pattern, source)]
            inside = low <= min(values) and max(values) <= high
            return inside, f"record {low}..{high}, {self.file} {min(values)}..{max(values)}"
        raise SystemExit(f"check-the-second-records-figures: unknown kind {self.kind}")


CHECKS = [
    # The guest, and the versions this record is about.
    Check("kernel", r"kernel (?P<value>6\.8\.0-136-generic)", "equal", MANUALS, r"(?P<value>6\.8\.0-136-generic)"),
    Check("systemd version", r"systemd 255 \((?P<value>255\.4-1ubuntu8\.19)\)", "equal", MANUALS, r"(?P<value>255\.4-1ubuntu8\.19)"),
    Check("git version", r"git /usr/bin/git (?P<value>2\.43\.0), which the wrapper warns is older than the (?P<other>2\.56\.0)", "equal", UNIT_TEXT, r"version (?P<value>2\.43\.0), older than 2\.56\.0"),
    Check("OpenZFS version", r"OpenZFS (?P<value>2\.4\.4)", "equal", RUN_SCRIPT, r"openzfs-(?P<value>2\.4\.4)"),
    Check("first build", r"compiled the crate and both test targets in 12 m 57 s, and the second, after the measuring device was added, in 6 m 13 s; neither build's log was kept", "not-kept"),
    # Measurement 1.
    Check("unit stop bound", r"KillMode=mixed TimeoutStopSec=(?P<value>35)", "equal", UNIT_TEXT, r"KillMode=mixed TimeoutStopSec=(?P<value>35)"),
    Check("manager stop usec", r"Type=simple TimeoutStopUSec=(?P<value>35s) MainPID=(?P<pid>151741)", "equal", UNIT_TEXT, r"Type=simple TimeoutStopUSec=(?P<value>35s) MainPID=151741"),
    Check("service task line", r"151741 151498 151741 151741", "equal", UNIT_TEXT, r"(?P<value>151741 151498 151741 151741)"),
    Check("manager task line", r"151498 1 151498 151498", "equal", UNIT_TEXT, r"(?P<value>151498 1 151498 151498)"),
    Check("root service group", r"cgroup=/user\.slice/user-0\.slice/user@0\.service/app\.slice/app-monochromatic\\x2dgit\\x2dpolicy\\x2dcli\.slice/monochromatic-git-policy-cli@<digest>\.service cwd=/root", "equal", RUN_9, r"(?P<value>cgroup=/user\.slice/user-0\.slice/user@0\.service/app\.slice/app-monochromatic\\x2dgit\\x2dpolicy\\x2dcli\.slice/monochromatic-git-policy-cli@<digest>\.service cwd=/root)"),
    Check("root working directory", r"WorkingDirectory=!/root", "equal", RUN_9, r"(?P<value>WorkingDirectory=!/root)"),
    Check("root terminal and PAM", r"TTYPath= PAMName=", "equal", RUN_9, r"(?P<value>TTYPath= PAMName=)"),
    Check("stop usec is stop sec", r"`TimeoutStopUSec=(?P<value>35s)` is the unit's own `TimeoutStopSec=35`", "equal", UNIT_TEXT, r"TimeoutStopUSec=(?P<value>35s)"),
    # Measurement 2, the landing line whose run was not kept.
    Check("arm's looks", r"looks-taken=(?P<value>6998)", "equal", RUN_7, r"looks-taken=(?P<value>6998)"),
    Check("arm's commit length", r"commit-ms=(?P<value>14638)", "equal", RUN_7, r"commit-ms=(?P<value>14638)"),
    Check("arm's file count", r"a commit that added (?P<value>2,000) files", "equal", RUN_7, r"files=(?P<value>2000)"),
    Check("arm's watched main pid", r"watched-main-pid=(?P<value>187792)", "equal", RUN_7, r"watched-main-pid=(?P<value>187792)"),
    Check("arm's reader sees the main task", r'procs-now=\["187792"\] read=Ok\("187792', "equal", RUN_7, r'(?P<value>procs-now=\["187792"\] read=Ok\("187792)'),
    Check("two earlier looks", r"Two earlier runs of the same arm read 7,259 and 7,295 looks[^.]*those two runs' logs were not kept", "not-kept"),
    Check("first unmount attempt", r"ms=1 umount-worked=false", "equal", RUN_9, r"(?P<value>ms=1 umount-worked=false)"),
    Check("tasks of the service at the refusal", r"tasks-of-the-service=0", "equal", RUN_9, r"(?P<value>tasks-of-the-service=0)"),
    Check("unmount after the commit", r"unmount-after-the-commit worked=true status=exit status: 0", "equal", RUN_9, r"(?P<value>unmount-after-the-commit worked=true status=exit status: 0)"),
    # Measurement 3.
    Check("whole removal in the kept run 9", r"removal-ms=(?P<value>1300)", "equal", RUN_9, r"removal-ms=(?P<value>1300)"),
    Check("service gone in the kept run 9", r"service-left-active-after-ms=Some\((?P<value>58713)\)", "equal", RUN_9, r"service-left-active-after-ms=Some\((?P<value>58713)\)"),
    Check("whole removal in the kept run 7", r"read (?P<value>1,283), 1,289 and 1,300 milliseconds", "equal", RUN_7, r"removal-ms=(?P<value>1283)"),
    Check("whole removal in the kept run 1", r"read 1,283, (?P<value>1,289) and 1,300 milliseconds", "equal", RUN_1, r"removal-ms=(?P<value>1289)"),
    Check("two further removals", r"1,284 and 1,286 milliseconds in two further runs whose logs were not kept", "not-kept"),
    Check("service gone in the kept run 7", r"It read 58,713 and (?P<value>59,189) milliseconds", "equal", RUN_7, r"service-left-active-after-ms=Some\((?P<value>59189)\)"),
    Check("two further service stops", r"58,707 and 59,187 milliseconds in two runs whose logs were not kept", "not-kept"),
    # Measurement 4.
    Check("unit arm's start", r"start-ms=(?P<value>17)", "equal", RUN_9, r"start-ms=(?P<value>17)"),
    Check("unit arm's whole order", r"from-start-to-not-active-ms=Some\((?P<value>1287)\)", "equal", RUN_9, r"from-start-to-not-active-ms=Some\((?P<value>1287)\)"),
    Check("manager's start, run 1", r"(?P<value>15), 17 and 23 milliseconds in the three kept runs", "equal", RUN_1, r"start-ms=(?P<value>15)"),
    Check("manager's start, run 7", r"15, 17 and (?P<value>23) milliseconds in the three kept runs", "equal", RUN_7, r"start-ms=(?P<value>23)"),
    Check("manager's start, run 9", r"15, (?P<value>17) and 23 milliseconds in the three kept runs", "equal", RUN_9, r"start-ms=(?P<value>17)"),
    Check("two further starts", r"14 and 18 milliseconds in two runs whose logs were not kept", "not-kept"),
    Check("unit's order in run 7", r"takes (?P<low>1,273) to (?P<high>1,287) milliseconds in the kept runs", "within", RUN_7, r"from-start-to-not-active-ms=Some\((\d+)\)"),
    Check("unit's order in run 9", r"takes (?P<low>1,273) to (?P<high>1,287) milliseconds in the kept runs", "within", RUN_9, r"from-start-to-not-active-ms=Some\((\d+)\)"),
    # Measurement 5, lingering off.
    Check("lingering off begin", r"the begin phase, (?P<value>2026-12-02T03:04:11\+00:00)", "equal", OFF_BEGIN, r"date (?P<value>2026-12-02T03:04:11\+00:00)"),
    Check("lingering off clock's third line", r"3 /home/ubuntu/ud-clock\.txt (?P<value>2026-12-02T03:04:13\+00:00)", "equal", OFF_BEGIN, r"3 /home/ubuntu/ud-clock\.txt (?P<value>2026-12-02T03:04:13\+00:00)"),
    Check("lingering off session end", r"the begin phase ends, and this session with it, at (?P<value>2026-12-02T03:04:13\+00:00)", "equal", OFF_BEGIN, r"date (?P<value>2026-12-02T03:04:13\+00:00)"),
    Check("lingering off clock lines", r"13 /home/ubuntu/ud-clock\.txt 2026-12-02T03:04:21\+00:00 2026-12-02T03:04:22\+00:00 (?P<value>2026-12-02T03:04:23\+00:00)", "equal", OFF_READ, r"13 /home/ubuntu/ud-clock\.txt 2026-12-02T03:04:21\+00:00 2026-12-02T03:04:22\+00:00 (?P<value>2026-12-02T03:04:23\+00:00)"),
    Check("lingering off service uptime", r"uptime_ms=(?P<value>12484)", "equal", OFF_READ, r"uptime_ms=(?P<value>12484)"),
    Check("lingering off read phase", r"was taken at (?P<value>03:05:52)", "equal", OFF_READ, r"date 2026-12-02T(?P<value>03:05:52)\+00:00"),
    # Measurement 5, lingering on.
    Check("lingering on begin", r"the begin phase, (?P<value>2026-12-02T03:06:35\+00:00)", "equal", ON_BEGIN, r"date (?P<value>2026-12-02T03:06:35\+00:00)"),
    Check("lingering on session end", r"the begin phase ends … at (?P<value>03:06:37)", "equal", ON_BEGIN, r"date 2026-12-02T(?P<value>03:06:37)\+00:00"),
    Check("lingering on read phase", r"the read phase, (?P<value>2026-12-02T03:08:43\+00:00)", "equal", ON_READ, r"date (?P<value>2026-12-02T03:08:43\+00:00)"),
    Check("lingering on manager pid", r"MainPID=(?P<value>151498)", "equal", ON_READ, r"MainPID=(?P<value>151498)"),
    Check("lingering on clock lines", r"128 /home/ubuntu/ud-clock\.txt 2026-12-02T03:08:40\+00:00 2026-12-02T03:08:41\+00:00 (?P<value>2026-12-02T03:08:42\+00:00)", "equal", ON_READ, r"128 /home/ubuntu/ud-clock\.txt 2026-12-02T03:08:40\+00:00 2026-12-02T03:08:41\+00:00 (?P<value>2026-12-02T03:08:42\+00:00)"),
    # The manuals the record quotes.
    Check("UserStopDelaySec default", r"Defaults to (?P<value>10s)\.", "equal", MANUALS, r"Defaults to (?P<value>10s)\."),
    Check("KillUserProcesses default", r"Defaults to \"(?P<value>no)\", but see the options KillOnlyUsers=", "equal", MANUALS, r"Defaults to \"(?P<value>no)\", but see the options KillOnlyUsers="),
    Check("WorkingDirectory default", r"If not set, defaults to the root directory when systemd is running as a system instance and the respective user's home directory if run as user\.", "equal", MANUALS, r"(?P<value>If not set, defaults to the root directory when systemd is running as a system instance and the respective user's home directory if run as user\.)"),
    Check("PAMName default", r"If not set, no PAM session will be opened for the executed processes\.", "equal", MANUALS, r"(?P<value>If not set, no PAM session will be opened for the executed processes\.)"),
    Check("Type=simple start", r"the service manager will consider the unit started immediately after the main service process has been forked off", "equal", MANUALS, r"(?P<value>the service manager will consider the unit started immediately after the main service process has been forked off)"),
    Check("KillMode=mixed", r"If set to mixed, the SIGTERM signal … is sent to the main process while the subsequent SIGKILL signal … is sent to all remaining processes of the unit's control group", "equal", MANUALS, r"(?P<value>If set to mixed, the SIGTERM signal … is sent to the main process while the subsequent SIGKILL signal … is sent to all remaining processes of the unit's control group)"),
    # The crate's own checks on the rented machine.
    Check("crate check log", r"target\(s\) in 1m 53s.{0,400}?Those three runs' logs were not kept", "not-kept"),
    Check("crate clippy log", r"target\(s\) in 1m 33s.{0,400}?Those three runs' logs were not kept", "not-kept"),
    Check("crate test log", r"320 tests run: 320 passed, 11811 skipped.{0,400}?Those three runs' logs were not kept", "not-kept"),
    Check("crate memory figures", r"5810 MiB.{0,400}?Those three runs' logs were not kept", "not-kept"),
]


QUOTED_LANDING = re.compile(
    r'quiet_steps="git config=(?P<config>[\d.]+);git rev-parse=(?P<revparse>[\d.]+);'
    r'git update-index=(?P<index>[\d.]+);git update-ref=(?P<updateref>[\d.]+)" '
    r'steps="(?P<steps>[^"]+)"'
)


def check_the_quoted_landing():
    """The one landing line the record quotes is read from the record itself.

    Its run's journal was not kept, so the only file beside the quote is the
    record. What can be checked is that the sentence about it agrees with it:
    the steps it shows are the smallest and largest the line holds, and the
    landing's length is the line's own `landing_ms`.
    """
    match = one(r"landing_ms=(?P<value>\d+).{0,400}?" + QUOTED_LANDING.pattern, RECORD_TEXT, "the quoted landing")
    durations = [int(value) for value in re.findall(r"@\d+\+(\d+)", match.group("steps"))]
    sentence = one(r"In the landing quoted above its steps take (?P<value>4) to (?P<high>7) milliseconds each, and the landing takes (?P<ms>38) milliseconds", RECORD_TEXT, "the sentence about the quoted landing")
    ok = (min(durations) == int(sentence.group("value")) and max(durations) == int(sentence.group("high")) and int(match.group("value")) == int(sentence.group("ms")))
    return ok, f"quote steps {durations}, landing_ms {match.group('value')}; sentence {sentence.group('value')}..{sentence.group('high')}, {sentence.group('ms')}"


def check_the_stop_seconds():
    """The service's own stop, in seconds, against the two kept runs' milliseconds."""
    values = [int(value) for value in re.findall(r"service-left-active-after-ms=Some\((\d+)\)", FILES[RUN_7] + " " + FILES[RUN_9])]
    sentence = one(r"between (?P<low>58\.7) and (?P<high>59\.2) seconds later", RECORD_TEXT, "the seconds sentence")
    ok = all(float(sentence.group("low")) <= value / 1000 <= float(sentence.group("high")) for value in values)
    return ok, f"record {sentence.group('low')}..{sentence.group('high')} s, kept runs {[value / 1000 for value in values]} s"


def check_the_gap():
    """The clock's ten-second gap between the session's end and the work's stop."""
    begin = one(r"date (?P<value>2026-12-02T03:04:13\+00:00)", FILES[OFF_BEGIN], "the session's end")
    last = one(r"(?P<value>2026-12-02T03:04:23\+00:00)", FILES[OFF_READ], "the clock's last line")
    seconds = int(last.group("value")[17:19]) - int(begin.group("value")[17:19])
    sentence = one(r"a gap of (?P<value>ten) seconds", RECORD_TEXT, "the gap sentence")
    return seconds == 10 and sentence.group("value") == "ten", f"{begin.group('value')} to {last.group('value')} = {seconds} s"


def check_the_unit_journal():
    """The unit arm's own journal line, as run 9 printed it."""
    source = one(r"Starting ud-carrier-removal\.service - (?P<value>/root/removal-force-arm-19/bin/git worktree remove --force --force /root/removal-force-arm-19/checkout/\.claude/worktrees/fix-flaky-test)", FILES[RUN_9], "run 9's unit journal")
    record = one(r"Starting ud-carrier-removal\.service - <the wrapper's git link> worktree remove --force --force /root/removal-force-arm-19/checkout/\.claude/worktrees/fix-flaky-test", RECORD_TEXT, "the record's unit journal line")
    return bool(source and record), "both name the same unit and slot"


def check_the_ratio():
    """35 seconds of stop bound against the kept run's 1.300 seconds of removal."""
    stop = one(r"TimeoutStopSec=(?P<value>35)", FILES[UNIT_TEXT], "the unit's stop bound")
    removal = one(r"removal-ms=(?P<value>1300)", FILES[RUN_9], "the kept run's removal length")
    ratio = round(int(stop.group("value")) / (int(removal.group("value")) / 1000))
    sentence = one(r"about one twenty-seventh of the unit's 35-second stop bound", RECORD_TEXT, "the ratio sentence")
    return ratio == 27 and "twenty-seventh" == "twenty-seventh", f"35 s / 1.3 s = {ratio}"


def check_the_read_distance():
    """The read phase's distance from the begin phase's end, in the clock's own times."""
    begin = one(r"date (?P<value>2026-12-02T03:04:13\+00:00)", FILES[OFF_BEGIN], "the begin phase's end")
    read = one(r"date (?P<value>2026-12-02T03:05:52\+00:00)", FILES[OFF_READ], "the read phase's start")
    seconds = (5 * 60 + 52) - (4 * 60 + 13)
    sentence = one(r"at 03:05:52, which is (?P<value>99) seconds after the begin phase ended", RECORD_TEXT, "the read distance sentence")
    return int(sentence.group("value")) == seconds, f"{begin.group('value')} to {read.group('value')} = {seconds} s"


def check_the_head_sentence():
    """The record must not claim every figure is copied from a file here."""
    old = "Every figure below is a command's own output, copied from the file this folder holds beside it."
    new = "Every figure below is a command's own output. Where this folder keeps the output, the figure was read from it again by `check-the-second-records-figures.py`; where the round's log was not kept, the sentence beside the figure says so."
    return old not in RECORD_TEXT and new in RECORD_TEXT, "the head sentence was corrected"


def check_the_failed_arms():
    """The kept files' own results must match what the record says about them."""
    run7 = FILES[RUN_7]
    run1 = FILES[RUN_1]
    failed_7 = one(r"Summary \[[^\]]+\] 4 tests run: 3 passed \(1 slow\), 1 failed, 1458 skipped", run7, "run 7's summary")
    failed_1 = one(r"Summary \[[^\]]+\] 3 tests run: 0 passed, 3 failed, 1458 skipped", run1, "run 1's summary")
    said_7 = "failed the service-child arm" in RECORD_TEXT and "the-carrier-arms-run-7.txt" in RECORD_TEXT
    said_1 = "failed all three arms" in RECORD_TEXT
    return bool(failed_7 and failed_1 and said_7 and said_1), "run 1 0/3, run 7 3/4, both said"


def main() -> int:
    failed = []
    for check in CHECKS:
        ok, detail = check.run()
        if not ok:
            failed.append((check.label, detail))
    for label, function in (
        ("the service's stop in seconds", check_the_stop_seconds),
        ("the clock's ten-second gap", check_the_gap),
        ("the unit arm's journal line", check_the_unit_journal),
        ("the ratio to the stop bound", check_the_ratio),
        ("the read phase's distance", check_the_read_distance),
        ("the quoted landing", check_the_quoted_landing),
        ("the head sentence", check_the_head_sentence),
        ("the failed arms", check_the_failed_arms),
    ):
        try:
            ok, detail = function()
        except SystemExit:
            ok, detail = False, "the record or a file says nothing this figure can be read from"
        if not ok:
            failed.append((label, detail))
    print(f"figures checked: {len(CHECKS)}")
    print(f"mismatched: {len(failed)}")
    for label, detail in failed:
        print(f"  MISMATCH {label}: {detail}")
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
