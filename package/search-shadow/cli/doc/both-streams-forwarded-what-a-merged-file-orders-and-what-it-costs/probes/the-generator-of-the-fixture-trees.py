# What: builds the fixture trees the measurements run over, under the run's scratch folder.
# Why:  every tree is a fixed, named shape so a reader of the report can rebuild it and get the same
#       counts; the trees hold ordinary files, and the only unusual thing is a set of directories this
#       user cannot read (mode 000), which is how `find`, `grep` and `rg` are made to write standard
#       error in an ordinary run.
# It writes nothing outside the base folder it is given, and it deletes nothing.
#
# In TS you'd write (pseudocode):
# ```ts
# // generate-fixtures.ts: mkdir trees, write files, chmod 0o000 on the refused directories.
# ```

# What: `import os` brings the module that changes a folder's permission bits (`os.chmod`) and asks the
#       account's number (`getuid`, not used here). `import pathlib` brings the module that builds and
#       inspects paths. `import sys` brings the argument list and the exit code.
# Why:  the generator needs only those three.
#
# In TS you'd write (pseudocode):
# ```ts
# import * as fs from 'node:fs';
# import * as path from 'node:path';
# ```
import os
import pathlib
import sys

# What: `REFUSED_MODE = 0o000` is the permission mask "nobody may read, write or search this folder".
#       `0o000` is Python's octal literal, so the three digits are owner, group and other, each zero.
# Why:  a search that walks into such a folder is refused by the kernel, which is the standard error
#       line the measurement counts.
#
# In TS you'd write (pseudocode):
# ```ts
# const REFUSED_MODE = 0o000;
# ```
REFUSED_MODE = 0o000


def make_small_tree(base):
    """What: 30 readable folders holding one matching file each, plus 4 unreachable folders.
    Why:  the small arm of the order measurement: under 64 KiB of output in each stream.
    """
    # What: `for number in range(30)` repeats the block with 0, 1, ... 29.
    # Why:  the count is what the report names, so it is written once, here.
    for number in range(30):
        folder = base / f"d{number:02d}"
        folder.mkdir(parents=True)
        (folder / "one.txt").write_text(f"needle in d{number:02d}\n")
        (folder / "two.txt").write_text("padding line without the word\n")
    # What: `range(0, 30, 5)` gives 0, 5, 10, 15, 20, 25: every fifth folder.
    # Why:  the refused folders sit among readable ones, so the two streams interleave as the walk
    #       goes rather than arriving as two blocks.
    for number in range(0, 30, 5):
        folder = base / f"d{number:02d}"
        (folder / "hidden.txt").write_text(f"needle hidden in d{number:02d}\n")
        os.chmod(folder, REFUSED_MODE)
    return


def make_wide_tree(base):
    """What: 200 readable folders of 20 files each (4,000 files, 50 lines each) and 200 unreachable
    folders, so standard output is about 10 MB and standard error about 200 lines.
    Why:  the large arm of the order measurement: standard output is far past the 64 KiB a pipe holds,
    so the tool blocks on the pipe and the two streams can be re-ordered.
    """
    # What: `for folder_number in range(200)` makes the readable folders, and the unreachable ones are
    #       made in the second loop below.
    # Why:  one file's path must name the folder, so the two loops cannot share a number.
    for folder_number in range(200):
        folder = base / f"dir{folder_number:03d}"
        folder.mkdir(parents=True)
        for file_number in range(20):
            lines = "".join(
                f"needle padding text {folder_number:03d} {file_number:02d} {line_number:03d}\n"
                for line_number in range(50)
            )
            (folder / f"file{file_number:02d}.txt").write_text(lines)
    for refused_number in range(200):
        folder = base / f"ref{refused_number:03d}"
        folder.mkdir()
        (folder / "content.txt").write_text("needle inside a folder nobody may read\n")
        os.chmod(folder, REFUSED_MODE)
    return


def make_refused_tree(base, count, name_width):
    """What: `count` unreachable folders whose names are `name_width` characters long.
    Why:  the volume and cost arms where standard error is large and standard output is empty; the
          name width is fixed so the bytes per refused folder are comparable between runs.
    """
    for number in range(count):
        name = f"{number:0{name_width}d}"
        folder = base / name
        folder.mkdir(parents=True)
        (folder / "content.txt").write_text("needle inside a folder nobody may read\n")
        os.chmod(folder, REFUSED_MODE)
    return


def main():
    # What: `sys.argv` is the list of words the command was started with; `len(sys.argv) != 2` means it
    #       was not given exactly one folder.
    # Why:  a wrong start must fail loudly instead of guessing a folder to write into.
    if len(sys.argv) != 2:
        print("usage: generate_fixtures.py <fixtures folder>", file=sys.stderr)
        sys.exit(64)
    # What: `pathlib.Path(sys.argv[1])` turns the word into a path object.
    # Why:  the joins below are path joins, not text joins.
    fixtures = pathlib.Path(sys.argv[1])
    # What: `if fixtures.exists()` asks whether the folder is already there.
    # Why:  the generator only builds; re-running it over a folder holding mode-000 folders would fail
    #       halfway and leave a shape the report does not describe.
    if fixtures.exists():
        print(f"{fixtures} already exists; refusing to build over it", file=sys.stderr)
        sys.exit(1)
    fixtures.mkdir(parents=True)
    make_small_tree(fixtures / "small-tree")
    make_wide_tree(fixtures / "wide-tree")
    make_refused_tree(fixtures / "refused-tree", 2000, 4)
    make_refused_tree(fixtures / "volume-short-names", 64, 4)
    make_refused_tree(fixtures / "volume-long-names", 64, 60)
    print(f"built {fixtures}")
    return


main()
