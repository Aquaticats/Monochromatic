from pathlib import Path
import sys

path = Path(sys.argv[1])
labels = {}
names = {}
cases = 0
for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
    if not line or line.startswith("#"):
        continue
    parts = line.split("\t")
    if len(parts) < 3:
        print(f"line {number}: fewer than three columns: {line!r}")
        sys.exit(1)
    label, name, note = parts[0], parts[1], parts[2]
    if label in labels:
        print(f"line {number}: duplicate label {label} (first line {labels[label]})")
        sys.exit(1)
    if name in names:
        print(f"line {number}: duplicate name {name!r} (first line {names[name]})")
        sys.exit(1)
    if "\t" in name or "\n" in name or "\r" in name:
        print(f"line {number}: name holds a tab or line break")
        sys.exit(1)
    labels[label] = number
    names[name] = number
    cases += 1
print(f"hard cases: {cases}; unique labels: {len(labels)}; unique names: {len(names)}")
