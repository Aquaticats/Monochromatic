import collections
import re
import sys


def counts(path):
    c = collections.Counter()
    for line in open(path):
        m = re.match(r"\d+\s+(\w+)\(", line)
        if not m:
            continue
        name = m.group(1)
        if name in ("open", "openat", "openat2", "creat"):
            kind = "opens"
        elif name in ("stat", "lstat", "newfstatat", "statx", "fstat"):
            kind = "stats"
        elif name in ("fsync", "fdatasync", "syncfs", "sync_file_range"):
            kind = "syncs"
        elif name in ("execve", "execveat"):
            kind = "execs"
        elif name.startswith("getdents"):
            kind = "listings"
        else:
            continue
        q = re.search(r'"((?:[^"\\]|\\.)*)"', line)
        if q:
            p = q.group(1)
        else:
            d = re.search(r"<([^>]*)>", line)
            p = d.group(1) if d else "<none>"
        c[(kind, p)] += 1
    return c


a = counts(sys.argv[1])
b = counts(sys.argv[2])
diff = []
for k in set(a) | set(b):
    d = b[k] - a[k]
    if d:
        diff.append((abs(d), d, k))
print("totals", sorted({k[0]: sum(v for kk, v in b.items() if kk[0] == k[0]) for k in b}))
for line in sorted(diff, reverse=True)[:60]:
    print(line[0], line[1], line[2][0], line[2][1])
