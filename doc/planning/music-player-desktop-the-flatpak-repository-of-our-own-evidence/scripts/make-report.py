#!/usr/bin/env python3
import os, re, json
base = '/root/report'
files = [
    'remote-add-v1.access.log', 'run-v1.access.log', 'update-v2.log',
    'update-v3-overlap.log', 'update-v4-b-only.log', 'safe-half.log',
    'half-a.log', 'half-b.log', 'wrongkey.access.log', 'wrongkey-after.access.log',
    'short-truncated-after.access.log', 'short-restored.access.log',
    'update-repo-missing.log',
]
pat = re.compile(r'^\S+ \[[^\]]+\] "(\S+) (\S+) HTTP/[^"]+" (\d+) (\d+) range="([^"]*)" ua="([^"]*)"')
for name in files:
    p = os.path.join(base, name)
    if not os.path.exists(p):
        continue
    lines = [l for l in open(p, encoding='utf-8', errors='replace') if l.strip()]
    total = 0
    ok = 0
    statuses = {}
    paths = []
    for l in lines:
        m = pat.match(l)
        if not m:
            continue
        method, path, status, size, rng, ua = m.groups()
        status = int(status)
        size = int(size)
        total += size
        statuses[status] = statuses.get(status, 0) + 1
        if status == 200:
            ok += size
        paths.append((method, path, status, size))
    print(f'=== {name}: requests={len(paths)} bytes_sent_all={total} bytes_sent_200={ok} statuses={statuses}')
    for method, path, status, size in paths:
        print(f'  {status} {size:>9} {method} {path}')

print('\n=== v1/v2 repo summary')
print(open(os.path.join(base, 'v1-file-count.txt')).read().strip(), 'files')
print(open(os.path.join(base, 'v1-du-bytes.txt')).read().strip())
print(open(os.path.join(base, 'v2-file-count.txt')).read().strip(), 'files')
print(open(os.path.join(base, 'v2-du-bytes.txt')).read().strip())
