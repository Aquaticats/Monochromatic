"""List EBML elements, or void named element IDs without changing file layout."""

import sys
from collections import Counter

MASTER_IDS = {
    0x1A45DFA3,  # EBML
    0x18538067,  # Segment
    0x114D9B74,  # SeekHead
    0x4DBB,      # Seek
    0x1549A966,  # Info
    0x1654AE6B,  # Tracks
    0xAE,        # TrackEntry
    0xE0,        # Video
    0xE1,        # Audio
    0x1C53BB6B,  # Cues
    0xBB,        # CuePoint
    0xB7,        # CueTrackPositions
    0x1F43B675,  # Cluster
    0xA0,        # BlockGroup
    0x75A1,      # BlockAdditions
    0x1941A469,  # Attachments
    0x61A7,      # AttachedFile
    0x1043A770,  # Chapters
    0x45B9,      # EditionEntry
    0x4520,      # EditionDisplay
    0xB6,        # ChapterAtom
    0x80,        # ChapterDisplay
    0x1254C367,  # Tags
    0x7373,      # Tag
    0x63C0,      # Targets
    0x67C8,      # SimpleTag
    0x6240,      # ContentEncodings
    0x6D80,      # ContentEncoding
    0x55B0,      # Colour
}

NAMES = {
    0x1A45DFA3: "EBML",
    0x18538067: "Segment",
    0x114D9B74: "SeekHead",
    0x4DBB: "Seek",
    0x53AB: "SeekID",
    0x53AC: "SeekPosition",
    0x1549A966: "Info",
    0x4D80: "MuxingApp",
    0x5741: "WritingApp",
    0x1654AE6B: "Tracks",
    0xAE: "TrackEntry",
    0xD7: "TrackNumber",
    0x73C5: "TrackUID",
    0x86: "CodecID",
    0xE0: "Video",
    0xE1: "Audio",
    0xB0: "PixelWidth",
    0xBA: "PixelHeight",
    0x1C53BB6B: "Cues",
    0xBB: "CuePoint",
    0xB3: "CueTime",
    0xB7: "CueTrackPositions",
    0xF7: "CueTrack",
    0xF1: "CueClusterPosition",
    0x1941A469: "Attachments",
    0x61A7: "AttachedFile",
    0x46AE: "FileUID",
    0x466E: "FileName",
    0x4660: "FileMediaType",
    0x465C: "FileData",
    0x1043A770: "Chapters",
    0x45B9: "EditionEntry",
    0x45BC: "EditionUID",
    0x4520: "EditionDisplay",
    0x4521: "EditionString",
    0xB6: "ChapterAtom",
    0x73C4: "ChapterUID",
    0x91: "ChapterTimeStart",
    0x80: "ChapterDisplay",
    0x85: "ChapString",
    0x1254C367: "Tags",
    0x7373: "Tag",
    0x67C8: "SimpleTag",
    0x45A3: "TagName",
}


def read_id(data, pos):
    first = data[pos]
    mask = 0x80
    length = 1
    while length <= 8 and not (first & mask):
        mask >>= 1
        length += 1
    if length > 8 or pos + length > len(data):
        raise ValueError(f"bad element id at {pos}")
    value = 0
    for byte in data[pos:pos + length]:
        value = (value << 8) | byte
    return value, length


def read_size(data, pos):
    first = data[pos]
    mask = 0x80
    length = 1
    while length <= 8 and not (first & mask):
        mask >>= 1
        length += 1
    if length > 8 or pos + length > len(data):
        raise ValueError(f"bad element size at {pos}")
    value = first & (mask - 1)
    for byte in data[pos + 1:pos + length]:
        value = (value << 8) | byte
    unknown = value == (1 << (7 * length)) - 1
    return value, length, unknown


def encode_size(value):
    for length in range(1, 9):
        if value <= (1 << (7 * length)) - 2:
            return ((1 << (7 * length)) | value).to_bytes(length, "big")
    raise ValueError(f"size too large: {value}")


def void_bytes(total):
    for header_length in range(1, 9):
        payload = total - (1 + header_length)
        if 0 <= payload <= (1 << (7 * header_length)) - 2:
            return b"\xec" + encode_size(payload) + bytes(payload)
    raise ValueError(f"element too small to void: {total}")


def walk(data, start, end, targets, counts, voided):
    pos = start
    while pos < end:
        element_id, id_length = read_id(data, pos)
        size, size_length, unknown = read_size(data, pos + id_length)
        data_start = pos + id_length + size_length
        element_end = end if unknown else data_start + size
        if element_end > end or element_end < data_start:
            raise ValueError(f"element 0x{element_id:x} at {pos} overruns parent")
        counts[element_id] += 1
        if element_id in targets:
            replacement = void_bytes(element_end - pos)
            data[pos:element_end] = replacement
            voided[element_id] += 1
        elif element_id in MASTER_IDS:
            walk(data, data_start, element_end, targets, counts, voided)
        pos = element_end


def main():
    if len(sys.argv) < 3:
        raise SystemExit("usage: void-element.py <file> list | <output> <hex-id>...")
    source = sys.argv[1]
    data = bytearray(open(source, "rb").read())
    counts = Counter()
    voided = Counter()

    if sys.argv[2] == "list":
        walk(data, 0, len(data), set(), counts, voided)
        for element_id, count in sorted(counts.items()):
            name = NAMES.get(element_id, "?")
            print(f"0x{element_id:x} {name} {count}")
        return

    targets = {int(value, 16) for value in sys.argv[3:]}
    walk(data, 0, len(data), targets, counts, voided)
    missing = targets - set(voided)
    if missing:
        raise SystemExit(
            "element not found: " + ", ".join(f"0x{element_id:x}" for element_id in sorted(missing))
        )
    open(sys.argv[2], "wb").write(data)
    for element_id in sorted(voided):
        name = NAMES.get(element_id, "?")
        print(f"voided 0x{element_id:x} {name} count={voided[element_id]}")


if __name__ == "__main__":
    main()
