#!/usr/bin/env python3
"""Assemble the root-order baked data from ICU4X 2.4.0 crates in the local Cargo registry.

The collator crate's six root data files, the normalizer crate's two NFD files, and
the empty tailoring macro reproduce the root-order data without downloading CLDR.
"""

from pathlib import Path
import argparse

COLLATOR_FILES = [
    "collation_diacritics_v1.rs.data",
    "collation_jamo_v1.rs.data",
    "collation_metadata_v1.rs.data",
    "collation_reordering_v1.rs.data",
    "collation_root_v1.rs.data",
    "collation_special_primaries_v1.rs.data",
]
NORMALIZER_FILES = [
    "normalizer_nfd_data_v1.rs.data",
    "normalizer_nfd_tables_v1.rs.data",
]


def find_crate(registry_src: Path, name_and_version: str) -> Path:
    matches = sorted(registry_src.glob(f"*/{name_and_version}"))
    if not matches:
        raise SystemExit(
            f"crate {name_and_version} not found under {registry_src}; "
            "fetch the ICU4X data crates first"
        )
    return matches[0]


def main() -> None:
    repo_root = Path(__file__).resolve().parents[4]
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--cargo-registry-src",
        type=Path,
        default=Path.home() / ".cargo" / "registry" / "src",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=Path(__file__).resolve().parents[1] / "src" / "root_order_collator_data",
    )
    parser.add_argument(
        "--tailoring-template",
        type=Path,
        default=repo_root
        / "doc"
        / "audit"
        / "measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence"
        / "measuring-program"
        / "empty-collation-tailoring.rs.data",
    )
    args = parser.parse_args()
    collator_data = find_crate(args.cargo_registry_src, "icu_collator_data-2.4.0") / "data"
    normalizer_data = (
        find_crate(args.cargo_registry_src, "icu_normalizer_data-2.4.0") / "data"
    )
    args.out.mkdir(parents=True, exist_ok=True)
    for name in COLLATOR_FILES:
        (args.out / name).write_bytes((collator_data / name).read_bytes())
    for name in NORMALIZER_FILES:
        (args.out / name).write_bytes((normalizer_data / name).read_bytes())
    (args.out / "collation_tailoring_v1.rs.data").write_bytes(
        args.tailoring_template.read_bytes()
    )
    print(f"assembled {len(COLLATOR_FILES) + len(NORMALIZER_FILES) + 1} data files in {args.out}")


if __name__ == "__main__":
    main()
