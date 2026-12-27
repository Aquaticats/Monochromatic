#!/usr/bin/env python3
# Regenerates the companion 32-bit FLAC fixture from invented audio.
# The fixture is loud (0.85 full scale), has independent noise on the two
# channels, and forces MID_SIDE stereo with flac 1.4.3.

import math
import random
import struct
import subprocess
import tempfile
from pathlib import Path

SAMPLE_RATE = 44100
SECONDS = 0.12
AMPLITUDE = 0.85
NOISE = 0.06
SEED = 7
FULL_SCALE = 2147483647


def main() -> None:
    out = Path(__file__).with_suffix(".flac")
    rng = random.Random(SEED)
    count = int(SAMPLE_RATE * SECONDS)
    raw = bytearray()
    for i in range(count):
        t = i / SAMPLE_RATE
        common = AMPLITUDE * math.sin(2 * math.pi * 200 * t)
        left = int(FULL_SCALE * (common + NOISE * (rng.random() * 2 - 1)))
        right = int(FULL_SCALE * (common + NOISE * (rng.random() * 2 - 1)))
        left = max(-FULL_SCALE - 1, min(FULL_SCALE, left))
        right = max(-FULL_SCALE - 1, min(FULL_SCALE, right))
        raw.extend(struct.pack("<ii", left, right))

    with tempfile.TemporaryDirectory() as folder:
        raw_path = Path(folder) / "invented-32bit-midside.raw"
        raw_path.write_bytes(raw)
        subprocess.run(
            [
                "flac",
                "-8",
                "-f",
                "-s",
                "--force-raw-format",
                "--endian=little",
                "--sign=signed",
                "--channels=2",
                "--bps=32",
                "--sample-rate=44100",
                "--mid-side",
                "-o",
                str(out),
                str(raw_path),
            ],
            check=True,
        )


if __name__ == "__main__":
    main()
