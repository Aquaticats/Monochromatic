#!/usr/bin/env python3
"""What: turn one measurement tree's tree walk into a build that says which step of it refused a landing.

Why: the change list ten times as long is refused before the scan, in `changed_paths` -> `flatten_pair` ->
`walk_pair` (`src/native/repo_read/repo_read_tree.rs`), and which line inside `walk_pair` refuses it is not known:
the depth limit is 256 and the entry limit is 4,000,000, both far above the 41,000 entries that shape hands it.
Every step there declines silently by its own contract, so this makes each of them say its own name on the
service's standard error.

How: `python3 diagnose-the-tree-walk.py <tree>` from any folder. It rewrites `repo_read_tree.rs` in place.
A diagnostic build is never committed.

Unapproved and non-final: the owner declares completion.
"""

import pathlib
import sys

# Each declining step of the walk, as the file spells it, with the line that says its name.
STEPS = (
    (
        "    let object = database.read(tree)?;\n    if object.kind != ObjectKind::Tree {\n        return None;\n    }\n    for entry in parse_tree(object.bytes.as_slice(), name_length(format))? {",
        "    let object = match database.read(tree) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-WALK walk: the object is not there or unreadable\");\n            return None;\n        }\n    };\n    if object.kind != ObjectKind::Tree {\n        eprintln!(\"SCRATCH-WALK walk: the object is no tree\");\n        return None;\n    }\n    let parsed = match parse_tree(object.bytes.as_slice(), name_length(format)) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-WALK walk: the tree does not parse, {} bytes\", object.bytes.len());\n            return None;\n        }\n    };\n    for entry in parsed {",
    ),
    (
        "            walk(\n                database,\n                entry.id.as_slice(),\n                format,\n                prefix,\n                depth + 1,\n                flat,\n            )?;",
        "            match walk(\n                database,\n                entry.id.as_slice(),\n                format,\n                prefix,\n                depth + 1,\n                flat,\n            ) {\n                Some(()) => {}\n                None => {\n                    eprintln!(\"SCRATCH-WALK walk: a directory below {} could not be walked\", String::from_utf8_lossy(prefix.as_slice()));\n                    return None;\n                }\n            }",
    ),
    (
        "            if flat.len() > FLAT_ENTRY_LIMIT {\n                return None;\n            }",
        "            if flat.len() > FLAT_ENTRY_LIMIT {\n                eprintln!(\"SCRATCH-WALK walk: {} entries is past the limit\", flat.len());\n                return None;\n            }",
    ),
    (
        "    let object = database.read(name)?;\n    if object.kind != ObjectKind::Tree {\n        return None;\n    }\n    return parse_tree(object.bytes.as_slice(), name_length(format));",
        "    let object = match database.read(name) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-WALK tree_entries_named: the object is not there or unreadable\");\n            return None;\n        }\n    };\n    if object.kind != ObjectKind::Tree {\n        eprintln!(\"SCRATCH-WALK tree_entries_named: the object is no tree\");\n        return None;\n    }\n    return match parse_tree(object.bytes.as_slice(), name_length(format)) {\n        Some(value) => Some(value),\n        None => {\n            eprintln!(\"SCRATCH-WALK tree_entries_named: the tree does not parse, {} bytes\", object.bytes.len());\n            None\n        }\n    };",
    ),
    (
        "    let old_entries: Vec<TreeEntry> = tree_entries_named(database, trees.0, format)?;",
        "    let old_entries: Vec<TreeEntry> = match tree_entries_named(database, trees.0, format) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-WALK walk_pair: the old tree could not be read below {}\", String::from_utf8_lossy(prefix.as_slice()));\n            return None;\n        }\n    };",
    ),
    (
        "    let new_entries: Vec<TreeEntry> = tree_entries_named(database, trees.1, format)?;",
        "    let new_entries: Vec<TreeEntry> = match tree_entries_named(database, trees.1, format) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-WALK walk_pair: the new tree could not be read below {}\", String::from_utf8_lossy(prefix.as_slice()));\n            return None;\n        }\n    };",
    ),
    (
        "                push_side(database, &old_entries[left], format, prefix, depth, before)?;",
        "                match push_side(database, &old_entries[left], format, prefix, depth, before) {\n                    Some(()) => {}\n                    None => {\n                        eprintln!(\"SCRATCH-WALK walk_pair: the old side below {} could not be pushed\", String::from_utf8_lossy(prefix.as_slice()));\n                        return None;\n                    }\n                }",
    ),
    (
        "                push_side(database, &new_entries[right], format, prefix, depth, after)?;",
        "                match push_side(database, &new_entries[right], format, prefix, depth, after) {\n                    Some(()) => {}\n                    None => {\n                        eprintln!(\"SCRATCH-WALK walk_pair: the new side below {} could not be pushed\", String::from_utf8_lossy(prefix.as_slice()));\n                        return None;\n                    }\n                }",
    ),
    (
        "                        walk_pair(\n                            database,\n                            (was.id.as_slice(), now.id.as_slice()),\n                            format,\n                            prefix,\n                            depth + 1,\n                            (&mut *before, &mut *after),\n                        )?;",
        "                        match walk_pair(\n                            database,\n                            (was.id.as_slice(), now.id.as_slice()),\n                            format,\n                            prefix,\n                            depth + 1,\n                            (&mut *before, &mut *after),\n                        ) {\n                            Some(()) => {}\n                            None => {\n                                eprintln!(\"SCRATCH-WALK walk_pair: the two sides below {} could not be walked together\", String::from_utf8_lossy(prefix.as_slice()));\n                                return None;\n                            }\n                        }",
    ),
    (
        "                        push_side(database, was, format, prefix, depth, before)?;\n                        push_side(database, now, format, prefix, depth, after)?;",
        "                        match push_side(database, was, format, prefix, depth, before) {\n                            Some(()) => {}\n                            None => {\n                                eprintln!(\"SCRATCH-WALK walk_pair: a changed old file below {} could not be pushed\", String::from_utf8_lossy(prefix.as_slice()));\n                                return None;\n                            }\n                        }\n                        match push_side(database, now, format, prefix, depth, after) {\n                            Some(()) => {}\n                            None => {\n                                eprintln!(\"SCRATCH-WALK walk_pair: a changed new file below {} could not be pushed\", String::from_utf8_lossy(prefix.as_slice()));\n                                return None;\n                            }\n                        }",
    ),
    (
        "        if before.len() + after.len() > FLAT_ENTRY_LIMIT {\n            return None;\n        }",
        "        if before.len() + after.len() > FLAT_ENTRY_LIMIT {\n            eprintln!(\"SCRATCH-WALK walk_pair: {} entries is past the limit\", before.len() + after.len());\n            return None;\n        }",
    ),
)


def main():
    """Mark every declining step of one tree's tree walk, and report a step whose source no longer matches."""
    tree = pathlib.Path(sys.argv[1])
    path = tree / "package/git-policy/cli/src/native/repo_read/repo_read_tree.rs"
    text = path.read_text()
    marked = 0
    for before, after in STEPS:
        if text.count(before) != 1:
            raise SystemExit("a step stands {} times: {}".format(text.count(before), before.split("\n")[0][:70]))
        text = text.replace(before, after)
        marked += 1
    path.write_text(text)
    print("marked {} declining steps of the tree walk in {}".format(marked, tree))


if __name__ == "__main__":
    main()
