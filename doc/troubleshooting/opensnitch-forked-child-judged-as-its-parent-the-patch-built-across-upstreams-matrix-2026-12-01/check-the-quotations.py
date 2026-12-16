#!/usr/bin/env python3
"""Checks every quotation and every count of this folder's README against the files it names.

    python3 check-the-quotations.py

Upstream's files are fetched at the commit the README pins, with `gh api`, into a folder under
`~/temp/agent`.  A fenced block whose first line is `# <path>, lines A to B` must match that
file's lines A to B, line for line, trailing whitespace aside; a line that is exactly `...` in
the block stands for lines the block leaves out.  A fenced block whose first line names a file of
this folder must have every one of its lines somewhere in that file.  Every count the README
states is recomputed from the table beside it.  A check that fails prints MISMATCH and the
script exits 1.
"""
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
README = HERE / 'README.md'
COMMIT = 'a1353848ba1b660320e90cefea782c3fba272c00'
CLONE = pathlib.Path.home() / 'temp/agent/opensnitch-at-a1353848-for-the-matrix-folder'

UPSTREAM = {
    '.github/workflows/build_ebpf_modules.yml',
    'utils/packaging/build_modules.sh',
    'ebpf_prog/Makefile',
    'ebpf_prog/opensnitch-procs.c',
}

failures = []


def check(what, holds, detail=''):
    if holds:
        print(f'ok       {what}')
    else:
        failures.append(what)
        print(f'MISMATCH {what} {detail}')


def fetch(path):
    target = CLONE / path
    if target.exists():
        return target
    target.parent.mkdir(parents=True, exist_ok=True)
    out = subprocess.run(
        ['gh', 'api', f'repos/evilsocket/opensnitch/contents/{path}?ref={COMMIT}', '--jq', '.content'],
        capture_output=True, check=True).stdout
    import base64
    target.write_bytes(base64.b64decode(out))
    return target


def lines_of(path):
    return pathlib.Path(path).read_text().split('\n')


text = README.read_text()

# 1. The fenced quotations.
blocks = list(re.finditer(r'```[a-z]*\n(.*?)```', text, re.S))
quoted = 0
for block in blocks:
    body = block.group(1).split('\n')
    if not body or not body[0].startswith('# '):
        continue
    header = body[0][2:].strip()
    match = re.match(r'(?P<path>[^,]+), lines (?P<first>\d+) to (?P<last>\d+)', header)
    if match:
        path = match.group('path').strip()
        first = int(match.group('first'))
        last = int(match.group('last'))
        if path in UPSTREAM:
            source = fetch(path)
        else:
            source = HERE / path
        have = lines_of(source)[first - 1:last]
        want = body[1:]
        while want and not want[-1].strip():
            want.pop()
        position = 0
        ok = True
        for wanted in want:
            if wanted.strip() == '...':
                continue
            while position < len(have) and have[position].rstrip() != wanted.rstrip():
                position += 1
            if position == len(have):
                ok = False
                check(f'{path} lines {first} to {last} holds {wanted!r}', False, f'not found from line {first}')
                break
            position += 1
        if ok:
            check(f'{path} lines {first} to {last} hold the {len(want)} quoted lines', True)
        quoted += 1
        continue
    # A block that quotes a file of this folder: every line must appear in it.
    path = header.split(', ', 1)[0].strip()
    source = HERE / path
    if not source.exists():
        check(f'block header names a file: {header}', False, 'no such file')
        continue
    source_text = source.read_text()
    missing = [line for line in body[1:] if line.strip() and line.rstrip() not in source_text]
    check(f'{path} holds the {len([l for l in body[1:] if l.strip()])} quoted lines', not missing, str(missing[:2]))
    quoted += 1

check('every fenced block with a file header was checked', quoted >= 8, f'{quoted} blocks')

# 2. Inline quotations the prose makes, each with the line it claims.
inline = [
    ('.github/workflows/build_ebpf_modules.yml', 41, '            ref: ${{ matrix.tag }}'),
    ('utils/packaging/build_modules.sh', 62, 'llvm-strip -g ebpf_prog/modules/opensnitch*.o #remove debug info'),
    ('ebpf_prog/Makefile', 69, 'SRC := $(wildcard *.c)'),
    ('ebpf_prog/Makefile', 70, 'BIN := $(SRC:.c=.o)'),
    ('ebpf_prog/Makefile', 95, 'all: $(BIN)'),
    ('ebpf_prog/Makefile', 98, '\t$(CC) $(CFLAGS) -c $<'),
    ('ebpf_prog/Makefile', 101, '\t$(LLC) -march=bpf -mcpu=generic -filetype=obj -o $@ $<'),
    ('ebpf_prog/opensnitch-procs.c', 117, '#if defined(__arm__) || defined(__i386__) || defined(__aarch64__)'),
    ('ebpf_prog/opensnitch-procs.c', 118, '    bpf_ringbuf_output(&events, data, sizeof(*data), 0);'),
    ('ebpf_prog/opensnitch-procs.c', 119, '    return 0;'),
    ('ebpf_prog/opensnitch-procs.c', 120, '#endif'),
    ('ebpf_prog/opensnitch-procs.c', 182, '#if defined(__arm__) || defined(__i386__) || defined(__aarch64__)'),
    ('ebpf_prog/opensnitch-procs.c', 185, '#endif'),
]
for path, number, expected in inline:
    have = lines_of(fetch(path))[number - 1]
    check(f'{path}:{number} says what the README says it says', have.rstrip() == expected.rstrip(),
          f'have {have!r}')

# The release's guards, at the numbers the README names.
release = CLONE / 'opensnitch-procs.c.at-v1.8.0'
if not release.exists():
    out = subprocess.run(
        ['gh', 'api', 'repos/evilsocket/opensnitch/contents/ebpf_prog/opensnitch-procs.c?ref=v1.8.0',
         '--jq', '.content'], capture_output=True, check=True).stdout
    import base64
    release.write_bytes(base64.b64decode(out))
release_lines = lines_of(release)
for number in (136, 203):
    check(f'the release\'s opensnitch-procs.c:{number} is the aarch64 guard',
          release_lines[number - 1].strip() == '#if defined(__aarch64__)', release_lines[number - 1])
for first, last in ((136, 164), (203, 211)):
    check(f"the release's lines {first} to {last} are the aarch64 guard around one insert",
          release_lines[first - 1].strip() == '#if defined(__aarch64__)'
          and release_lines[last - 1].strip() == '#endif'
          and sum('bpf_map_update_elem(&execMap' in line for line in release_lines[first - 1:last]) == 1,
          f'{release_lines[first - 1]!r} ... {release_lines[last - 1]!r}')

# The record's own sentences this folder contradicts, at the lines it names.
record = HERE.parent / 'opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md'
record_lines = lines_of(record)
def section_of(heading_text):
    """The lines under one heading of the record, up to the next heading."""
    lines = record_lines
    for index, line in enumerate(lines):
        if line.strip() == heading_text:
            out = []
            for follow in lines[index + 1:]:
                if follow.startswith('#'):
                    break
                out.append(follow)
            return out
    return []

differs = section_of("### The release `v1.8.0`, and how its kernel program differs from the commit's")
check("the record's section on the release's difference exists and states the processor types",
      bool(differs) and any('aarch64' in line for line in differs), f'{len(differs)} lines')
check("the record states that arm, i386 and aarch64 all skip the insert at the commit",
      any('exec event to userspace and returns before the table insert' in line for line in differs),
      'sentence not found in that section')
check("the record states that only aarch64 skips it at the release",
      any('only aarch64 does' in line for line in differs), 'sentence not found in that section')
release_build = section_of("### The release's kernel programs do not build on a 7.0 kernel")
check("the record's section on the release's build exists",
      bool(release_build), f'{len(release_build)} lines')

# 2b. The kept logs of the matrix: one per cell, and what they carry.
matrix_logs = sorted((HERE / 'one-log-per-build-cell').glob('cell-*.txt'))
check('one log per matrix cell', len(matrix_logs) == 48, f'{len(matrix_logs)} logs')
constant_warnings = set()
for log in matrix_logs:
    body = log.read_text()
    warnings = [l.split('warning: ', 1)[1] for l in body.split('\n') if ': warning:' in l]
    if 'loongarch64' not in log.name:
        constant_warnings.update(warnings)
        check(f'{log.name} reports exactly two warnings', len(warnings) == 2, str(len(warnings)))
check('every warning of the 42 building cells is one of two kernel-header warnings',
      len(constant_warnings) == 2 and all('leaves the object uninitialized' in w for w in constant_warnings),
      str(constant_warnings))
loongarch_warnings = set()
for log in matrix_logs:
    if 'loongarch64' in log.name:
        loongarch_warnings.update(l.split('warning: ', 1)[1] for l in log.read_text().split('\n') if ': warning:' in l)
check('the six loongarch64 cells\' warnings are all -Warray-bounds of kernel headers',
      bool(loongarch_warnings) and all('-Warray-bounds' in w for w in loongarch_warnings),
      str(loongarch_warnings))
named_program = [log.name for log in matrix_logs
                 if re.search(r'opensnitch-procs\.c:\d+:\d+: (warning|error)', log.read_text())]
check('no matrix log carries a warning or an error that names opensnitch-procs.c',
      not named_program, str(named_program))

# 3. The counts the README states, recomputed.
import csv

cells = list(csv.DictReader(open(HERE / 'one-line-per-cell.tsv'), delimiter='\t'))
check('the matrix has 48 cells', len(cells) == 48, str(len(cells)))
check('every tag was built in 8 processor types, in both files',
      {(r['tag'], r['variant']) for r in cells} ==
      {(t, v) for t in ('v1.7.2', 'v1.8.0', 'master') for v in ('stock', 'patched')}
      and len({r['cell'] for r in cells}) == 8,
      f'{len({r["cell"] for r in cells})} processor types')

by_key = {(r['tag'], r['variant'], r['cell']): r for r in cells}
same_exit = []
for tag in ('v1.7.2', 'v1.8.0', 'master'):
    for cell in {r['cell'] for r in cells}:
        stock = by_key[(tag, 'stock', cell)]
        patched = by_key[(tag, 'patched', cell)]
        same_exit.append((tag, cell, stock['exit'], patched['exit'], stock['warnings'], patched['warnings']))
check('every cell answers the same exit status and the same warning count for both files',
      all(s[2] == s[3] and s[4] == s[5] for s in same_exit),
      str([s for s in same_exit if not (s[2] == s[3] and s[4] == s[5])]))
building = [s for s in same_exit if s[2] == '0']
check('seven processor types build in every tag, for both files', len(building) == 21, str(len(building)))
check('every building cell reports 2 warnings',
      all(s[4] == '2' for s in building), str({s[4] for s in building}))
check('every cell that does not build is loongarch64, with 6 errors',
      all(s[1] == 'loongarch64' for s in same_exit if s[2] != '0')
      and all(by_key[(t, v, 'loongarch64')]['errors'] == '6'
              for t in ('v1.7.2', 'v1.8.0', 'master') for v in ('stock', 'patched')),
      'a cell other than loongarch64 failed')

built = []
arms = {}
for name in ('cells-archonly.tsv', 'cells-macro.tsv', 'cells-flags-only.tsv'):
    arms[name] = list(csv.DictReader(open(HERE / 'the-arms-that-are-not-cells' / name), delimiter='\t'))
# The flags-only arms' runner wrote no exit column: its own line in the log holds that,
# and the row holds what it counted.
built = [r for r in arms['cells-flags-only.tsv'] if r['warnings'] and r['errors']]
check('the ARCH-only arms are 18 and every one exits 2',
      len(arms['cells-archonly.tsv']) == 18 and all(r['exit'] == '2' for r in arms['cells-archonly.tsv']),
      str(len(arms['cells-archonly.tsv'])))
check('the macro arms are 18 and every one exits 2',
      len(arms['cells-macro.tsv']) == 18 and all(r['exit'] == '2' for r in arms['cells-macro.tsv']),
      str(len(arms['cells-macro.tsv'])))
check('the flags-only arms are 6 and every build among them succeeds',
      len(arms['cells-flags-only.tsv']) == 6
      and bool(built) and all(r['errors'] == '0' for r in built),
      f"{len(arms['cells-flags-only.tsv'])} rows, exit column {'absent' if arms['cells-flags-only.tsv'] and 'exit' not in arms['cells-flags-only.tsv'][0] else 'present'}")

arch_only_errors = {}
for row in arms['cells-archonly.tsv']:
    arch_only_errors.setdefault(row['cell'], set()).add(row['errors'])
check('the ARCH-only arms fail with 19, 19 and 4 errors',
      arch_only_errors == {'archonly-arm': {'19'}, 'archonly-arm64': {'19'}, 'archonly-x86': {'4'}},
      str(arch_only_errors))

macro_errors = {}
for row in arms['cells-macro.tsv']:
    macro_errors.setdefault(row['cell'], set()).add(row['errors'])
check('the macro arms fail with 19, 2, and 19 or 1 at aarch64',
      macro_errors == {'macro-arm': {'19'}, 'macro-i386': {'2'}, 'macro-aarch64': {'19', '1'}},
      str(macro_errors))
check('aarch64 at master reports one error and at both tags nineteen',
      {(r['tag'], r['errors']) for r in arms['cells-macro.tsv'] if r['cell'] == 'macro-aarch64'}
      == {('v1.7.2', '19'), ('v1.8.0', '19'), ('master', '1')},
      str({(r['tag'], r['errors']) for r in arms['cells-macro.tsv'] if r['cell'] == 'macro-aarch64'}))

readings = [r for r in csv.DictReader(
    (line for line in (HERE / 'which-branches-each-cell-compiled.tsv').read_text().split('\n')
     if not line.startswith('#')), delimiter='\t')]
check('the compile reading has 36 rows', len(readings) == 36, str(len(readings)))
release_aarch64 = [r for r in readings
                   if r['processor_type'] == 'aarch64' and r['tag'] in ('v1.7.2', 'v1.8.0')]
check('both release tags compile no insert at aarch64',
      release_aarch64 and all(r['inserts_compiled'] == '0' for r in release_aarch64),
      str([(r['tag'], r['variant'], r['inserts_compiled']) for r in release_aarch64]))
check('every patched row at master has 4 uses of the key helper',
      all(r['exec_key_uses'] == '4' for r in readings if r['tag'] == 'master' and r['variant'] == 'patched'),
      'a master patched row does not')

# 4. The masking rule: no dotted address and no machine label in any file but this script,
# which holds the two words it looks for and nothing else.
LABEL = 'mvm-' + 'xp' + '-matrix'
for path in HERE.rglob('*'):
    if not path.is_file() or path.name == 'check-the-quotations.py':
        continue
    body = path.read_text(errors='replace')
    check(f'{path.relative_to(HERE)} holds no dotted address',
          re.search(r'(\d{1,3}\.){3}\d{1,3}', body) is None, 'found one')
    check(f'{path.relative_to(HERE)} holds no machine label',
          LABEL not in body, 'found one')

print()
if failures:
    print(f'{len(failures)} checks failed')
    sys.exit(1)
print('every check holds')
