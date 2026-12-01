#!/usr/bin/env python3
"""Write the three sentences a person reads, as the code holds them.

Each sentence is a Rust string literal. This script strips the literal's own
indentation, its opening and closing quotes, and the trailing backslash a
continued literal carries, so the sentence stands as the program prints it.
It then prints, for each sentence, the number of lines of its own file that
hold the stripped sentence whole, which must be 1.
"""

import sys

SENTENCES = [
    (
        "src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs",
        305,
        "the stop an unmount that did not prove the clone absent takes",
    ),
    (
        "src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs",
        296,
        "the stop an act that could not end every holder takes",
    ),
    (
        "src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs",
        227,
        "the stop a read before a destroy takes",
    ),
]


def stripped(line):
    text = line.strip()
    if text.startswith('"'):
        text = text[1:]
    if text.endswith('",'):
        text = text[:-2]
    elif text.endswith('"'):
        text = text[:-1]
    if text.endswith("\\n\\"):
        text = text[:-3]
    return text


def main(argv):
    if len(argv) != 2:
        print("usage: write-the-sentences-a-person-reads.py <package folder>")
        return 2
    package = argv[1]
    print(
        "The three sentences a person reads, as the code holds them, with the"
    )
    print("indentation, the opening and closing quotes of the literal and the")
    print("trailing backslash of a continued literal stripped, so each sentence")
    print("stands as the program prints it. Paths are relative to package/git-policy/cli.")
    print("Written 2026-11-30 from HEAD b2a3330e14 by this script, beside the file it writes.")
    print()
    for number, (path, line_number, what) in enumerate(SENTENCES, start=1):
        with open(f"{package}/{path}", encoding="utf-8") as handle:
            lines = handle.read().splitlines()
        text = stripped(lines[line_number - 1])
        held = sum(1 for row in lines if text in row)
        print(f"{number}. {path}, its line {line_number}, {what}:")
        print(text)
        print(f"   lines of that file holding it whole: {held}")
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
