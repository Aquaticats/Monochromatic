import re, sys, collections
variant, windows = '', []
for line in open(sys.argv[1], errors='replace'):
    if line.startswith('VARIANT '): variant = line[8:].strip()
    m = re.match(r'WINDOW (\S+) Instant \{ tv_sec: (\d+), tv_nsec: (\d+) \} (\d+)', line)
    if m:
        start = int(m[2]) + int(m[3]) / 1e9
        windows.append((variant, start, start + int(m[4]) / 1e9))
pattern = re.compile(r'^\s*(.+?)\s+(-?\d+)/(-?\d+)\s+\[(\d+)\]\s+([\d.]+):\s+sched:(\w+):\s+(.*)$')
runs, waits, woken, running, shown = [], [], {}, {}, 0
for line in open(sys.argv[2], errors='replace'):
    m = pattern.match(line)
    if not m: continue
    event, trace, at, cpu = m[6], m[7], float(m[5]), int(m[4])
    if shown < 6: print('SAMPLE', line.rstrip()[:220]); shown += 1
    if event == 'sched_waking':
        w = re.search(r'pid=(\d+)', trace)
        if w: woken.setdefault(int(w[1]), at)
    if event == 'sched_switch':
        w = re.search(r'prev_comm=(.*?) prev_pid=(\d+).*==> next_comm=(.*?) next_pid=(\d+)', trace) or re.search(r'^(.*?):(\d+) \[\d+\].*==> (.*?):(\d+) \[', trace)
        if not w: continue
        prev_pid, next_comm, next_pid = int(w[2]), w[3], int(w[4])
        if cpu in running:
            comm, pid, since = running.pop(cpu)
            runs.append((comm, pid, since, at, cpu))
        if next_pid != 0:
            running[cpu] = (next_comm, next_pid, at)
            if next_pid in woken: waits.append((next_comm, woken[next_pid], at))
        woken.pop(next_pid, None)
print('events parsed: runs', len(runs), 'waits', len(waits), 'windows', len(windows))
def group(comm):
    for name in ('async-prompt', 'fish', 'date', 'mkfifo', 'sh', 'git', 'how_fast', 'swapper'):
        if comm.startswith(name): return name
    return 'other'
runs.sort(key=lambda r: r[2]); waits.sort(key=lambda r: r[1])
import bisect
run_starts = [r[2] for r in runs]; wait_starts = [w[1] for w in waits]
totals = collections.OrderedDict()
for variant, start, end in windows:
    entry = totals.setdefault(variant, {'n': 0, 'took': [], 'cpu': collections.Counter(), 'wait': collections.Counter()})
    entry['n'] += 1; entry['took'].append((end - start) * 1000)
    for index in range(max(0, bisect.bisect_left(run_starts, start - 0.5)), bisect.bisect_right(run_starts, end)):
        comm, pid, since, until, cpu = runs[index]
        overlap = min(until, end) - max(since, start)
        if overlap > 0: entry['cpu'][group(comm)] += overlap * 1000
    for index in range(max(0, bisect.bisect_left(wait_starts, start - 0.5)), bisect.bisect_right(wait_starts, end)):
        comm, since, until = waits[index]
        overlap = min(until, end) - max(since, start)
        if overlap > 0: entry['wait'][group(comm)] += overlap * 1000
for variant, entry in totals.items():
    took = sorted(entry['took']); n = entry['n']
    print(f"SUMMARY {variant}: {n} turns, took median {took[n // 2]:.1f} ms")
    print('  on a processor, ms per turn:', ' '.join(f'{k}={v / n:.2f}' for k, v in entry['cpu'].most_common()))
    print('  woken but not yet running, ms per turn:', ' '.join(f'{k}={v / n:.2f}' for k, v in entry['wait'].most_common()))
# Processor time of each whole run of a short program, by the variant whose window it started in.
spent = collections.defaultdict(float); first = {}; name = {}
for comm, pid, since, until, cpu in runs:
    spent[pid] += until - since; first.setdefault(pid, since); name[pid] = comm
starts = [w[1] for w in windows]
per = collections.defaultdict(list)
for pid, comm in name.items():
    if group(comm) not in ('async-prompt', 'date', 'mkfifo'): continue
    index = bisect.bisect_right(starts, first[pid]) - 1
    if index >= 0 and first[pid] <= windows[index][2]:
        per[(windows[index][0], group(comm))].append(spent[pid] * 1000)
for key, values in per.items():
    values.sort()
    print(f"PROGRAM {key[0]} | {key[1]}: {len(values)} processes, median {values[len(values) // 2]:.2f} ms on a processor")
