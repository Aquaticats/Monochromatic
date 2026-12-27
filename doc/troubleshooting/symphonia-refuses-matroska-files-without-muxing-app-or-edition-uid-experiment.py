"""Build invented WebM and Matroska fixtures and exercise Symphonia 0.6.1."""

import shutil
import subprocess
from pathlib import Path

ROOT = Path("/root/symphonia-mkv-repro")
REPO = Path.cwd()
VOID = REPO / "doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py"
RUST = REPO / "doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-repro.rs"


def run(args, cwd=None):
    print(f"$ {' '.join(str(arg) for arg in args)}")
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    if result.stdout:
        print(result.stdout.rstrip())
    if result.stderr:
        print(result.stderr.rstrip())
    print(f"[exit {result.returncode}]")
    return result


def probe_and_ffprobe(path):
    run(["ffprobe", "-v", "error", "-show_entries",
         "format=format_name,duration:stream=codec_type,codec_name", "-of", "compact", str(path)])
    run([str(ROOT / "target/release/mkv-missing-elements-repro"), path.suffix.lstrip("."), str(path)])


def make_python_file(name, text):
    (ROOT / name).write_text(text)


def main():
    if ROOT.exists():
        shutil.rmtree(ROOT)
    ROOT.mkdir(parents=True)
    print("=== versions")
    for tool, args in [
        ("ffmpeg", ["ffmpeg", "-version"]),
        ("ffprobe", ["ffprobe", "-version"]),
        ("mkvmerge", ["mkvmerge", "--version"]),
        ("mkvpropedit", ["mkvpropedit", "--version"]),
        ("rustc", ["rustc", "--version"]),
        ("cargo", ["cargo", "--version"]),
        ("python3", ["python3", "--version"]),
    ]:
        result = run(args)
        print(f"{tool}: {result.stdout.splitlines()[0] if result.stdout else 'missing'}")

    make_python_file("attachment-a.txt", "invented attachment alpha\n")
    make_python_file("attachment-b.txt", "invented attachment beta\n")
    make_python_file("chapters.xml", """<?xml version="1.0" encoding="UTF-8"?>
<Chapters>
  <EditionEntry>
    <EditionUID>42</EditionUID>
    <ChapterAtom>
      <ChapterUID>7</ChapterUID>
      <ChapterTimeStart>00:00:00.000000000</ChapterTimeStart>
      <ChapterDisplay>
        <ChapterString>Invented chapter</ChapterString>
        <ChapterLanguage>eng</ChapterLanguage>
      </ChapterDisplay>
    </ChapterAtom>
  </EditionEntry>
</Chapters>
""")
    make_python_file("tags.xml", """<?xml version="1.0" encoding="UTF-8"?>
<Tags>
  <Tag>
    <Targets>
      <TargetTypeValue>50</TargetTypeValue>
    </Targets>
    <Simple>
      <Name>TITLE</Name>
      <String>Invented title</String>
    </Simple>
  </Tag>
</Tags>
""")

    print("=== make base WebM (VP9 + Opus)")
    run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
         "-f", "lavfi", "-i", "testsrc2=size=160x120:rate=10:duration=1",
         "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=1",
         "-c:v", "libvpx-vp9", "-b:v", "50k", "-c:a", "libopus", "-shortest",
         str(ROOT / "base.webm")])
    print("=== make base Matroska (Vorbis + 2 attachments + chapters + tags)")
    run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
         "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=44100:duration=1",
         "-c:a", "libvorbis", str(ROOT / "vorbis.ogg")])
    run(["mkvmerge", "--output", str(ROOT / "base.mkv"),
         "--chapters", str(ROOT / "chapters.xml"),
         "--global-tags", str(ROOT / "tags.xml"),
         "--attach-file", str(ROOT / "attachment-a.txt"),
         "--attach-file", str(ROOT / "attachment-b.txt"),
         str(ROOT / "vorbis.ogg")])

    print("=== element lists")
    for name in ["base.webm", "base.mkv"]:
        print(f"--- {name}")
        run(["python3", str(VOID), str(ROOT / name), "list"])

    print("=== build Rust repro")
    make_python_file("Cargo.toml", """[package]
name = "mkv-missing-elements-repro"
version = "0.0.0"
edition = "2021"

[dependencies]
symphonia = { version = "=0.6.1", default-features = false, features = ["mkv"] }
""")
    (ROOT / "src").mkdir()
    shutil.copy(RUST, ROOT / "src/main.rs")
    run(["cargo", "build", "--release", "--quiet"], cwd=ROOT)

    print("=== control probes")
    for name in ["base.webm", "base.mkv"]:
        probe_and_ffprobe(ROOT / name)
        run([str(ROOT / "target/release/mkv-missing-elements-repro"), "-", str(ROOT / name)])

    cases_webm = [
        ("broken-muxing.webm", ["4D80"]),
        ("broken-writing.webm", ["5741"]),
        ("broken-both-apps.webm", ["4D80", "5741"]),
        ("broken-track-uid.webm", ["73C5"]),
        ("broken-track-number.webm", ["D7"]),
        ("broken-codec-id.webm", ["86"]),
        ("broken-video-width.webm", ["B0"]),
        ("broken-video-height.webm", ["BA"]),
    ]
    cases_mkv = [
        ("broken-edition-uid.mkv", ["45BC"]),
        ("broken-seek-id.mkv", ["53AB"]),
        ("broken-seek-pos.mkv", ["53AC"]),
        ("broken-cue-time.mkv", ["B3"]),
        ("broken-cue-positions.mkv", ["B7"]),
        ("broken-cue-track.mkv", ["F7"]),
        ("broken-cue-cluster-pos.mkv", ["F1"]),
        ("broken-tag-name.mkv", ["45A3"]),
        ("broken-attachment-uid.mkv", ["46AE"]),
        ("broken-attachment-name.mkv", ["466E"]),
        ("broken-attachment-media-type.mkv", ["4660"]),
        ("broken-attachment-data.mkv", ["465C"]),
        ("broken-chapter-uid.mkv", ["73C4"]),
        ("broken-chapter-start.mkv", ["91"]),
        ("broken-chapter-display-name.mkv", ["85"]),
        ("broken-track-uid.mkv", ["73C5"]),
        ("broken-track-number.mkv", ["D7"]),
        ("broken-codec-id.mkv", ["86"]),
    ]

    made = []
    print("=== make broken variants")
    for base, cases in [("base.webm", cases_webm), ("base.mkv", cases_mkv)]:
        for name, ids in cases:
            target = ROOT / name
            print(f"--- {name} ({','.join(ids)})")
            result = run(["python3", str(VOID), str(ROOT / base), str(target), *ids])
            if result.returncode == 0:
                made.append(target)

    print("=== probe broken variants")
    for path in made:
        print(f"--- {path.name}")
        probe_and_ffprobe(path)

    print("=== no-hint check on primary cases")
    for name in ["broken-muxing.webm", "broken-edition-uid.mkv"]:
        path = ROOT / name
        if path.exists():
            run([str(ROOT / "target/release/mkv-missing-elements-repro"), "-", str(path)])

    def compare_details(path):
        run(["ffprobe", "-v", "error", "-show_entries",
             "format_tags:stream=index,codec_type,codec_name:stream_tags:chapter=start_time:chapter_tags",
             "-of", "compact", str(path)])
        run(["ffmpeg", "-v", "error", "-i", str(path), "-map", "0:a:0", "-f", "md5", "-"])

    print("=== details before workarounds")
    for name in ["base.webm", "broken-muxing.webm", "base.mkv", "broken-edition-uid.mkv"]:
        path = ROOT / name
        if path.exists():
            print(f"--- {name}")
            compare_details(path)

    print("=== workaround: ffmpeg remux")
    for name, out in [
        ("broken-muxing.webm", "remux-ffmpeg.webm"),
        ("broken-both-apps.webm", "remux-ffmpeg-both.webm"),
        ("broken-edition-uid.mkv", "remux-ffmpeg.mkv"),
    ]:
        source = ROOT / name
        if not source.exists():
            continue
        destination = ROOT / out
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
             "-i", str(source), "-map", "0", "-codec", "copy", str(destination)])
        if destination.exists():
            print(f"--- {out}")
            probe_and_ffprobe(destination)
            compare_details(destination)
            run(["python3", str(VOID), str(destination), "list"])

    print("=== workaround: mkvpropedit")
    for source, args in [
        ("broken-muxing.webm", ["--edit", "info", "--set", "muxing-application=InventedMuxer"]),
        ("broken-writing.webm", ["--edit", "info", "--set", "writing-application=InventedWriter"]),
        ("broken-both-apps.webm", ["--edit", "info", "--set", "muxing-application=InventedMuxer", "--set", "writing-application=InventedWriter"]),
        ("broken-edition-uid.mkv", ["--chapters", str(ROOT / "chapters.xml")]),
        ("broken-edition-uid.mkv", ["--chapters", ""]),
    ]:
        source = ROOT / source
        if not source.exists():
            continue
        copy = ROOT / ("propedit-" + source.name)
        shutil.copy(source, copy)
        print(f"--- mkvpropedit {copy.name} {' '.join(args)}")
        result = run(["mkvpropedit", str(copy), *args])
        if result.returncode == 0:
            probe_and_ffprobe(copy)
            compare_details(copy)
            run(["python3", str(VOID), str(copy), "list"])


if __name__ == "__main__":
    main()
