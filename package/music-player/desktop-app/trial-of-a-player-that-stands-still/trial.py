"""Runs one real player on a private bus and watches for a standstill; temporary harness."""
import os, subprocess, sys, time, shlex, re

RUN = sys.argv[1]
OUT = "/out/" + RUN
os.makedirs(OUT, exist_ok=True)
os.environ.update(XDG_RUNTIME_DIR="/run/mp", DBUS_SESSION_BUS_ADDRESS="unix:path=/run/mp/bus",
                  WAYLAND_DISPLAY="wayland-1", HOME="/tmp/home", RUST_LOG="info,music_player=debug,monochromatic_media_controls=debug")
os.makedirs("/tmp/home", exist_ok=True)
os.makedirs("/tmp/lib/Album", exist_ok=True)
for name, hz in (("First", 440), ("Further", 660)):
    subprocess.run(["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", f"sine=frequency={hz}:duration=200",
                    "-ac", "2", "-ar", "48000", f"/tmp/lib/Album/{name}.flac"], check=True)


def bus(method, *args, path="/org/mpris/MediaPlayer2", dest=None):
    cmd = ["timeout", "10", "gdbus", "call", "--session", "--dest", dest or NAME, "--object-path", path,
           "--method", method, *args]
    done = subprocess.run(cmd, capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else "ERR " + done.stderr.strip()[:200]


def prop(key):
    return bus("org.freedesktop.DBus.Properties.Get", "org.mpris.MediaPlayer2.Player", key)


def position():
    found = re.search(r"int64 (-?\d+)", prop("Position"))
    return int(found.group(1)) if found else None


log = open(OUT + "/player.log", "w")
player = subprocess.Popen(["/player", "/tmp/lib/Album/Further.flac", "--start-playing"], stdout=log, stderr=log)


PLANT = os.environ.get("PLANT", "")


def stacks(label):
    with open(f"{OUT}/stacks-{label}.txt", "w") as out:
        subprocess.run(["timeout", "90", "gdb", "-p", str(player.pid), "-batch", "-nx",
                        "-ex", "set pagination off", "-ex", "thread apply 1 bt 40", "-ex", "echo ALL-THREADS\\n", "-ex", "thread apply all bt 30"],
                       stdout=out, stderr=subprocess.STDOUT)


def planted():
    """Stops one of the player's surroundings, sees whether the player stands still, and then whether it quits."""
    open(f"/run/mp/freeze-{PLANT.split('-')[0]}", "w").close()
    last, since = None, time.monotonic()
    began = since
    stood = False
    while time.monotonic() - began < 20 and not stood:
        status, now = prop("PlaybackStatus"), position()
        if "Playing" not in status or now != last:
            last, since = now, time.monotonic()
        stood = time.monotonic() - since >= 5
        time.sleep(0.25)
    print(f"PLANTED run={RUN} plant={PLANT} stood_still={stood} status={status} position={now}", flush=True)
    stacks("stalled")
    asked = time.monotonic()
    answer = bus("org.mpris.MediaPlayer2.Quit")
    if PLANT.endswith("-stack"):
        time.sleep(0.5)
        if player.poll() is None:
            stacks("during-quit")
    while player.poll() is None and time.monotonic() - asked < 10:
        time.sleep(0.05)
    print(f"PLANTED run={RUN} plant={PLANT} quit_ended={player.poll() is not None} after={time.monotonic() - asked:.2f}s answer={answer[:80]}", flush=True)
    if player.poll() is None:
        stacks("after-quit")
        player.kill()
        player.wait()
    sys.exit(0)


def evidence(stage, why):
    print(f"STALL run={RUN} stage={stage} why={why} status={prop('PlaybackStatus') if player.poll() is None else '-'}", flush=True)
    with open(OUT + "/stacks.txt", "w") as out:
        subprocess.run(["timeout", "90", "gdb", "-p", str(player.pid), "-batch", "-nx",
                        "-ex", "set pagination off", "-ex", "info threads", "-ex", "thread apply all bt 40"],
                       stdout=out, stderr=subprocess.STDOUT)
    with open(OUT + "/server.txt", "w") as out:
        subprocess.run(["timeout", "20", "pw-dump"], stdout=out, stderr=subprocess.STDOUT)
        subprocess.run(["timeout", "20", "pw-top", "-b", "-n", "3"], stdout=out, stderr=subprocess.STDOUT)
    with open(OUT + "/proc.txt", "w") as out:
        subprocess.run(["sh", "-c", f"for t in /proc/{player.pid}/task/*; do echo $(cat $t/comm) $(grep State $t/status) $(cat $t/wchan); done"], stdout=out)
    player.kill()
    player.wait()
    sys.exit(3)


def watch(stage, seconds):
    """Follows the player for a while; a position that stays for five seconds while it says it plays is a standstill."""
    end = time.monotonic() + seconds
    last, since = None, time.monotonic()
    while True:
        if player.poll() is not None:
            print(f"DIED run={RUN} stage={stage} code={player.returncode}")
            sys.exit(4)
        status = prop("PlaybackStatus")
        if status.startswith("ERR"):
            evidence(stage, "the-bus-got-no-answer")
        now = position()
        if "Playing" not in status or now != last:
            last, since = now, time.monotonic()
        stood = time.monotonic() - since
        if stood >= 5:
            evidence(stage, f"position-{now}-stood-while-playing")
        if time.monotonic() >= end and ("Playing" not in status or stood < 1):
            break
        time.sleep(0.25)
    print(f"step run={RUN} {stage} {status} {now}", flush=True)


NAME = None
for _ in range(400):
    names = bus("org.freedesktop.DBus.ListNames", path="/org/freedesktop/DBus", dest="org.freedesktop.DBus")
    found = re.search(r"org\.mpris\.MediaPlayer2\.monochromatic[^']*", names)
    if found:
        NAME = found.group(0)
        break
    time.sleep(0.1)
if NAME is None:
    evidence("start", "no-name-on-the-bus")
P = "org.mpris.MediaPlayer2.Player."
watch("playing", 4)
if PLANT:
    planted()
bus(P + "Pause"); watch("paused", 3)
bus(P + "Play"); bus(P + "Play"); watch("play_twice", 2)
bus(P + "PlayPause"); watch("playpause", 1)
bus(P + "Next"); watch("next", 1)
bus(P + "Previous"); watch("previous", 1)
track = re.search(r"'mpris:trackid': <(?:objectpath )?'([^']+)'", prop("Metadata"))
if track:
    bus(P + "SetPosition", track.group(1), "30000000")
watch("sought", 1)
bus(P + "Seek", "5000000"); watch("seek_relative", 1)
bus(P + "Play"); watch("playing_on", 2)
for turn in range(int(os.environ.get("TURNS", "6"))):
    bus(P + "Next"); watch(f"turn{turn}_next", 0.3)
    bus(P + "PlayPause"); bus(P + "PlayPause"); watch(f"turn{turn}_toggled", 0.3)
    bus(P + "Previous"); bus(P + "Play"); watch(f"turn{turn}_back", 0.3)
    bus(P + "Seek", "5000000"); watch(f"turn{turn}_seek", 0.3)
bus(P + "Pause"); watch("before_quit", 1)
asked = time.monotonic()
bus("org.mpris.MediaPlayer2.Quit")
while player.poll() is None and time.monotonic() - asked < 5:
    time.sleep(0.05)
if player.poll() is None:
    evidence("quit", "still-running-after-5s")
print(f"OK run={RUN} quit_after={time.monotonic() - asked:.2f}s code={player.returncode}")
