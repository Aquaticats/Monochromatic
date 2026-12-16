#!/usr/bin/env python3
"""Read Git's racy rule off a throwaway repository and the linked worktrees of a fixture like the control's.

The count this prints is the one `rewrite_index_stat_with` makes
(`package/git-policy/cli/src/subvolume/subvolume_index.rs`, lines 171 to 215):
an entry is counted when its mode is a regular file or a link, its stage is 0, its
stored size is not zero, its stored modification second is strictly less than the
index file's own second, and its size and modification time still equal the file's.

Run it with one argument, a folder it may make the repository in, as in
`python3 probe-the-second-and-the-count.py ~/temp/agent/a-folder-of-its-own`.
Every second this script writes is `now` minus a quarter of an hour, the same
margin `make_checkout` gives the fixture's own files, so no run's speed moves a
count.
"""

import os
import subprocess
import sys
import tempfile
import time

# The Git this crate's fixtures start (`REAL_GIT` in `testing/test_support.rs`).
GIT = "/usr/bin/git"

# The environment the fixture's own Git runs in (`fixture_git_commands_with_no_account_setting.rs`).
ENVIRONMENT = {
    "PATH": "/usr/bin:/bin",
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_CONFIG_GLOBAL": "/nonexistent-global-config",
    "GIT_AUTHOR_NAME": "Fixture",
    "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
    "GIT_COMMITTER_NAME": "Fixture",
    "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
}

# How far before the clock a written second stands, as `backdate` writes a fixture's files.
SECONDS_BEFORE_THE_CLOCK = 900


def run(directory, *arguments):
    """Run real Git in `directory` and answer what it printed."""
    return subprocess.run(
        [GIT, *arguments],
        cwd=directory,
        env=ENVIRONMENT,
        capture_output=True,
        text=True,
        check=True,
    )


def backdate(root):
    """Set every file and folder of `root`, except `.git`, a quarter of an hour back."""
    seconds = int(time.time()) - SECONDS_BEFORE_THE_CLOCK
    for parent, folders, files in os.walk(root):
        for name in list(folders) + files:
            if name == ".git":
                continue
            path = os.path.join(parent, name)
            os.utime(path, (seconds, seconds), follow_symlinks=False)


def set_second(path, seconds):
    """Set the modification time of `path` to `seconds`, and of no file a link names."""
    os.utime(path, (seconds, seconds), follow_symlinks=False)


def make_checkout(parent):
    """The repository `make_checkout` makes: seven tracked files, staged and committed."""
    root = os.path.join(parent, "checkout")
    os.makedirs(root)
    run(root, "init", "--quiet", "--initial-branch=main")
    os.makedirs(os.path.join(root, "src/deep/er"))
    open(os.path.join(root, "README.md"), "wb").write(b"readme\n")
    open(os.path.join(root, "src/main.rs"), "wb").write(b"fn main() {}\n")
    open(os.path.join(root, "src/deep/er/leaf.txt"), "wb").write(b"x" * 70_000)
    open(os.path.join(root, "empty"), "wb").write(b"")
    open(os.path.join(root, "script.sh"), "wb").write(b"an executable file that is not run\n")
    os.chmod(os.path.join(root, "script.sh"), 0o755)
    os.symlink("src/main.rs", os.path.join(root, "link"))
    open(os.path.join(root, ".gitignore"), "wb").write(b"ignored/\n")
    os.makedirs(os.path.join(root, "ignored/node_modules/pkg"))
    open(os.path.join(root, "ignored/node_modules/pkg/index.js"), "wb").write(b"module.exports = 1;\n")
    os.link(os.path.join(root, "src/main.rs"), os.path.join(root, "ignored/main-link.rs"))
    backdate(root)
    run(root, "add", "--all")
    run(root, "commit", "--quiet", "--message=files")
    return root


def entries(tree):
    """Every entry of the index of `tree`: its path, stored second and stored size."""
    text = run(tree, "ls-files", "--debug").stdout
    found = []
    path = None
    stored = {}
    for line in text.splitlines():
        if not line.startswith(" "):
            if path is not None:
                found.append((path, stored))
            path = line
            stored = {}
            continue
        if "mtime:" in line:
            stored["mtime"] = int(line.split("mtime:")[1].split(":")[0].strip())
        if "size:" in line:
            stored["size"] = int(line.split("size:")[1].split()[0].strip())
    if path is not None:
        found.append((path, stored))
    return found


def modes(tree):
    """The mode of each entry of the index of `tree`, from `git ls-files --stage`."""
    text = run(tree, "ls-files", "--stage").stdout
    found = {}
    for line in text.splitlines():
        fields, path = line.split("\t")
        found[path] = int(fields.split(" ")[0], 8)
    return found


def countable(tree):
    """The tracked paths of `tree` whose entry a refresh counts: not the empty file's."""
    mode_of = modes(tree)
    paths = []
    for path, stored in entries(tree):
        mode = mode_of[path]
        regular = (mode & 0o170_000) in (0o100_000, 0o120_000)
        if regular and stored["size"] != 0:
            paths.append(path)
    return sorted(paths)


def report(label, index_path, tree):
    """Print the count `rewrite_index_stat_with` makes for one index, and why each entry was left out."""
    index_second = int(os.stat(index_path).st_mtime)
    mode_of = modes(tree)
    counted = []
    left_out = []
    for path, stored in entries(tree):
        mode = mode_of[path]
        regular = (mode & 0o170_000) in (0o100_000, 0o120_000)
        if not regular or stored["size"] == 0:
            left_out.append((path, "not an entry a refresh counts"))
            continue
        if stored["mtime"] >= index_second:
            left_out.append(
                (path, "racy: stored second %d >= index second %d" % (stored["mtime"], index_second))
            )
            continue
        stat = os.lstat(os.path.join(tree, path))
        if stat.st_size != stored["size"] or int(stat.st_mtime) != stored["mtime"]:
            left_out.append((path, "size or time differ from the entry"))
            continue
        counted.append(path)
    print(
        "%s: index second %d, %d of %d entries refreshed"
        % (label, index_second, len(counted), len(counted) + len(left_out))
    )
    for path, why in left_out:
        print("    left out %s (%s)" % (path, why))


def index_of(root, worktree):
    """The index file `git worktree add` writes for the linked worktree at `worktree`."""
    return os.path.join(root, ".git", "worktrees", os.path.basename(worktree), "index")


def main():
    parent = tempfile.mkdtemp(dir=sys.argv[1], prefix="the-second-and-the-count-")
    root = make_checkout(parent)
    for number in range(3):
        run(root, "worktree", "add", "--quiet", "--detach", "w%d" % number)
    worktrees = [os.path.join(root, "w%d" % number) for number in range(3)]

    print("== the fixture as main makes it ==")
    report("checkout", os.path.join(root, ".git", "index"), root)
    for number, worktree in enumerate(worktrees):
        report("w%d" % number, index_of(root, worktree), worktree)

    print("== the boundary a whole run met: every countable file in the earlier second ==")
    for number, worktree in enumerate(worktrees):
        earlier = int(time.time()) - SECONDS_BEFORE_THE_CLOCK
        for path in countable(worktree):
            set_second(os.path.join(worktree, path), earlier)
        run(worktree, "update-index", "--refresh")
        set_second(index_of(root, worktree), earlier + 1)
        report("w%d" % number, index_of(root, worktree), worktree)

    print("== the other boundary a whole run met: three countable files in the earlier second ==")
    for number, worktree in enumerate(worktrees):
        earlier = int(time.time()) - SECONDS_BEFORE_THE_CLOCK
        for position, path in enumerate(countable(worktree)):
            set_second(os.path.join(worktree, path), earlier if position < 3 else earlier + 1)
        run(worktree, "update-index", "--refresh")
        set_second(index_of(root, worktree), earlier + 1)
        report("w%d" % number, index_of(root, worktree), worktree)

    print("== what the fixture now does: its files a quarter of an hour old, its index written after them ==")
    for round_number in range(3):
        if round_number > 0:
            time.sleep(1.05)
        for number, worktree in enumerate(worktrees):
            backdate(worktree)
            run(worktree, "update-index", "--refresh")
            report(
                "w%d, round %d" % (number, round_number),
                index_of(root, worktree),
                worktree,
            )


main()
