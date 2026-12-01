#!/bin/sh
# How long the link of a start exists before the kernel opens it, and how long the folder lives.
#
# Three arms, ten rounds each, every round a fresh process:
#   replaced    standard output is a pseudo-terminal, so the shadow replaces its own process (execve)
#   child       standard output is a file, so the shadow runs the tool as a child and waits for it
#   child-slow  the same as `child`, with a stand-in tool that sleeps half a second, which is the control
#               that this probe can tell a long folder life from a short one
#
# The traced calls are the link (symlink), the start that opens the link (execve or execveat), and the
# folder's removal (rmdir). The tracer stops the traced process twice per call, so every reading here is
# longer than the same stretch on a machine nobody is tracing.
#
# Usage: time-the-window.sh <the shadow binary> <a folder of this run's own>
set -eu
ROUNDS=10
BIN=$1
WORK=$2
name=rg
mkdir --parents "$WORK/bin" "$WORK/slow-bin" "$WORK/home/.cache" "$WORK/tmp" "$WORK/tree"
chmod 0700 "$WORK/home/.cache" "$WORK/tmp"
ln --symbolic --force "$BIN" "$WORK/bin/$name"
cp --reflink=never --remove-destination /usr/bin/sleep "$WORK/slow-bin/$name"
chmod 0755 "$WORK/slow-bin/$name"
printf 'needle\n' > "$WORK/tree/one.txt"

# What: the run's own HOME and TMPDIR, and no runtime folder, so every start is named in this run's own
# temporary folder and no folder of the account running the probe is used.
HOME="$WORK/home"
TMPDIR="$WORK/tmp"
unset XDG_RUNTIME_DIR
unset DBUS_SESSION_BUS_ADDRESS
export HOME TMPDIR

trace_into() {
  # $1 is the trace file, the rest is the command.
  out=$1
  shift
  strace --follow-forks --absolute-timestamps=time,us --output="$out" \
    --trace=mkdir,rmdir,symlink,symlinkat,execve,execveat,unlink,unlinkat \
    "$@"
}

for number in $(seq "$ROUNDS"); do
  # What: the replaced arm: a pseudo-terminal on standard output, so the cap does not apply and the shadow
  # replaces its own process with the tool. `SHELL` keeps `script` from starting an interactive shell.
  SHELL=/bin/sh PATH="$WORK/bin:/usr/bin:/bin" trace_into "$WORK/replaced-$number.trace" \
    script --quiet --return --command "$WORK/bin/$name needle $WORK/tree/one.txt" /dev/null \
    > /dev/null 2>&1 || true
  # What: the child arm: a file on standard output, so the shadow runs the tool as a child and waits.
  PATH="$WORK/bin:/usr/bin:/bin" trace_into "$WORK/child-$number.trace" \
    "$WORK/bin/$name" needle "$WORK/tree/one.txt" > /dev/null 2>&1 || true
  # What: the control arm: the same shape, with a tool that sleeps half a second.
  PATH="$WORK/bin:$WORK/slow-bin:/usr/bin:/bin" trace_into "$WORK/child-slow-$number.trace" \
    "$WORK/bin/$name" 0.5 > /dev/null 2>&1 || true
done

# What: one trace's three moments: the link, the start that opens it, and the folder's removal.
# Why: the two differences are the answer, and awk reads them without a second program to install.
for arm in replaced child child-slow; do
  for number in $(seq "$ROUNDS"); do
    awk -v arm="$arm" -v round="$number" '
      function microseconds(stamp, parts) {
        split(stamp, parts, ":")
        return (parts[1] * 3600 + parts[2] * 60 + parts[3]) * 1000000
      }
      $3 ~ /^symlink/ && $0 ~ /\/start-/ && made == 0 { made = microseconds($2) }
      $3 ~ /^execve/ && $0 ~ /\/start-/ && opened == 0 { opened = microseconds($2) }
      $3 ~ /^rmdir\(/ && $0 ~ /\/start-/ { removed = microseconds($2) }
      END {
        if (made == 0 || opened == 0) { print arm, round, "no trace of the link and the start"; exit }
        window = opened - made
        life = (removed == 0) ? "none" : removed - made
        print arm, round, window, life
      }
    ' "$WORK/$arm-$number.trace"
  done
done | awk '
  # What: one line per arm: every round of both differences, the smallest and the largest of each, so a reader
  # sees the spread rather than one number.
  $3 == "no" { print $1 ": round " $2 " had no trace of the link and the start"; next }
  {
    arm = $1
    seen[arm] = seen[arm] + 1
    window[arm, seen[arm]] = $3
    if ($3 + 0 < smallest[arm] || seen[arm] == 1) { smallest[arm] = $3 }
    if ($3 + 0 > largest[arm]) { largest[arm] = $3 }
    windows[arm] = windows[arm] " " $3
    if ($4 != "none") {
      lived[arm] = lived[arm] + 1
      lives[arm] = lives[arm] " " $4
      if ($4 + 0 < shortest[arm] || lived[arm] == 1) { shortest[arm] = $4 }
      if ($4 + 0 > longest[arm]) { longest[arm] = $4 }
    }
  }
  END {
    for (arm in seen) {
      print arm ": link made to the kernel opening it, microseconds: rounds=" seen[arm] " smallest=" smallest[arm] \
        " largest=" largest[arm] " every round:" windows[arm]
      if (lived[arm] > 0) {
        print arm ": folder made to folder removed, microseconds: rounds=" lived[arm] " shortest=" shortest[arm] \
          " longest=" longest[arm] " every round:" lives[arm]
      } else {
        print arm ": folder made to folder removed: no round removed the folder"
      }
    }
  }
'
