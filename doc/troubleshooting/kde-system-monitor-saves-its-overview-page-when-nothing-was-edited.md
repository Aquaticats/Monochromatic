# KDE System Monitor 6.8.4 changes `overview.page` by itself: closing its window saves pages nobody edited

**Written by Claude**,
2026-12-24.
Unapproved and non-final.
The owner asked for a record "saying KDE System Monitor changes overview.page by itself,
potentially confusing us a bit",
and has not accepted,
rejected or edited this text.

Open when committed:
the harness in this record has run only through step 5 as recorded,
so the later results come from earlier versions of it,
and the Markdown lint has not been run on this final text.

## Did a person edit this page?

A new modification time does not show that:
System Monitor writes the file when its window closes.
Colour lines nobody remembers choosing do not show it either:
the program picks colours and saves them.

To tell the two apart,
compare what the pages say,
and leave out what the program adds or drops by itself:
comments,
translations,
empty keys and the `SensorColors` groups.

```bash
# compare-overview.sh: what differs between the stock Overview and the one in the home folder
page_lines() {
  awk '/^\[/ { group = $0; next }
       /^#/ || /^$/ || /=$/ || /^[^=]*\[[^]]*\]=/ { next }
       group !~ /\[SensorColors\]$/ { print group " " $0 }' "$1" | LC_ALL=C sort
}
diff <(page_lines /usr/share/plasma-systemmonitor/overview.page) \
  <(page_lines ~/.local/share/plasma-systemmonitor/overview.page)
```

For an Overview that 6.8.4 saved and nobody edited,
the whole output is this:

```text
# output of compare-overview.sh
70,72c70,72
< [page][row-1][column-1][section-1] face=Face-101427258480848
< [page][row-1][column-1][section-1] isSeparator=false
< [page][row-1][column-1][section-1] name=section-0
---
> [page][row-1][column-1][section-0] face=Face-101427258480848
> [page][row-1][column-1][section-0] isSeparator=false
> [page][row-1][column-1][section-0] name=section-0
```

It is no edit:
[KDE's stock page][stock-name] has a group `[section-1]` whose `name=` is `section-0`,
and System Monitor names each group it writes after `name=`.
Read any other line like this:

- `sortColumn`,
  `sortDirection`,
  `columnWidths`,
  `sortedColumns`,
  `columnDisplay`,
  `showDetails` or `detailsWidth` in a table's group:
  state the table keeps,
  which using the table changes without edit mode.
- `Title=` in another language:
  the page was first saved under that language.
- Anything else:
  a person changed the page,
  or it was saved from a stock page of another version.

The command leaves colours out,
so check them separately.
A colour System Monitor picked has the same largest and the same smallest channel value
as the theme's selection colour:

```bash
# theme-colour.sh: the colour that picked colours are derived from
kreadconfig6 --group Colors:Selection --key BackgroundNormal
```

With `96,96,192`,
a picked colour has `192` as its largest channel and `96` as its smallest,
such as `192,192,96` or `96,192,144`.
A line that does not fit was chosen by someone,
or picked under another theme,
since a saved colour stays when the theme changes.
A line that fits may still have been chosen by hand.

The page that started this record passes both checks:
its only differing group is the renamed one,
and each of its colour lines fits.

## Restoring and comparing pages

- Close System Monitor before you copy a page in.
  A running one writes the page it loaded over your file at close,
  as step 18 showed in an earlier version of the harness.
  A page with no table and no sensor is left as you put it (step 19).
- Deleting `~/.local/share/plasma-systemmonitor/overview.page` brings the stock page back,
  and the next close creates the file again.
- Two saved copies can differ in colour lines alone,
  because colours follow the theme and the sensors present.
- A saved page names this machine's disks and network interfaces in its colour keys:
  mask them before the page leaves the machine.

## Symptom

`~/.local/share/plasma-systemmonitor/overview.page` appears,
or has a new modification time,
after System Monitor's window was closed.
Nothing is written while the window is open,
and no message says that a page was saved.
The saved file has colour lines and empty keys that the stock page lacks,
and none of its comments or translations.

```ini
# ~/.local/share/plasma-systemmonitor/overview.page, parts of one saved by the verification run
[Face-106123380916688][SensorColors]
cpu/all/usage=48,140,198

[page]
Title=Overview
actionsFace=
icon=speedometer
loadType=
margin=2
version=1
```

The stock Overview and Processes pages get such a copy from being opened and closed once.
The stock History page gets none.
The stock Applications page holds the same kind of table and was not run.

## Root cause

### Closing the window saves some pages

[`Main.qml`][main-close] saves on close,
and [`PageManager::saveAll`][save-all] picks the pages:

```cpp
// plasma-systemmonitor src/page/PageManager.cpp:339-345
void PageManager::saveAll()
{
    for (auto page : std::as_const(d->pages)) {
        if (page->isModified() || page->forceSaveOnDestroy()) {
            page->save();
        }
    }
```

[`isModified()`][modified] is false for a page file that cannot be written,
[which is decided when pages are listed][writable].
A stock page under `/usr/share` is one.

### A table forces the first copy

The [applications table][apps-force] and the [process table][procs-force] declare:

```ini
# plasma-systemmonitor src/faces/applicationstable/contents/faceproperties:6, the same in processtable
ForceSaveOnDestroy=true
```

[`forceSaveOnDestroy()`][modified] is true for a page with any such face,
and the stock Overview holds an applications table.
Upstream meant this:
the commit that set it says it is [so that things such as sorting are properly stored][commit-psm],
and the key exists for [faces that change their configuration outside edit mode][commit-lks].

[`PageController::save`][save-page] then moves the path into the home folder
and writes the whole page there,
not only the table's settings:

```cpp
// plasma-systemmonitor src/page/PageController.cpp:149-156
    auto p = path;
    if (p.empty()) {
        if (m_path.parent_path() != PageManager::writeablePagePath()) {
            m_path = PageManager::writeablePagePath() / m_path.filename();
            setWriteableState(WriteableState::LocalChanges);
        }

        p = m_path;
```

### Loading a sensor marks a home page as modified

A page already in the home folder can be written,
so `isModified()` follows a flag that [signals of each face set][connect].
The signals include `totalSensorsChanged`,
which [the face controller emits when it has looked its sensors up][resolve],
with nothing edited:

```cpp
// libksysguard faces/SensorFaceController.cpp:398-401
    d->resolveSensors(d->readAndUpdateSensors(d->sensorsGroup, QStringLiteral("totalSensors")), [this](SensorResolver *resolver) {
        d->totalSensors = resolver->found;
        Q_EMIT totalSensorsChanged();
    });
```

Steps 8 and 9 isolate it:
a page without a sensor is left alone,
and the same page with one `totalSensors` entry,
which takes no colour,
is rewritten.

### Colours are picked and then saved

[`SensorFace.qml`][generate] gives each sensor without a saved colour one from the theme's selection colour,
and assigns the result to the controller:

```qml
// libksysguard faces/import/SensorFace.qml:51-54, and the assignment at :64
            for (var i = 0; i < root.controller.highPrioritySensorIds.length; ++i) {
                if (!savedColors.hasOwnProperty(root.controller.highPrioritySensorIds[i])) {
                    savedColors[root.controller.highPrioritySensorIds[i]] = colors[i];
                } else {
// ...
            root.controller.sensorColors = savedColors;
```

[`setSensorColors`][set-colors] emits `sensorColorsChanged` when the map changed,
which is one of the connected signals.
The `colors` list [turns the hue of the theme colour and keeps saturation and value][gradient],
which is why picked colours share their largest and smallest channel:

```cpp
// kquickcharts src/datasource/ColorGradientSource.cpp:91-93
        auto newHue = m_baseColor.hsvHueF() + i * (1.0 / m_itemCount);
        newHue = newHue - int(newHue);
        m_colors.append(QColor::fromHsvF(newHue, m_baseColor.saturationF(), m_baseColor.valueF(), m_baseColor.alphaF()));
```

### What is written, and when nothing is

KConfig [marks the file dirty only when a value changes][dirty],
so closing a page whose saved values all match leaves bytes and modification time as they were (step 3).
It [returns early for a file that is not writable][sync],
where [writable means the file's own permission][can-write],
so a mode `0400` page stays as it is even with a table on it (step 5).

### The saved copy shadows the stock page

The copy is rebuilt from [the values as read][load-data] and [written back as plain keys][save-data].
Comments are gone,
and so are the other languages:
a title is stored as the text of the language in use when the page was first saved,
and stays so under another language (steps 13 and 14).

A page with `version` above zero is [loaded alone][load-page],
not merged with the stock page,
so later changes to the stock page do not reach this user (step 16).
The one signal is the version number:
[a page is outdated only when another file of its name has a higher `version=`][outdated],
and then [a message offers to keep or discard the changes][message] (step 17).
Screenshots of separate one-step runs showed the message with a higher stock version,
and none with equal versions.
A later upstream change to the Applications icon,
which 6.8.4 does not hold,
[added a script that patches saved pages][mr497].

### What was read wrongly before

- The session that found the page took it for the owner's live edit.
  Its content was the stock layout with colour lines.
- An earlier run recorded an unchanged file after removing a colour line,
  and after a second close.
  System Monitor had crashed before its window was closed in those tries,
  so neither showed anything.
  The colour comes back (step 4);
  a second close does leave the file alone (step 3).

## Verification

### Versions

CachyOS with `plasma-systemmonitor` 6.8.4,
`libksysguard` 6.8.4,
`ksystemstats` 6.8.4,
`kwin` 6.8.4,
`qt6-base` 6.12.1,
`kconfig` and `kquickcharts` 6.33.0.
Source was read at the release tags `v6.8.4` and `v6.33.0`.

### Harness

The harness runs System Monitor in a nested `kwin_wayland` with its own home folder,
runtime folder and D-Bus session,
and points the system bus address at that private bus too.
It opens a page,
waits for the window,
waits again,
closes the window through a KWin script and reads what the file became.
A step counts only if the program was still running when it was told to close:
System Monitor 6.8.4 can crash in `KSysGuard::CGroup::setPids` while the applications table is shown,
and a crashed program saves nothing.
Save both files in one folder and run `bash reproduce.sh` there.
`probe.py` refuses to start unless its home folder lies beneath its own folder.

```python
#!/usr/bin/python3 -I
# probe.py: open one System Monitor page at a time and report what closing it wrote.
import dbus, os, re, signal, struct, subprocess, threading, time, zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent
PAGES = Path.home() / '.local/share/plasma-systemmonitor'
SETTLE, TRIES = 30, 12  # seconds between the window appearing and its close; tries for one step
for name in ('HOME', 'XDG_RUNTIME_DIR'):
    if not Path(os.environ[name]).resolve().is_relative_to(ROOT):
        raise SystemExit(f'{name} is outside {ROOT}: this program rewrites pages, so run it only as shown')
COLOUR = re.compile(r'^([^=\n]+/[^=\n]+)=(\d+,\d+,\d+)$', re.M)
closes = 0

def say(line):
    with open(ROOT / 'results.txt', 'a') as out:
        out.write(line + '\n')

def files():
    return {p.name: (p.read_bytes(), p.stat().st_mode & 0o777) for p in PAGES.glob('*.page')}

def restore(saved):
    PAGES.mkdir(parents=True, exist_ok=True)
    for page in PAGES.glob('*.page'):
        page.unlink()
    for name, (data, mode) in saved.items():
        (PAGES / name).write_bytes(data)
        (PAGES / name).chmod(mode)

def state(page):
    f = PAGES / page
    return (f.read_text(), f.stat().st_mtime_ns) if f.exists() else None

def close_window():
    global closes
    closes += 1
    kwin = dbus.SessionBus().get_object('org.kde.KWin', '/Scripting')
    scripting = dbus.Interface(kwin, 'org.kde.kwin.Scripting')
    scripting.loadScript(str(ROOT / 'close.js'), f'close{closes}', signature='ss')
    scripting.start()

def capture(method):
    kwin = dbus.SessionBus().get_object('org.kde.KWin', '/org/kde/KWin/ScreenShot2')
    r, w = os.pipe()
    write_end = dbus.types.UnixFd(w)  # holds a copy of w, which has to be closed as well
    os.close(w)
    raw = bytearray()
    reader = threading.Thread(target=lambda: [raw.extend(b) for b in iter(lambda: os.read(r, 1 << 20), b'')])
    reader.start()
    try:
        take = dbus.Interface(kwin, 'org.kde.KWin.ScreenShot2').get_dbus_method(method)
        return take(dbus.Dictionary({}, signature='sv'), write_end), raw
    finally:
        os.close(write_end.take())
        reader.join(30)
        os.close(r)

def window_shown(app):
    began = time.monotonic()
    while app.poll() is None and time.monotonic() - began < 180:
        try:
            capture('CaptureActiveWindow')  # refused while there is no window
            return round(time.monotonic() - began)
        except dbus.DBusException:
            time.sleep(1)
    return None

def screenshot(path):
    got, raw = capture('CaptureWorkspace')
    width, height, stride = int(got['width']), int(got['height']), int(got['stride'])
    rows = []
    for y in range(height):
        row = raw[y * stride:y * stride + width * 4]
        if int(got['format']) not in (16, 17, 18):
            row[0::4], row[2::4] = row[2::4], row[0::4]
        row[3::4] = b'\xff' * width
        rows.append(b'\0' + bytes(row))
    chunk = lambda k, d: struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
    header = struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header)
                     + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))

def run(step, page='overview.page', end='window', env=None, shot=None, meanwhile=None):
    start = files()
    for attempt in range(1, TRIES + 1):
        restore(start)
        before = state(page)
        with open(ROOT / 'app.log', 'a') as log:
            app = subprocess.Popen(['plasma-systemmonitor', '--page-id', page],
                                   env=os.environ | (env or {}), stdout=log, stderr=log)
        appeared = window_shown(app)
        time.sleep(SETTLE)
        if shot and app.poll() is None:
            screenshot(ROOT / shot)
        shown = state(page)
        wrote = 'nothing written' if shown == before else 'WRITTEN'
        if meanwhile:
            meanwhile()
            before = state(page)
        running = app.poll() is None
        requests = 0
        if running and end != 'window':
            app.send_signal(signal.SIGTERM)
        while app.poll() is None and requests < 3:
            if end == 'window':
                close_window()
            requests += 1
            try:
                app.wait(30)
            except subprocess.TimeoutExpired:
                pass
        if requests > 1:
            say(f'{step}: needed {requests} close requests')
        if app.poll() is None:
            app.kill()
        code = app.wait()
        if running and code == (0 if end == 'window' else -signal.SIGTERM):
            break
        say(f'{step}: try {attempt} void, program ended by itself or wrongly (exit {code})')
    else:
        say(f'{step}: NO VALID RUN in {TRIES} tries')
        return
    after = state(page)
    if after:
        (ROOT / f'after-{step.split()[0]}.page').write_text(after[0])
    if after is None:
        result = 'no file'
    elif before is None:
        result = f'file created, {len(COLOUR.findall(after[0]))} colour lines'
    elif after == before:
        result = 'untouched (same bytes, same mtime)'
    else:
        old, new = dict(COLOUR.findall(before[0])), dict(COLOUR.findall(after[0]))
        changed = {k: f'{old.get(k)} -> {new.get(k)}' for k in old | new if old.get(k) != new.get(k)}
        same = 'same bytes, new mtime' if after[0] == before[0] else 'rewritten'
        result = f'{same}, colour lines that differ: {changed or "none"}'
    say(f'{step}: try {attempt}, window after {appeared} s, while shown {wrote}; after: {result}')

def put(page, text, mode=0o600):
    PAGES.mkdir(parents=True, exist_ok=True)
    f = PAGES / page
    if f.exists():
        f.chmod(0o600)
    f.write_text(text)
    f.chmod(mode)

def probe(sensors='', colour=None, version=1, title='Probe', extra=''):
    colours = f'[Face-1][SensorColors]\ncpu/all/usage={colour}\n' if colour else ''
    return f'''# a comment line, which any rewrite drops
[Face-1][Appearance]
chartFace=org.kde.ksysguard.piechart
Title=CPU

{colours}
[Face-1][Sensors]
{sensors}

[page]
Title={title}
margin=2
version={version}

[page][row-0]
name=row-0

[page][row-0][column-0]
name=column-0

[page][row-0][column-0][section-0]
face=Face-1
name=section-0
{extra}'''

def page_title(text):
    return text.split('\n[page]\n', 1)[1].split('\n[', 1)[0].split('Title=', 1)[1].split('\n', 1)[0]

high = 'highPrioritySensorIds=["cpu/all/usage"]'
overview = PAGES / 'overview.page'

say(f'load average at the start {os.getloadavg()[0]:.0f}, {os.cpu_count()} threads')
run('1 stock Overview, ended by SIGTERM', end='sigterm')
run('2 stock Overview, window closed, nothing edited')
saved = overview.read_text()
(ROOT / 'self-saved-overview.page').write_text(saved)
run('3 that saved page, opened and closed again')
one_less = re.sub(r'^cpu/all/usage=.*\n', '', saved, flags=re.M)
put('overview.page', one_less)
run('4 saved page with one colour line removed')
put('overview.page', one_less, 0o400)
run('5 the same, file mode 0400')
run('6 stock History page', page='history.page')
run('7 stock Processes page', page='processes.page')

put('probe.page', probe())
run('8 own page, no table, no sensor', page='probe.page')
put('probe.page', probe('totalSensors=["cpu/all/usage"]'))
run('9 own page, no table, a sensor that takes no colour', page='probe.page')
put('probe.page', probe(high, colour='1,2,3'))
run('10 own page, no table, colour present', page='probe.page')
put('probe.page', probe(high))
run('11 own page, no table, colour missing', page='probe.page')
put('probe.page', probe(high), 0o400)
run('12 the same, file mode 0400', page='probe.page')

restore({})
run('13 stock Overview under LANG=de_DE.UTF-8', env={'LANG': 'de_DE.UTF-8'})
titles = lambda text: re.findall(r'^Title.*$', text, re.M)
say(f'13 Title lines saved: {titles(overview.read_text())}')
run('14 that page under LANG=en_US.UTF-8')
say(f'14 Title lines now:   {titles(overview.read_text())}')

stock = ROOT / 'stock/plasma-systemmonitor'
stock.mkdir(parents=True, exist_ok=True)
data_dirs = {'XDG_DATA_DIRS': f'{ROOT}/stock:/usr/local/share:/usr/share'}
new_section = '\n[page][row-0][column-0][section-1]\nisSeparator=true\nname=section-1\n'
for step, mine, theirs in (('15', 0, 1), ('16', 1, 1), ('17', 1, 2)):
    (stock / 'probe.page').write_text(probe(high, version=theirs, title='Stock', extra=new_section))
    put('probe.page', probe(high, colour='1,2,3', version=mine, title='Mine'))
    run(f'{step} own page version={mine}, stock page version={theirs} with one more section',
        page='probe.page', env=data_dirs, shot=f'step-{step}.png')
    got = (PAGES / 'probe.page').read_text()
    say(f'{step} the new stock section is in the own page after the close: {"[section-1]" in got}')
for step, sensors in (('18', high), ('19', '')):
    put('probe.page', probe(sensors, title='Loaded'))
    run(f'{step} page replaced while shown, {"with a sensor" if sensors else "no sensor"}', page='probe.page',
        meanwhile=lambda: put('probe.page', probe(sensors, title='Restored')))
    say(f'{step} page title left in the file: {page_title((PAGES / "probe.page").read_text())}')
say(f'done, load average {os.getloadavg()[0]:.0f}')
```

```bash
# reproduce.sh: run from the folder that holds probe.py
mkdir --parents "${HOME}/temp/agent"
D="${D:-$(mktemp --directory "${HOME}/temp/agent/sysmon.XXXXXXXX")}"
mkdir --parents "$D/h" "$D/t" "$D/s"
mkdir --mode=700 "$D/r"
cp probe.py "$D/probe.py"
chmod 700 "$D/probe.py"
printf '%s\n' '[D-BUS Service]' 'Name=org.kde.ksystemstats1' 'Exec=/usr/bin/ksystemstats' \
  > "$D/s/org.kde.ksystemstats1.service"
printf '%s\n' 'for (const w of workspace.windowList()) w.closeWindow();' > "$D/close.js"
printf '%s\n' \
  "<busconfig><type>session</type><listen>unix:tmpdir=$D/r</listen><auth>EXTERNAL</auth>" \
  "<servicedir>$D/s</servicedir>" \
  '<policy context="default"><allow send_destination="*" eavesdrop="true"/>' \
  '<allow eavesdrop="true"/><allow own="*"/></policy></busconfig>' \
  > "$D/bus.conf"
systemd-run --user --scope --expand-environment=no --slice=agent-work.slice \
  --property=CPUQuota=300% --property=MemoryMax=3G --property=TasksMax=300 --property=IOWeight=1 -- \
  timeout 3000 env --ignore-environment HOME="$D/h" XDG_RUNTIME_DIR="$D/r" TMPDIR="$D/t" \
  PATH=/usr/bin LANG=en_US.UTF-8 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 \
  dbus-run-session --config-file="$D/bus.conf" -- \
  sh -c 'DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" exec kwin_wayland --virtual \
    --no-lockscreen --no-global-shortcuts --socket p --width 1600 --height 900 --exit-with-session="$0"' "$D/probe.py" \
  > "$D/session.log" 2>&1
cat "$D/results.txt"
```

### Results

Lines for void tries,
in which the program had ended by itself or had to be killed,
are left out.
Each version ran the same steps with the same pages;
they differ in how long they wait and how they ask the window to close.
In steps 6 to 8 a second earlier version,
waiting longer,
agreed,
and step 9 agreed once more in a one-step run.
Steps 10 to 17 and 18 to 19 each rest on one earlier run.
In the nested session the window took about half a minute to appear in the later versions;
why was not found.
Step 15 is the control for steps 16 and 17:
a `version=0` page is merged with the stock page,
so the new section shows up there.

```text
# results.txt
# the harness as recorded here, steps 1 to 5 (stopped during step 6)
1 stock Overview, ended by SIGTERM: try 3, window after 31 s, while shown nothing written; after: no file
2 stock Overview, window closed, nothing edited: try 3, window after 31 s, while shown nothing written; after: file created, 10 colour lines
3 that saved page, opened and closed again: try 2, window after 31 s, while shown nothing written; after: untouched (same bytes, same mtime)
4 saved page with one colour line removed: try 1, window after 31 s, while shown nothing written; after: rewritten, colour lines that differ: {'cpu/all/usage': 'None -> 48,140,198'}
5 the same, file mode 0400: try 2, window after 31 s, while shown nothing written; after: untouched (same bytes, same mtime)
# an earlier version (closing twelve seconds after start, lock screen left on), steps 6 to 17
6 stock History page: try 1, while shown nothing written; after: no file
7 stock Processes page: try 1, while shown nothing written; after: file created, 0 colour lines
8 own page, no table, no sensor: try 1, while shown nothing written; after: untouched (same bytes, same mtime)
9 own page, no table, a sensor that takes no colour: try 1, while shown nothing written; after: rewritten, colour lines that differ: none
10 own page, no table, colour present: try 1, while shown nothing written; after: rewritten, colour lines that differ: none
11 own page, no table, colour missing: try 1, while shown nothing written; after: rewritten, colour lines that differ: {'cpu/all/usage': 'None -> 48,140,198'}
12 the same, file mode 0400: try 1, while shown nothing written; after: untouched (same bytes, same mtime)
13 stock Overview under LANG=de_DE.UTF-8: try 3, while shown nothing written; after: file created, 10 colour lines
13 Title lines saved: ['Title=Netzwerke', 'Title=Prozessor', 'Title=GPU', 'Title=Speicher', 'Title=Datenträger', 'Title=Programme', 'Title=Auslagerungsspeicher', 'Title=Übersicht']
14 that page under LANG=en_US.UTF-8: try 5, while shown nothing written; after: untouched (same bytes, same mtime)
14 Title lines now:   ['Title=Netzwerke', 'Title=Prozessor', 'Title=GPU', 'Title=Speicher', 'Title=Datenträger', 'Title=Programme', 'Title=Auslagerungsspeicher', 'Title=Übersicht']
15 own page version=0, stock page version=1 with one more section: try 5, while shown nothing written; after: rewritten, colour lines that differ: none
15 the new stock section is in the own page after the close: True
16 own page version=1, stock page version=1 with one more section: try 1, while shown nothing written; after: rewritten, colour lines that differ: none
16 the new stock section is in the own page after the close: False
17 own page version=1, stock page version=2 with one more section: try 1, while shown nothing written; after: rewritten, colour lines that differ: none
17 the new stock section is in the own page after the close: False
# another earlier version (closing twelve seconds after start), steps 18 and 19
# it compared with the file from before the replacement, so "rewritten" counts the replacement too
18 page replaced while shown, with a sensor: try 1, while shown nothing written; after: rewritten, colour lines that differ: {'cpu/all/usage': 'None -> 48,140,198'}
19 page replaced while shown, no sensor: try 1, while shown nothing written; after: rewritten, colour lines that differ: none
# [page] Title= read from the saved pages afterwards, since that version reported the wrong line
18 page title left in the file: Loaded
19 page title left in the file: Restored
```

Closes that wrote a file:

- A stock page with a table and no home copy:
  Overview and Processes.
- A home page missing a colour line,
  with or without a table.
- A home page with a sensor,
  even one that takes no colour.
- A home page that was replaced while the program ran,
  if a sensor marked it.

Closes that left the folder or file as it was:

- SIGTERM in place of closing the window.
- The stock History page.
- A saved page opened and closed again with nothing new to add.
- A home page without a sensor and without a table.
- A page file with mode `0400`.

Not covered:
an edit made through the window,
the stock Applications page,
other Plasma releases,
another theme than the one the harness runs with,
and a disk or network interface that appears between two closes.

## Verified workarounds

### Judge a page by its content

The comparison and colour checks of this record are the workaround for the confusion.
Tradeoffs:
the comparison hides a chosen colour,
and the colour check cannot tell a hand-picked colour that fits from a picked one.

### Make the page file read-only

```bash
# freeze-overview.sh: System Monitor no longer writes this page; chmod 600 undoes it
chmod 400 ~/.local/share/plasma-systemmonitor/overview.page
```

Steps 5 and 12 left such files untouched,
with a table and without.
Tradeoffs,
read from the code and not run:

- Changes made in System Monitor to that page are dropped:
  an edit saved in edit mode,
  and the sort order and columns of its table.
  [KConfig returns without writing][sync] and the page code does not check that.
- The page list cannot reset the page to the stock one,
  since [a page that cannot be written is left in place][remove-local].
- It works only on a page that already exists in the home folder.

### Give a program-started System Monitor its own home

An agent that needs a screenshot or a probe runs it with its own `HOME`,
as the harness does,
so no page of the user's is written.
Tradeoff:
it shows stock pages,
not the user's.

## What does not work

- Reading the modification time:
  it changes at a close,
  when the close had something new to write.
- A plain `diff` against the stock page:
  translations and comments make hundreds of lines.
- Looking while the window is open:
  no step wrote anything before the close.
- Deleting the home copy to be rid of it:
  the next close of a stock page with a table writes it again.
- A short fixed wait in a harness:
  one run that closed twelve seconds after start,
  at a load average near 150,
  left files untouched or wrote them without colour lines,
  where other runs wrote them.
- Trusting an unchanged file without checking that the program was still running.

## Upstream filing decision

### Duplicate and work-in-progress search

Searched on 2026-12-24:

- `.out-of-scope/` has no entry for KDE or Plasma.
- All of `plasma-systemmonitor`'s reports on `bugs.kde.org`,
  matching summaries on saving,
  page files,
  colours,
  locale and closing:
  - [529767][b529767],
    "Page configs are created without any change on non-English locales",
    closed `RESOLVED WORKSFORME` by its reporter,
    who then saw it under English too.
    It gives no cause.
  - [518720][b518720],
    `UNCONFIRMED`:
    saved pages hold translated titles.
  - [490936][b490936],
    `CONFIRMED`:
    quitting saves pending edits without asking.
- Merge requests of `plasma-systemmonitor` and `libksysguard`,
  open ones and those merged since 2026-09-01,
  by title,
  and commits to `src/page` and `faces` since 2026-06-01:
  none claims the forced save or the marking on load.
  The compare of `v6.8.4` with `master` lists no change to `PageManager`,
  `PageController`,
  `FaceLoader`,
  `PageDataObject`,
  `Main.qml` or the two `faceproperties`.
  On `master`,
  [a face with no sensor to look up now reports it too][master-resolve],
  so step 8 would likely rewrite there (not run).
- The source trees hold no vouch or denounce list
  and no rule about AI-assisted reports.

### The six constraints

1.  Upstream's fault:
    not for what 529767 reports.
    Saving on close is deliberate for tables,
    and writing a whole page file is how this program saves a page.
    Marking a page modified because a sensor was looked up looks unintended,
    but it was not shown to lose anything.
    Not met.
2.  Upstream can fix it:
    yes,
    for example by saving table state apart from the page.
3.  Supported use:
    yes.
    An [open merge request][mr468] takes care not to turn a viewed page into a modified copy.
4.  Contribution welcome:
    no ban found.
    KDE's wiki [asks contributors to keep the EU AI Act in mind][kde-ai].
    A [draft that restricted pasting LLM-written text][kde-draft] was [withdrawn][blog] and is not a rule.
5.  Likely to be fixed:
    no refusal found.
    Absence of signal.
6.  Prototype:
    none,
    because the first constraint fails.

No new report,
and nothing to post as it stands.
Any posting puts a person's account in front of KDE maintainers,
who may close text they take for unreviewed machine output;
whether to post is the poster's decision,
and no recommendation is made.

### Draft comment for 529767, do not file as-is

The report is closed,
and what this adds is the cause,
which the thread lacks.

~~~text
The copy is not specific to non-English locales. Checked with plasma-systemmonitor 6.8.4 in a nested session
with an empty home folder: opening the stock Overview and closing its window creates
~/.local/share/plasma-systemmonitor/overview.page; ending the program with SIGTERM does not.

Why: Main.qml calls PageManager::saveAll() on close
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/Main.qml#L353),
which saves a page when it is modified or one of its faces asks to be saved always
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageManager.cpp#L339-L346).
The applications table does
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/faces/applicationstable/contents/faceproperties#L6),
so that its sorting is kept, and saving writes the whole page to the home folder
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageController.cpp#L147-L171).

From then on that copy is loaded instead of the stock page, and the user is asked only if the stock page's
version= rises.
~~~

### Draft comment for 518720, do not file as-is

~~~text
Seen with plasma-systemmonitor 6.8.4: opening the stock Overview under LANG=de_DE.UTF-8 and closing the window
stores Title=Netzwerke, Title=Übersicht and the other titles, and the file keeps them when opened under en_US.UTF-8.

The loaded page holds only the text of the current language
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageDataObject.cpp#L185-L210)
and saving writes it back as the plain key
(https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageDataObject.cpp#L237-L250).
~~~

## Related

[Plasma System Monitor blank pages](plasma-systemmonitor-blank-pages.md)
lists other ways these pages fail to load or change.

[main-close]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/Main.qml#L353
[save-all]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageManager.cpp#L339-L346
[writable]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageManager.cpp#L126-L129
[modified]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageController.cpp#L79-L98
[apps-force]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/faces/applicationstable/contents/faceproperties#L6
[procs-force]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/faces/processtable/contents/faceproperties#L6
[save-page]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageController.cpp#L147-L171
[load-page]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageController.cpp#L100-L109
[connect]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/FaceLoader.cpp#L79-L87
[load-data]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageDataObject.cpp#L185-L210
[save-data]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageDataObject.cpp#L237-L250
[outdated]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageManager.cpp#L180-L187
[message]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageContents.qml#L117-L127
[remove-local]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageManager.cpp#L263-L272
[stock-name]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/pages/overview.page#L534-L537
[resolve]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L398-L409
[set-colors]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L557-L573
[generate]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/import/SensorFace.qml#L41-L65
[sync]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L511-L522
[dirty]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L1255-L1258
[can-write]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfiginibackendreader_p.h#L200-L210
[gradient]: https://github.com/KDE/kquickcharts/blob/59ab211060ff3c7d93235c1e26cc1d149c2d1110/src/datasource/ColorGradientSource.cpp#L90-L94
[commit-psm]: https://github.com/KDE/plasma-systemmonitor/commit/5679a78e0a4143584f96f8bb422574f666cab135#:~:text=such%20as%20sorting
[commit-lks]: https://github.com/KDE/libksysguard/commit/dc7a175d69fa8d05d58d94b0dc4298bc53165476#:~:text=certain%20faces
[mr497]: https://invent.kde.org/plasma/plasma-systemmonitor/-/merge_requests/497#:~:text=the%20page%20is%20saved%20with%20its%20icon%20whenever%20System%20Monitor%20is%20closed
[mr468]: https://invent.kde.org/plasma/plasma-systemmonitor/-/merge_requests/468#:~:text=turn%20the%20page%20into%20a%20modified%20copy
[master-resolve]: https://invent.kde.org/plasma/libksysguard/-/commit/36f9f620#:~:text=No%20queries%20means%20no%20SensorQuery
[b529767]: https://bugs.kde.org/show_bug.cgi?id=529767#:~:text=Page%20configs%20are%20created%20only%20after%20editing%20a%20page
[b518720]: https://bugs.kde.org/show_bug.cgi?id=518720#:~:text=already%20translated%20based%20on%20the%20current%20system%20locale
[b490936]: https://bugs.kde.org/show_bug.cgi?id=490936#:~:text=saves%20all%20pending%20modifications
[kde-ai]: https://community.kde.org/Guidelines_and_HOWTOs/Maintainers_and_Contributions#:~:text=please%20keep%20in%20mind%20the%20Artificial%20Intelligence%20Act
[kde-draft]: https://mail.kde.org/pipermail/plasma-devel/2026-September/124129.html#:~:text=ask%20an%20LLM%20to%20write%20some%20English%20text
[blog]: https://pointieststick.com/2026/09/23/kde-and-ai-and-you-and-me/#:~:text=The%20draft%20proposal%20was%20removed
