import datetime
import sys

path = sys.argv[1]
for line in sys.stdin:
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="milliseconds")
    with open(path, "a", encoding="utf-8") as out:
        out.write(f"{stamp} {line}")
    sys.stdout.flush()
