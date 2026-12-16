#!/usr/bin/env python3
"""What: turn one measurement tree's reset into a build that says which decline refused a landing.

Why: the long shape's landing fell back to Git's own `reset` in both of its forms (`index_update_ms` 24.4 s in one,
`git reset=500 ms` in the other), so the scan the round measures never ran. The reset has one `?` per step, and each
declines silently by the shape's own contract. This makes each of them say its own name on the service's standard
error, so the reason a ten-times change list is refused is read, not guessed.

How: `python3 diagnose-the-decline-in-a-measurement-build.py <tree>` from any folder, after that tree's measurement
patch. It rewrites `index_reset_file_reset.rs` and `index_reset.rs` in place and says how many steps it marked.
A diagnostic build is never committed.

Unapproved and non-final: the owner declares completion.
"""

import pathlib
import sys

# Each step of the reset that declines, as the source spells it, with the name the print gives it.
STEPS = (
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    let around: Surroundings = surroundings(git, repository)?;", "    let around: Surroundings = match surroundings(git, repository) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-DECLINE surroundings\");\n            return None;\n        }\n    };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    let (mut index, stamp) = read_index(built, around.layout.object_format)?;", "    let (mut index, stamp) = match read_index(built, around.layout.object_format) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-DECLINE read_index\");\n            return None;\n        }\n    };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    let new_tree: Vec<u8> = root_tree(&around.database, new, around.layout.object_format)?;", "    let new_tree: Vec<u8> = match root_tree(&around.database, new, around.layout.object_format) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-DECLINE root_tree\");\n            return None;\n        }\n    };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "        names_of(&around.database, &around.layout, new_tree.as_slice(), paths)?;", "        match names_of(&around.database, &around.layout, new_tree.as_slice(), paths) {\n            Some(value) => value,\n            None => {\n                eprintln!(\"SCRATCH-DECLINE names_of\");\n                return None;\n            }\n        };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    let tree: Vec<FlatEntry> = tree_entries_at(", "    let tree: Vec<FlatEntry> = match tree_entries_at("),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    )?;\n    // What:\n    //  Where the stat data of each entry the reset makes comes from:", "    ) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-DECLINE tree_entries_at\");\n            return None;\n        }\n    };\n    // What:\n    //  Where the stat data of each entry the reset makes comes from:"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "        crate::fs_beneath::open_root(around.layout.worktree_root.as_path()).ok()?;", "        match crate::fs_beneath::open_root(around.layout.worktree_root.as_path()) {\n            Ok(value) => value,\n            Err(_) => {\n                eprintln!(\"SCRATCH-DECLINE open_root\");\n                return None;\n            }\n        };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    reset_paths(", "    match reset_paths("),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    )?;\n    let format: ObjectFormat = around.layout.object_format;", "    ) {\n        Some(()) => {}\n        None => {\n            eprintln!(\"SCRATCH-DECLINE reset_paths\");\n            return None;\n        }\n    }\n    let format: ObjectFormat = around.layout.object_format;"),
    ("package/git-policy/cli/src/native/index/index_reset_file_reset.rs", "    let bytes: Vec<u8> = write_full_index(&index, &hash, trailer)?;", "    let bytes: Vec<u8> = match write_full_index(&index, &hash, trailer) {\n        Some(value) => value,\n        None => {\n            eprintln!(\"SCRATCH-DECLINE write_full_index\");\n            return None;\n        }\n    };"),
    ("package/git-policy/cli/src/native/index/index_reset_file_names_and_checksums.rs", "                Some(root_tree(database, old, layout.object_format)?)", "                match root_tree(database, old, layout.object_format) {\n                    Some(value) => Some(value),\n                    None => {\n                        eprintln!(\"SCRATCH-DECLINE names_of root_tree\");\n                        return None;\n                    }\n                }"),
    ("package/git-policy/cli/src/native/index/index_reset_file_names_and_checksums.rs", "            changed_paths(\n                database,\n                old_tree.as_deref(),\n                new_tree,\n                layout.object_format,\n            )", "            match changed_paths(\n                database,\n                old_tree.as_deref(),\n                new_tree,\n                layout.object_format,\n            ) {\n                Some(value) => Some(value),\n                None => {\n                    eprintln!(\"SCRATCH-DECLINE names_of changed_paths\");\n                    return None;\n                }\n            }"),
    ("package/git-policy/cli/src/native/index/index_reset_tree.rs", "        Some(tree) => flatten_pair(database, tree, new, format)?,", "        Some(tree) => match flatten_pair(database, tree, new, format) {\n            Some(value) => value,\n            None => {\n                eprintln!(\"SCRATCH-DECLINE changed_paths flatten_pair\");\n                return None;\n            }\n        },"),
    ("package/git-policy/cli/src/native/index/index_reset_tree.rs", "        None => (Vec::new(), flatten_tree(database, new, format)?),", "        None => match flatten_tree(database, new, format) {\n            Some(value) => (Vec::new(), value),\n            None => {\n                eprintln!(\"SCRATCH-DECLINE changed_paths flatten_tree\");\n                return None;\n            }\n        },"),
    ("package/git-policy/cli/src/native/repo_read/repo_read_tree.rs", "    walk_pair(\n        database,\n        (old, new),\n        format,\n        &mut Vec::new(),\n        0,\n        (&mut before, &mut after),\n    )?;", "    match walk_pair(\n        database,\n        (old, new),\n        format,\n        &mut Vec::new(),\n        0,\n        (&mut before, &mut after),\n    ) {\n        Some(()) => {}\n        None => {\n            eprintln!(\"SCRATCH-DECLINE walk_pair\");\n            return None;\n        }\n    }"),
    ("package/git-policy/cli/src/native/index/index_reset.rs", "    for name in names {\n        if !path_is_plain(name.as_slice(), 0) || name.last() == Some(&b'/') {\n            return None;\n        }\n    }", "    for name in names {\n        if !path_is_plain(name.as_slice(), 0) {\n            eprintln!(\"SCRATCH-DECLINE a name that is not plain\");\n            return None;\n        }\n        if name.last() == Some(&b'/') {\n            eprintln!(\"SCRATCH-DECLINE a name ending in a slash\");\n            return None;\n        }\n    }"),
    ("package/git-policy/cli/src/native/index/index_reset.rs", "    prepare_extensions(index, settings)?;", "    match prepare_extensions(index, settings) {\n        Some(()) => {}\n        None => {\n            eprintln!(\"SCRATCH-DECLINE prepare_extensions\");\n            return None;\n        }\n    }"),
    ("package/git-policy/cli/src/native/index/index_reset.rs", "                if !path_is_plain(entry.path.as_slice(), index_mode(entry.mode))\n                    || has_directory_conflict(edit.index.entries.as_slice(), entry.path.as_slice())\n                {\n                    return None;\n                }", "                if !path_is_plain(entry.path.as_slice(), index_mode(entry.mode)) {\n                    eprintln!(\"SCRATCH-DECLINE a tree path that is not plain\");\n                    return None;\n                }\n                if has_directory_conflict(edit.index.entries.as_slice(), entry.path.as_slice()) {\n                    eprintln!(\"SCRATCH-DECLINE a directory conflict\");\n                    return None;\n                }"),
    ("package/git-policy/cli/src/native/index/index_reset.rs", "        if entry.mode != MODE_GITLINK && stamp.is_racy(&entry.stat) {\n            return None;\n        }", "        if entry.mode != MODE_GITLINK && stamp.is_racy(&entry.stat) {\n            eprintln!(\"SCRATCH-DECLINE a racily clean entry\");\n            return None;\n        }"),
)


def main():
    """Mark every declining step of one tree, and report the one a step's source no longer matches."""
    tree = pathlib.Path(sys.argv[1])
    marked = 0
    for name, before, after in STEPS:
        path = tree / name
        text = path.read_text()
        if text.count(before) != 1:
            raise SystemExit("{}: {} stands {} times".format(name, before.split("\n")[0], text.count(before)))
        path.write_text(text.replace(before, after))
        marked += 1
    print("marked {} declining steps in {}".format(marked, tree))


if __name__ == "__main__":
    main()
