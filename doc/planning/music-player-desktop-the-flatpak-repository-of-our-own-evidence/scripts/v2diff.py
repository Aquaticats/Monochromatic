#!/usr/bin/env python3
import sys

def read(path):
    out = {}
    for line in open(path, encoding='utf-8'):
        p, s = line.rstrip('\n').split('\t')
        out[p] = int(s)
    return out

v1 = read('/root/report/v1-files.txt')
v2 = read('/root/report/v2-files.txt')
new = sorted(k for k in v2 if k not in v1)
gone = sorted(k for k in v1 if k not in v2)
changed = sorted(k for k in v2 if k in v1 and v2[k] != v1[k])
print(f'v1 files: {len(v1)} bytes: {sum(v1.values())}')
print(f'v2 files: {len(v2)} bytes: {sum(v2.values())}')
print(f'new files: {len(new)} new bytes: {sum(v2[k] for k in new)}')
print(f'changed files: {len(changed)} size delta: {sum(v2[k] - v1[k] for k in changed)}')
print(f'gone files: {len(gone)}')
print('\nNEW FILES:')
for k in new:
    print(f'{v2[k]}\t{k}')
print('\nCHANGED FILES:')
for k in changed:
    print(f'{v1[k]}\t{v2[k]}\t{v2[k]-v1[k]}\t{k}')
print('\nGONE FILES:')
for k in gone:
    print(f'{v1[k]}\t{k}')

cats = {}
for k in new:
    if k.startswith('objects/'):
        c = 'objects'
    elif k.startswith('deltas/'):
        c = 'deltas'
    elif k.startswith('delta-indexes/'):
        c = 'delta-indexes'
    elif k.startswith('summaries/'):
        c = 'summaries'
    else:
        c = 'other'
    cnt, size = cats.get(c, (0, 0))
    cats[c] = (cnt + 1, size + v2[k])
print('\nNEW BY CATEGORY:')
for c in sorted(cats):
    print(f'{c}\t{cats[c][0]} files\t{cats[c][1]} bytes')
