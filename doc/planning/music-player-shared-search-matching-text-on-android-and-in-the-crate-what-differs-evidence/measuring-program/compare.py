from __future__ import annotations

import hashlib
import sys
from pathlib import Path

CATEGORY_NAMES = {
    0: "UNASSIGNED",
    1: "UPPERCASE_LETTER",
    2: "LOWERCASE_LETTER",
    3: "TITLECASE_LETTER",
    4: "MODIFIER_LETTER",
    5: "OTHER_LETTER",
    6: "NON_SPACING_MARK",
    7: "ENCLOSING_MARK",
    8: "COMBINING_SPACING_MARK",
    9: "DECIMAL_DIGIT_NUMBER",
    10: "LETTER_NUMBER",
    11: "OTHER_NUMBER",
    12: "SPACE_SEPARATOR",
    13: "LINE_SEPARATOR",
    14: "PARAGRAPH_SEPARATOR",
    15: "CONTROL",
    16: "FORMAT",
    17: "PRIVATE_USE",
    18: "SURROGATE",
    19: "DASH_PUNCTUATION",
    20: "START_PUNCTUATION",
    21: "END_PUNCTUATION",
    22: "CONNECTOR_PUNCTUATION",
    23: "OTHER_PUNCTUATION",
    24: "MATH_SYMBOL",
    25: "CURRENCY_SYMBOL",
    26: "MODIFIER_SYMBOL",
    27: "OTHER_SYMBOL",
    28: "INITIAL_QUOTE_PUNCTUATION",
    29: "FINAL_QUOTE_PUNCTUATION",
}


def escape(text: str) -> str:
    out: list[str] = []
    for character in text:
        code_point = ord(character)
        if character == "\\":
            out.append("\\\\")
        elif character == "\t":
            out.append("\\t")
        elif character == "\n":
            out.append("\\n")
        elif 32 <= code_point < 127:
            out.append(character)
        else:
            out.append(f"\\u{{{code_point:04X}}}")
    return "".join(out)


def decode(hex_text: str) -> str:
    return bytes.fromhex(hex_text).decode("utf-8")


def hex_sha256(path: Path) -> tuple[int, str]:
    data = path.read_bytes()
    lines = data.split(b"\n")
    if lines and lines[-1] == b"":
        lines.pop()
    return len(lines), hashlib.sha256(data).hexdigest()


def compare_corpus(label: str, input_path: Path, kotlin_path: Path, rust_path: Path) -> None:
    names = input_path.read_text(encoding="utf-8").splitlines()
    kotlin_lines = kotlin_path.read_text(encoding="utf-8").splitlines()
    rust_lines = rust_path.read_text(encoding="utf-8").splitlines()
    assert len(names) == len(kotlin_lines) == len(rust_lines), (
        label,
        len(names),
        len(kotlin_lines),
        len(rust_lines),
    )
    differing_untrimmed = 0
    differing_trimmed = 0
    examples: list[str] = []
    for index, (name, kotlin_line, rust_line) in enumerate(zip(names, kotlin_lines, rust_lines), 1):
        kotlin_untrimmed, kotlin_trimmed = kotlin_line.split("\t")
        rust_untrimmed, rust_trimmed = rust_line.split("\t")
        if kotlin_untrimmed != rust_untrimmed:
            differing_untrimmed += 1
            if len(examples) < 10:
                examples.append(
                    f"CORPUS_DIFF {label} line={index} name={escape(name)} "
                    f"android_untrimmed={escape(decode(kotlin_untrimmed))} "
                    f"rust_untrimmed={escape(decode(rust_untrimmed))}"
                )
        if kotlin_trimmed != rust_trimmed:
            differing_trimmed += 1
            if len(examples) < 10:
                examples.append(
                    f"CORPUS_DIFF {label} line={index} name={escape(name)} "
                    f"android_trimmed={escape(decode(kotlin_trimmed))} "
                    f"rust_trimmed={escape(decode(rust_trimmed))}"
                )
    print(
        f"CORPUS {label} lines={len(names)} "
        f"mismatched_untrimmed={differing_untrimmed} mismatched_trimmed={differing_trimmed}"
    )
    for example in examples:
        print(example)


def compare_sweep(kotlin_path: Path, rust_path: Path) -> None:
    category_counts: dict[int, int] = {}
    category_examples: dict[int, list[str]] = {}
    category_totals: dict[int, int] = {}
    total = 0
    differing_untrimmed = 0
    differing_trimmed = 0
    differing_any = 0
    difference_lines: list[str] = []
    with kotlin_path.open(encoding="utf-8") as kotlin_file, rust_path.open(encoding="utf-8") as rust_file:
        for kotlin_line, rust_line in zip(kotlin_file, rust_file):
            total += 1
            kotlin_fields = kotlin_line.rstrip("\n").split("\t")
            rust_fields = rust_line.rstrip("\n").split("\t")
            code_point = kotlin_fields[0]
            assert code_point == rust_fields[0], (code_point, rust_fields[0])
            kotlin_untrimmed, kotlin_trimmed, kotlin_category = kotlin_fields[1], kotlin_fields[2], int(kotlin_fields[3])
            kotlin_whitespace = (int(kotlin_fields[4]), int(kotlin_fields[5]))
            rust_untrimmed, rust_trimmed, rust_whitespace = rust_fields[1], rust_fields[2], int(rust_fields[3]) == 1
            category_totals[kotlin_category] = category_totals.get(kotlin_category, 0) + 1
            untrimmed_differs = kotlin_untrimmed != rust_untrimmed
            trimmed_differs = kotlin_trimmed != rust_trimmed
            if untrimmed_differs:
                differing_untrimmed += 1
            if trimmed_differs:
                differing_trimmed += 1
            if not (untrimmed_differs or trimmed_differs):
                continue
            differing_any += 1
            category_counts[kotlin_category] = category_counts.get(kotlin_category, 0) + 1
            android_trim = kotlin_whitespace[0] == 1 or kotlin_whitespace[1] == 1
            android_view = (
                f"android_untrimmed={escape(decode(kotlin_untrimmed))} "
                f"android_trimmed={escape(decode(kotlin_trimmed))} "
                f"java_whitespace={int(kotlin_whitespace[0])} java_space_char={int(kotlin_whitespace[1])} "
                f"rust_untrimmed={escape(decode(rust_untrimmed))} "
                f"rust_trimmed={escape(decode(rust_trimmed))} rust_kotlin_whitespace={int(rust_whitespace)}"
            )
            assert android_trim or not android_trim
            difference_lines.append(
                f"SWEEP_DIFF cp=U+{code_point} category={kotlin_category} "
                f"category_name={CATEGORY_NAMES.get(kotlin_category, 'UNKNOWN')} {android_view}"
            )
            examples = category_examples.setdefault(kotlin_category, [])
            if len(examples) < 3:
                examples.append(
                    f"SWEEP_EXAMPLE cp=U+{code_point} category={kotlin_category} "
                    f"category_name={CATEGORY_NAMES.get(kotlin_category, 'UNKNOWN')} {android_view}"
                )
    print(f"SWEEP lines={total} differing_untrimmed={differing_untrimmed} differing_trimmed={differing_trimmed} differing_either={differing_any}")
    for category in sorted(category_totals):
        differing = category_counts.get(category, 0)
        if differing == 0:
            continue
        print(
            f"SWEEP_CATEGORY code={category} name={CATEGORY_NAMES.get(category, 'UNKNOWN')} "
            f"differing={differing} total={category_totals[category]}"
        )
    for category in sorted(category_examples):
        for example in category_examples[category]:
            print(example)
    print(f"SWEEP_DIFFERENCES_COUNT {len(difference_lines)}")
    for line in difference_lines:
        print(line)


def extract_tsv(input_path: Path, output_path: Path) -> None:
    text = input_path.read_text(encoding="utf-8-sig")
    names: list[str] = []
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        fields = line.split("\t")
        assert len(fields) == 3, fields
        names.append(fields[1])
    assert len(names) == len(set(names))
    output_path.write_text("\n".join(names) + "\n", encoding="utf-8")


def main() -> None:
    mode = sys.argv[1]
    if mode == "extract-tsv":
        extract_tsv(Path(sys.argv[2]), Path(sys.argv[3]))
    elif mode == "corpus":
        label = sys.argv[2]
        compare_corpus(label, Path(sys.argv[3]), Path(sys.argv[4]), Path(sys.argv[5]))
    elif mode == "sweep":
        compare_sweep(Path(sys.argv[2]), Path(sys.argv[3]))
    elif mode == "hash":
        count, digest = hex_sha256(Path(sys.argv[2]))
        print(f"FILE_COUNT path={sys.argv[2]} lines={count} sha256={digest}")
    else:
        raise SystemExit(f"unknown mode {mode}")


if __name__ == "__main__":
    main()
