#!/usr/bin/env python3
"""Checks every quotation and every count of the troubleshooting record against the files beside it and the source clone.

    python3 check-the-quotations-and-counts.py <folder the arms wrote> <folder the second run wrote> <source clone>

Every excerpt the record quotes is compared with the lines of the source file at the numbers the record states. Every count
is recomputed from the two runs' own the-counts.json and from the tables committed beside the record. A check that fails
prints MISMATCH with what it found, and the script exits 1.
"""
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
RECORD = HERE / 'systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md'
UNITS = HERE / 'systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-measured-2026-12-01.tsv'
PRIOR = HERE / 'systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-the-2026-11-30-records-by-unit-2026-12-01.tsv'
CRATE = HERE.parent.parent / 'package/cargo-shadow/cli'

first_folder = pathlib.Path(sys.argv[1])
second_folder = pathlib.Path(sys.argv[2])
SOURCE = pathlib.Path(sys.argv[3])

failures = []


def check(what, holds, detail=''):
    if holds:
        print(f'ok       {what}')
    else:
        failures.append(what)
        print(f'MISMATCH {what} {detail}')


def lines_of(path, first, last):
    return pathlib.Path(path).read_text().split('\n')[first - 1:last]


def excerpt_holds(path, first, last, excerpt):
    """Every excerpt line must equal the file's line at that number, trailing whitespace aside."""
    actual = lines_of(path, first, last)
    wanted = excerpt.rstrip('\n').split('\n')
    if len(actual) != len(wanted):
        return False, f'{first}-{last} is {len(actual)} lines and the excerpt is {len(wanted)}'
    for offset, (have, want) in enumerate(zip(actual, wanted)):
        if have.rstrip() != want.rstrip():
            return False, f'line {first + offset}: have {have!r} want {want!r}'
    return True, ''


record_text = RECORD.read_text()

# 1. Every C excerpt of the record, in the order the record carries them, against the line range its own citation names.
citation_pattern = re.compile(r'\[(src/[^\]:]+):(\d+)-(\d+)\]\(https://github\.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/[^)]+\)')
quoted = 0
for block in re.finditer(r'```c\n(.*?)```', record_text, re.S):
    # The citation is the last one that stands before its own block, within the paragraph that introduces it.
    before = citation_pattern.findall(record_text[max(0, block.start() - 600):block.start()])
    check(f'a citation introduces the block at offset {block.start()}', len(before) > 0)
    if not before:
        continue
    path, first, last = before[-1]
    holds, detail = excerpt_holds(SOURCE / path, int(first), int(last), block.group(1))
    check(f'{path}:{first}-{last} matches the clone', holds, detail)
    quoted += 1
check('seven C blocks were checked', quoted == 7, quoted)

# 2. The lines the record names without quoting.
for path, first, last, needle in [
    ('src/core/scope.c', 399, 412, 'unit_attach_pids_to_cgroup'),
    ('src/core/scope.c', 62, 75, 'scope_running_timeout'),
    ('src/core/scope.c', 83, 95, 'scope_set_state'),
    ('src/core/dbus-unit.c', 1966, 1979, 'bus_unit_send_removed_signal'),
    ('src/core/dbus-unit.c', 1888, 1907, 'bus_unit_send_pending_change_signal'),
    ('src/libsystemd/sd-bus/bus-objects.c', 805, 845, 'vtable_append_one_property'),
    ('src/libsystemd/sd-bus/bus-objects.c', 2308, 2338, 'EMITS_CHANGE'),
    ('src/shared/bus-get-properties.h', 13, 13, 'bus_property_get_usec'),
]:
    have = lines_of(SOURCE / path, first, last)
    check(f'{path}:{first}-{last} holds {needle!r}', any(needle in line for line in have), have[:1])

for path, first, last, needle in [
    ('man/org.freedesktop.systemd1.xml', 2789, 2790, 'not yet been recorded on this boot'),
    ('man/org.freedesktop.systemd1.xml', 2783, 2784, 'CLOCK_MONOTONIC'),
]:
    have = lines_of(SOURCE / path, first, last)
    check(f'{path}:{first}-{last} holds {needle!r}', any(needle in line for line in have))

# 3. The counts of both runs, from each run's own the-counts.json and the folder's own files.
runs = []
for folder in [first_folder, second_folder]:
    counts = json.loads((folder / 'the-counts.json').read_text())
    starts = [json.loads(line) for line in (folder / 'the-starts.jsonl').read_text().split('\n') if line.strip()]
    runs.append((counts, starts, folder))

for counts, starts, folder in runs:
    name = folder.name
    check(f'{name}: 200 units started', counts['units'] == 200 and len(starts) == 200, counts['units'])
    check(f'{name}: every unit announced', counts['announced'] == 200, counts['announced'])
    check(f'{name}: one stamp per unit', counts['oneStampPerUnit'] == 200, counts['oneStampPerUnit'])
    for arm in ['short', 'live', 'limit']:
        entry = counts['perArm'][arm]
        check(f'{name} {arm}: {entry["units"]} units, all announced and active',
              entry['units'] == entry['announcedByBroadcast'] == entry['announcedActive'])
        check(f'{name} {arm}: none carried two stamps', entry['twoDifferentStamps'] == 0)
        check(f'{name} {arm}: all inside the bracket', entry['stampInsideBracket'] == entry['units'])
        check(f'{name} {arm}: none before the request', entry['stampBeforeRequest'] == 0)
        check(f'{name} {arm}: none before its own condition check', entry['stampBeforeItsOwnConditionCheck'] == 0)
        check(f'{name} {arm}: no record missed', entry['noRecordAtAll'] == 0)
        check(f'{name} {arm}: every unit gone afterwards', entry['goneNotLoaded'] == entry['units'])
    live = counts['perArm']['live']
    check(f'{name}: the live answer equals the broadcast in 40 of 40',
          live['liveRecordLoaded'] == 40 and live['liveStampEqualBroadcast'] == 40)
    check(f'{name}: the records are not one per transition',
          counts['perArm']['short']['recordsInTotal'] == 960 and counts['perArm']['limit']['recordsInTotal'] == 400)
    slip = counts['theSameRecordsPairedByPosition']
    check(f'{name}: a slip of one puts every stamp before the request',
          slip['aRecordOfTheStart1Earlier']['earlierThanTheRequest'] == 39,
          slip['aRecordOfTheStart1Earlier']['earlierThanTheRequest'])
    check(f'{name}: a slip of ten puts every stamp before the request',
          slip['aRecordOfTheStart10Earlier']['earlierThanTheRequest'] == 30,
          slip['aRecordOfTheStart10Earlier']['earlierThanTheRequest'])

# 4. The numbers the record prints for each arm, checked against the runs rather than restated.
first_counts = runs[0][0]
second_counts = runs[1][0]


def printed(micros):
    return f'{micros / 1000:.3f} ms'


check('the record prints the first run s distance medians',
      all(printed(first_counts['perArm'][arm]['stampMinusRequestMicros']['median']) in record_text
          for arm in ['short', 'live', 'limit']))
check('the record prints the second run s distance medians',
      all(printed(second_counts['perArm'][arm]['stampMinusRequestMicros']['median']) in record_text
          for arm in ['short', 'live', 'limit']))

every_distance = [c['perArm'][arm]['stampMinusRequestMicros'] for c in [first_counts, second_counts] for arm in ['short', 'live', 'limit']]
lowest = min(entry['min'] for entry in every_distance)
highest = max(entry['max'] for entry in every_distance)
check('the record s range of distances is 60.9 ms to 186.5 ms',
      f'{lowest / 1000:.1f} ms' == '60.9 ms' and f'{highest / 1000:.1f} ms' == '186.5 ms', f'{lowest} {highest}')

windows = [c['perArm']['limit'] for c in [first_counts, second_counts]]
check('the limit arm s shortest life is 183 us', windows[1]['activeWindowMicros']['min'] == 183)
check('the limit arm s longest life is 2.5 ms', f'{windows[0]["activeWindowMicros"]["max"] / 1000:.1f} ms' == '2.5 ms')
check('35 and 39 limit-arm units lived under a millisecond',
      [w['windowsUnderOneMillisecond'] for w in windows] == [35, 39],
      [w['windowsUnderOneMillisecond'] for w in windows])

gaps = [c['startToStartMicros'] for c in [first_counts, second_counts]]
check('the start-to-start ranges are 0.50 s to 0.71 s and 0.50 s to 0.70 s',
      f'{gaps[0]["short"]["min"] / 1_000_000:.2f} s' == '0.50 s'
      and f'{gaps[0]["live"]["max"] / 1_000_000:.2f} s' == '0.71 s'
      and f'{gaps[1]["live"]["max"] / 1_000_000:.2f} s' == '0.70 s')

slips = [c['theSameRecordsPairedByPosition'] for c in [first_counts, second_counts]]
one = [s['aRecordOfTheStart1Earlier'] for s in slips]
ten = [s['aRecordOfTheStart10Earlier'] for s in slips]
check('the slip-of-one range is 0.37 s to 0.55 s',
      f'{min(-e["max"] for e in one) / 1_000_000:.2f} s' == '0.37 s'
      and f'{max(-e["min"] for e in one) / 1_000_000:.2f} s' == '0.55 s',
      [e['min'] for e in one])
check('the slip-of-ten range ends at 5.9 s',
      f'{max(-e["min"] for e in ten) / 1_000_000:.1f} s' == '5.9 s', [e['min'] for e in ten])

# 5. The committed tables, against the runs.
unit_rows = [line.split('\t') for line in UNITS.read_text().strip().split('\n')]
check('the measured table has a header and 200 rows', len(unit_rows) == 201, len(unit_rows))
check('every row of the measured table carries one distinct stamp',
      all(row[11] == '1' for row in unit_rows[1:]), {row[11] for row in unit_rows[1:]})
check('no row of the measured table has a negative distance from its request',
      all(int(row[6]) > 0 for row in unit_rows[1:]))
check('every row of the measured table was gone afterwards', all(row[16] == 'not-found' and row[17] == '0' for row in unit_rows[1:]), [row[16] for row in unit_rows[1:]][:3])
check('the measured table is the first run s', [row[0] for row in unit_rows[1:]].count('short') == 120
      and [row[0] for row in unit_rows[1:]].count('live') == 40
      and [row[0] for row in unit_rows[1:]].count('limit') == 40)

prior_rows = [line.split('\t') for line in PRIOR.read_text().strip().split('\n')]
probe_rows = [row for row in prior_rows[1:] if '_2dstart_2dprobe_2d' in row[0]]
check('the 2026-11-30 table lists 200 probe units', len(probe_rows) == 200, len(probe_rows))
check('every one of them carried one distinct stamp', all(row[2] == '1' for row in probe_rows))
check('the 2026-11-30 table holds two units with more than one stamp, and neither is a scope',
      len([row for row in prior_rows[1:] if int(row[2]) > 1]) == 2
      and all(not row[0].endswith('_2escope') for row in prior_rows[1:] if int(row[2]) > 1),
      [row[0] for row in prior_rows[1:] if int(row[2]) > 1])

# 6. The crate, against its own files.
sweep = (CRATE / 'src/control_group_sweep.rs').read_text()
tests = (CRATE / 'src/control_group_sweep_tests.rs').read_text()
check('the crate drops a zero stamp before it makes an age', '.filter(|stamp| {' in sweep and '*stamp > 0' in sweep)
check('the crate names this record', 'systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md' in sweep)
check('the crate no longer calls u64::MAX the never-set value',
      'never set reads `18446744073709551615`' not in sweep)
check('the control is in the crate s suite', 'fn a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left()' in tests)
check('the record cites that control by its name',
      'control_group::sweep::tests::a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left' in record_text)

# 7. The record's own properties.
check('the record is marked unapproved and non-final', 'Unapproved and non-final.' in record_text)
check('the record says who declares completion', 'The owner declares completion.' in record_text)
check('the record has a root cause section', '## Root cause' in record_text)
check('the record has an upstream filing decision', '## Upstream filing decision' in record_text)
check('the record walks the six constraints', all(re.search(rf'^{n}\. \*\*', record_text, re.M) for n in range(1, 7)))
check('the record checks .out-of-scope', '.out-of-scope/' in record_text)
check('no em dash and no en dash', '\u2014' not in record_text and '\u2013' not in record_text)
check('no table in the record', not re.search(r'^\|', record_text, re.M))
for word in ['above', 'below']:
    check(f'no relative pointer {word!r}', not re.search(rf'\b{word}\b', record_text))
check('every heading is an ATX heading of level one to four',
      all(len(heading) in (1, 2, 3, 4) for heading in re.findall(r'^(#+) ', record_text, re.M)),
      re.findall(r'^(#+) ', record_text, re.M))

print()
if failures:
    print(f'{len(failures)} checks failed')
    sys.exit(1)
print('every check ok')
