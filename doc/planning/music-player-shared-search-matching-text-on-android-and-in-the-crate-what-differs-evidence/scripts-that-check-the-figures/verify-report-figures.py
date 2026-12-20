from __future__ import annotations

import re
import sys
from pathlib import Path

EVIDENCE = Path(__file__).resolve().parent.parent
REPO = EVIDENCE.parents[2]
DOC = EVIDENCE.parent / (
    "music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md"
)


def normal(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def parse_measurements(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    data: dict = {
        "corpus": {},
        "categories": {},
        "probes": {},
        "file_counts": {},
    }
    for line in lines:
        if line.startswith("GENERATED_NAMES "):
            data["generated_names"] = int(line.split()[1])
        elif line.startswith("UNICODE_NORMALIZATION_CRATE_VERSION "):
            data["unicode_normalization_version"] = line.split()[1]
        elif line.startswith("JAVA_VERSION "):
            data["java_version"] = line.split()[1]
        elif line.startswith("KOTLIN_VERSION "):
            data["kotlin_version"] = line.split()[1]
        elif line.startswith("FILE_COUNT "):
            fields = dict(part.split("=", 1) for part in line.split()[1:])
            data["file_counts"][fields["path"]] = (int(fields["lines"]), fields["sha256"])
        elif line.startswith("CORPUS "):
            parts = line.split()
            label = parts[1]
            fields = dict(part.split("=", 1) for part in parts[2:])
            data["corpus"][label] = {key: int(value) for key, value in fields.items()}
        elif line.startswith("SWEEP lines="):
            fields = dict(part.split("=", 1) for part in line.split()[1:])
            data["sweep"] = {key: int(value) for key, value in fields.items()}
        elif line.startswith("SWEEP_CATEGORY "):
            parts = line.split()
            code = int(parts[1].split("=", 1)[1])
            fields = dict(part.split("=", 1) for part in parts[2:])
            data["categories"][code] = {
                "name": fields["name"],
                "differing": int(fields["differing"]),
                "total": int(fields["total"]),
            }
        elif line.startswith("SWEEP_DIFF "):
            fields = dict(part.split("=", 1) for part in line.split()[1:])
            data.setdefault("sweep_diffs", {})[fields["cp"]] = fields
        elif line.startswith("PROBE label="):
            parts = line.split()
            label = parts[1].split("=", 1)[1]
            data["probes"].setdefault(label, {})
        elif line.startswith("PROBE_ANDROID_JVM label="):
            label = line.split("=", 1)[1]
            data["probes"][label]["current_side"] = "android"
        elif line.startswith("PROBE_RUST label="):
            label = line.split("=", 1)[1]
            data["probes"][label]["current_side"] = "rust"
        elif line.startswith("tier=") and data["probes"]:
            current = next(
                reversed(list(data["probes"].values())),
            )
            # The last opened probe is the one whose tier line this is.
            last_label = None
            for label, info in data["probes"].items():
                last_label = label
            # Find the probe section that is still waiting for a tier.
            for label in reversed(list(data["probes"])):
                info = data["probes"][label]
                side = info.pop("current_side", None)
                if side is not None:
                    info[side] = line.split("=", 1)[1]
                    break
    return data


def main() -> int:
    raw = parse_measurements(EVIDENCE / "measurements-3.txt")
    doc_text = DOC.read_text(encoding="utf-8")
    doc_norm = normal(doc_text)
    platform_text = (EVIDENCE / "platform-sources.txt").read_text(encoding="utf-8")
    platform_norm = normal(platform_text)

    expected_block = [
        "UNICODE_NORMALIZATION_CRATE_VERSION 18.0.0",
        "JAVA_VERSION 21.0.13.1",
        "KOTLIN_VERSION 2.5.0",
        "GENERATED_NAMES 1000000",
        "CORPUS scale-generator lines=1000000 mismatched_untrimmed=0 mismatched_trimmed=0",
        "CORPUS hard-cases-tsv lines=101 mismatched_untrimmed=0 mismatched_trimmed=0",
        "CORPUS hard-cases-txt lines=331 mismatched_untrimmed=0 mismatched_trimmed=0",
        "SWEEP lines=1112064 differing_untrimmed=229 differing_trimmed=229 differing_either=229",
        "SWEEP_CATEGORY code=0 name=UNASSIGNED differing=228 total=825345",
        "SWEEP_CATEGORY code=6 name=NON_SPACING_MARK differing=1 total=1985",
    ]
    assert raw["unicode_normalization_version"] == "18.0.0", raw["unicode_normalization_version"]
    assert raw["java_version"] == "21.0.13.1", raw["java_version"]
    assert raw["kotlin_version"] == "2.5.0", raw["kotlin_version"]
    assert raw["generated_names"] == 1_000_000
    assert raw["file_counts"]["/tmp/work/names.txt"][0] == 1_000_000
    assert raw["file_counts"]["/tmp/work/hard-tsv.txt"][0] == 101
    assert raw["file_counts"]["/tmp/work/hard-txt.txt"][0] == 331
    assert raw["corpus"]["scale-generator"] == {
        "lines": 1_000_000,
        "mismatched_untrimmed": 0,
        "mismatched_trimmed": 0,
    }
    assert raw["corpus"]["hard-cases-tsv"] == {
        "lines": 101,
        "mismatched_untrimmed": 0,
        "mismatched_trimmed": 0,
    }
    assert raw["corpus"]["hard-cases-txt"] == {
        "lines": 331,
        "mismatched_untrimmed": 0,
        "mismatched_trimmed": 0,
    }
    assert raw["sweep"] == {
        "lines": 1_112_064,
        "differing_untrimmed": 229,
        "differing_trimmed": 229,
        "differing_either": 229,
    }
    assert raw["categories"][0] == {
        "name": "UNASSIGNED",
        "differing": 228,
        "total": 825_345,
    }
    assert raw["categories"][6] == {
        "name": "NON_SPACING_MARK",
        "differing": 1,
        "total": 1_985,
    }

    block_match = re.search(
        r"```text\n# figures:begin\n(.*?)\n# figures:end\n```", doc_text, re.S
    )
    assert block_match is not None, "figures block missing"
    assert block_match.group(1).splitlines() == expected_block, "figures block differs"

    prose_checks = [
        "1,000,000 generated names",
        "101-name TSV hard-case list",
        "331-name TXT hard-case list",
        "The 1,000,000 generated names had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.",
        "The 101-name TSV hard-case list had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.",
        "The 331-name TXT hard-case list had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.",
        "the same programs also normalized every one of the 1,112,064 Unicode scalar values on its own: 229 differ, 228 of them unassigned in the JVM's Unicode 15.0 tables but assigned in Rust's newer tables, and 1 classified as a non-spacing mark by Unicode 15.0 and not by the crate's Unicode 16.0 table.",
        "Control: title `Café Ö`, query `cafe o`, both tier 0.",
        "Control: title `ｶﾀ`, query `カタ`, both tier 0.",
        "Control: title `Co` plus U+0308, query `co`, both tier 0.",
        "title `꟱ong` (U+A7F1 followed by `ong`), query `song`. Rust lowercases U+A7F1 to `s` and matches at tier 0; the JVM keeps U+A7F1 and matches no tier.",
        "title `₝ood` (U+209D followed by `ood`), query `wood`. Rust's NFKD maps U+209D to `w` and matches at tier 0; the JVM keeps U+209D and matches no tier.",
        "title `𐵩Song` (U+10D69 GARAY VOWEL SIGN E followed by `Song`), query `song`. Rust's Unicode 16.0 mark table strips U+10D69 and matches at tier 0; the JVM's Unicode 15.0 tables leave it in place and match no tier.",
        "title `𑜞Song` (U+1171E AHOM CONSONANT SIGN MEDIAL RA followed by `Song`), query `song`. The JVM's Unicode 15.0 tables classify U+1171E as a non-spacing mark and strip it, so the JVM matches at tier 0; the crate's Unicode 16.0 mark table keeps it and Rust matches no tier.",
    ]
    for phrase in prose_checks:
        assert normal(phrase) in doc_norm, f"missing prose phrase: {phrase}"

    expected_probes = {
        "control_accents": ("0", "0"),
        "control_halfwidth_kana": ("0", "0"),
        "control_combining_mark": ("0", "0"),
        "new_case_mapping_u_a7f1": ("none", "0"),
        "new_compatibility_u_209d": ("none", "0"),
        "new_non_spacing_mark_u_10d69": ("none", "0"),
        "changed_category_u_1171e": ("0", "none"),
    }
    for label, (android_tier, rust_tier) in expected_probes.items():
        probe = raw["probes"][label]
        assert probe.get("android") == android_tier, (label, probe)
        assert probe.get("rust") == rust_tier, (label, probe)

    diffs = raw["sweep_diffs"]
    assert diffs["U+A7F1"]["rust_untrimmed"] == "s"
    assert diffs["U+A7F1"]["android_untrimmed"] == "\\u{A7F1}"
    assert diffs["U+209D"]["rust_untrimmed"] == "w"
    assert diffs["U+209D"]["android_untrimmed"] == "\\u{209D}"
    assert diffs["U+10D69"]["rust_untrimmed"] == ""
    assert diffs["U+10D69"]["android_untrimmed"] == "\\u{10D69}"
    assert diffs["U+1171E"]["category"] == "6"
    assert diffs["U+1171E"]["android_untrimmed"] == ""
    assert diffs["U+1171E"]["rust_untrimmed"] == "\\u{1171E}"

    android_rows = [
        (
            "Android 8.0 - 8.1 (API levels 26 - 27)",
            "58.2",
            "30.0.3",
            "9.0",
            "Android 8.0 to 8.1 (API levels 26 to 27): ICU 58.2, CLDR 30.0.3, Unicode 9.0.",
        ),
        (
            "Android 9 (API level 28)",
            "60.2",
            "32.0.1",
            "10.0",
            "Android 9 (API level 28): ICU 60.2, CLDR 32.0.1, Unicode 10.0.",
        ),
        (
            "Android 10 (API level 29)",
            "63.2",
            "34",
            "11.0",
            "Android 10 (API level 29): ICU 63.2, CLDR 34, Unicode 11.0.",
        ),
        (
            "Android 11 (API level 30)",
            "66.1",
            "36",
            "13.0",
            "Android 11 (API level 30): ICU 66.1, CLDR 36, Unicode 13.0.",
        ),
        (
            "Android 12 (API level 31 - 32)",
            "68.2",
            "38.1",
            "13.0",
            "Android 12 (API levels 31 to 32): ICU 68.2, CLDR 38.1, Unicode 13.0.",
        ),
        (
            "Android 13 (API level 33)",
            "70.1",
            "40",
            "14.0",
            "Android 13 (API level 33): ICU 70.1, CLDR 40, Unicode 14.0.",
        ),
        (
            "Android 14 (API level 34)",
            "72.1",
            "42",
            "15.0",
            "Android 14 (API level 34): ICU 72.1, CLDR 42, Unicode 15.0.",
        ),
        (
            "Android 15 (API level 35)",
            "75.1",
            "45",
            "15.1",
            "Android 15 (API level 35): ICU 75.1, CLDR 45, Unicode 15.1.",
        ),
    ]
    for label, icu, cldr, unicode, doc_line in android_rows:
        assert normal(doc_line) in doc_norm, f"missing doc row: {doc_line}"
        platform_line = f"{label} | ICU {icu} | CLDR {cldr} | Unicode {unicode}"
        assert normal(platform_line) in platform_norm, f"missing platform row: {platform_line}"

    other_checks = [
        '"Character information is based on the Unicode Standard, version 15.0."',
        '"on top of ICU4C"',
        "minSdk` 26",
        "targetSdk` 37",
        "compileSdk` 37.2",
        "Temurin 21.0.13.1+2",
        "Kotlin 2.5.0",
        "`unicode-normalization` 0.1.26",
        "Unicode 18.0.0",
        "Unicode 16.0.0",
        "Unicode 15.0",
        "`icu_normalizer` 2.4.0",
        "`icu_properties` 2.4.0",
        "`icu_casemap` 2.4.0",
        "CLDR 49.0.0 and Unicode 18.0.0",
        "1,217,392 bytes",
        "1,206,080 bytes",
        "Android 16 (API level 36) and Android 17 (API level 37)",
    ]
    for phrase in other_checks:
        assert normal(phrase) in doc_norm or phrase in doc_norm, f"missing doc phrase: {phrase}"
    platform_checks = [
        "ICU 58.2",
        "Unicode 15.1",
        "no row for Android 16 (API level 36) or Android 17 (API level 37)",
        "UNICODE_VERSION: (u8, u8, u8) = (18, 0, 0)",
        "version = \"0.1.26\"",
        "Unicode 16.0.0",
        '"Character information is based on the Unicode Standard, version 15.0."',
        "adding the candidate adds 1,217,392 bytes on the host cdylib and\n   1,206,080 bytes on the Android arm64 cdylib in the app release profile.",
        "icu_normalizer 2.4.0, icu_casemap 2.4.0, icu_properties 2.4.0",
        "CLDR version 49.0.0, Unicode version 18.0.0",
        "minSdk = 26",
        "targetSdk = 37",
        "compileSdk = 37, compileSdkMinor = 2",
        "kotlin-gradle-plugin:2.5.0",
    ]
    for phrase in platform_checks:
        assert normal(phrase) in platform_norm, f"missing platform phrase: {phrase}"

    # Quotations from repository files are checked against those files.
    non_spacing = (
        REPO / "package/music-player/search-core/src/non_spacing_mark.rs"
    ).read_text(encoding="utf-8")
    assert (
        "//! It was generated from Python 3.14 `unicodedata` (Unicode 16.0.0) by collecting every code point whose"
        in non_spacing
    )
    cargo = (REPO / "package/music-player/search-core/Cargo.toml").read_text(encoding="utf-8")
    assert 'unicode-normalization = ">=0.1.26"' in cargo
    lock = (REPO / "package/music-player/search-core/Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "unicode-normalization"\nversion = "0.1.26"' in lock
    collator_doc = (
        REPO / "doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md"
    ).read_text(encoding="utf-8")
    assert normal(
        "adding the candidate adds 1,217,392 bytes on the host cdylib and\n"
        "  1,206,080 bytes on the Android arm64 cdylib in the app release profile."
    ) in normal(collator_doc)
    gradle = (
        REPO / "package/music-player/android-app/app/build.gradle.kts"
    ).read_text(encoding="utf-8")
    assert "minSdk = 26" in gradle
    assert "targetSdk = 37" in gradle
    assert "compileSdk = 37" in gradle
    assert "compileSdkMinor = 2" in gradle
    # The Java source quote is checked against the installed JDK source when present.
    src_zip = (
        Path.home()
        / ".local/share/monochromatic-dev/toolchain/java/temurin-21.0.13.1+2.0.LTS"
        / "jdk-21.0.13.1+2/lib/src.zip"
    )
    if src_zip.exists():
        import zipfile

        with zipfile.ZipFile(src_zip) as archive:
            character_source = archive.read("java.base/java/lang/Character.java").decode("utf-8")
        assert "Character information is based on the Unicode Standard, version 15.0." in character_source

    print(
        "PASS: figures block and prose match measurements-3.txt; "
        "corpus and sweep counts checked; probe tiers checked; "
        "Android table rows checked; source and platform quotations checked; "
        "collator context bytes checked"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except AssertionError as error:
        print(f"FAIL: {error}")
        raise
