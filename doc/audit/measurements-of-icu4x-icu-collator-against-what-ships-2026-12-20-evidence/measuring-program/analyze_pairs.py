#!/usr/bin/env python3
"""Analyze pair-order differences on a small name list for the measurement round."""

import argparse
import struct
import unicodedata
from pathlib import Path

NON_DECOMPOSING = set("ßẞæÆøØłŁœŒđĐðÐþÞı")
TYPOGRAPHIC = set("‘“–—…·©")
ASCII_PUNCT = set("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~")


def read_names(path):
    return Path(path).read_text(encoding="utf-8").splitlines()


def read_order(path, n):
    data = Path(path).read_bytes()
    if len(data) != n * 4:
        raise SystemExit(f"order file {path} has length {len(data)}, expected {n * 4}")
    order = list(struct.unpack(f">{n}I", data))
    if sorted(order) != list(range(n)):
        raise SystemExit(f"order file {path} is not a permutation of 0..{n - 1}")
    return order


def escape(name):
    parts = []
    for ch in name:
        if ch == " ":
            parts.append("\\u{20}")
        elif ch == "\t":
            parts.append("\\t")
        elif 33 <= ord(ch) <= 126:
            parts.append(ch)
        else:
            parts.append(f"\\u{{{ord(ch):X}}}")
    return "".join(parts)


def has_ranges(name, ranges):
    return any(any(lo <= ord(ch) <= hi for lo, hi in ranges) for ch in name)


def has_char_set(name, chars):
    return any(ch in chars for ch in name)


def has_accent_or_mark(name):
    return any(
        unicodedata.category(ch) == "Mn" or unicodedata.normalize("NFD", ch) != ch
        for ch in name
    )


def starts_ascii_punct(name):
    return len(name) > 0 and name[0] in ASCII_PUNCT


def contains_digit(name):
    return any(unicodedata.category(ch) == "Nd" for ch in name)


def differs_predicate(left, right, predicate):
    return predicate(left) != predicate(right)


KINDS = [
    ("leading_space", lambda a, b: a.startswith(" ") != b.startswith(" ")),
    ("trailing_space", lambda a, b: a.endswith(" ") != b.endswith(" ")),
    ("leading_ascii_punctuation", lambda a, b: starts_ascii_punct(a) != starts_ascii_punct(b)),
    ("punctuation_before_same_name", lambda a, b: (
        (a[1:] == b and starts_ascii_punct(a)) or (b[1:] == a and starts_ascii_punct(b))
    )),
    ("leading_spaces_before_same_name", lambda a, b: a.lstrip(" ") == b.lstrip(" ") and a != b),
    ("typographic_punctuation", lambda a, b: has_char_set(a, TYPOGRAPHIC) != has_char_set(b, TYPOGRAPHIC)),
    ("emoji", lambda a, b: has_ranges(a, [(0x1F000, 0x1FAFF)]) != has_ranges(b, [(0x1F000, 0x1FAFF)])),
    ("fullwidth_latin_or_digit", lambda a, b: has_ranges(
        a, [(0xFF10, 0xFF19), (0xFF21, 0xFF3A), (0xFF41, 0xFF5A)]
    ) != has_ranges(b, [(0xFF10, 0xFF19), (0xFF21, 0xFF3A), (0xFF41, 0xFF5A)])),
    ("fullwidth_punctuation", lambda a, b: has_ranges(a, [(0xFF01, 0xFF0F), (0xFF1A, 0xFF20), (0xFF3B, 0xFF40), (0xFF5B, 0xFF5E)])
        != has_ranges(b, [(0xFF01, 0xFF0F), (0xFF1A, 0xFF20), (0xFF3B, 0xFF40), (0xFF5B, 0xFF5E)])),
    ("fullwidth_space", lambda a, b: ("\u3000" in a) != ("\u3000" in b)),
    ("halfwidth_katakana", lambda a, b: has_ranges(a, [(0xFF65, 0xFF9F)]) != has_ranges(b, [(0xFF65, 0xFF9F)])),
    ("kana", lambda a, b: has_ranges(a, [(0x3040, 0x30FF)]) != has_ranges(b, [(0x3040, 0x30FF)])),
    ("hangul", lambda a, b: has_ranges(a, [(0xAC00, 0xD7A3), (0x1100, 0x11FF)]) != has_ranges(b, [(0xAC00, 0xD7A3), (0x1100, 0x11FF)])),
    ("han", lambda a, b: has_ranges(a, [(0x4E00, 0x9FFF)]) != has_ranges(b, [(0x4E00, 0x9FFF)])),
    ("cyrillic", lambda a, b: has_ranges(a, [(0x0400, 0x04FF)]) != has_ranges(b, [(0x0400, 0x04FF)])),
    ("non_decomposing_letter", lambda a, b: has_char_set(a, NON_DECOMPOSING) != has_char_set(b, NON_DECOMPOSING)),
    ("accent_or_mark", lambda a, b: has_accent_or_mark(a) != has_accent_or_mark(b)),
    ("case_only", lambda a, b: a.lower() == b.lower() and a != b),
    ("digit", lambda a, b: contains_digit(a) != contains_digit(b)),
]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--names", required=True)
    parser.add_argument("--list", dest="list_tag", required=True)
    parser.add_argument("--order", action="append", required=True, help="tag=path")
    args = parser.parse_args()

    names = read_names(args.names)
    n = len(names)
    orders = {}
    for item in args.order:
        tag, _, path = item.partition("=")
        orders[tag] = read_order(path, n)
    positions = {tag: {index: pos for pos, index in enumerate(order)} for tag, order in orders.items()}
    tags = list(orders.keys())

    total_pairs = n * (n - 1) // 2
    for i in range(len(tags)):
        for j in range(i + 1, len(tags)):
            tag_a = tags[i]
            tag_b = tags[j]
            pos_a = positions[tag_a]
            pos_b = positions[tag_b]
            reversed_pairs = []
            for left in range(n):
                for right in range(left + 1, n):
                    if (pos_a[left] - pos_a[right]) * (pos_b[left] - pos_b[right]) < 0:
                        reversed_pairs.append((left, right))
            print(
                f"LIST_DIFF list={args.list_tag} a={tag_a} b={tag_b} names={n} "
                f"total_pairs={total_pairs} different_pairs={len(reversed_pairs)}"
            )
            for kind, predicate in KINDS:
                for left, right in reversed_pairs:
                    if predicate(names[left], names[right]):
                        if pos_a[left] < pos_a[right]:
                            a_first = names[left]
                            b_first = names[right]
                        else:
                            a_first = names[right]
                            b_first = names[left]
                        print(
                            f"MOVE list={args.list_tag} a={tag_a} b={tag_b} kind={kind} "
                            f"left={escape(names[left])} right={escape(names[right])} "
                            f"a_first={escape(a_first)} b_first={escape(b_first)}"
                        )
                        break


if __name__ == "__main__":
    main()
