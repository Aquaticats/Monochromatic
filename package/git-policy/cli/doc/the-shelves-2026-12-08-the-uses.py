#!/usr/bin/env python3
"""The uses between the shelves the group file makes, the shelves that use each
other, and the fewest uses that would have to go for the shelves to stand in
one order from the bottom.

Run from the worktree root:

    python3 package/git-policy/cli/doc/the-shelves-2026-12-08-the-uses.py

The fewest uses is exact: it is the smallest number of folder uses lost by a
set of shelf directions whose removal leaves every set of shelves that reach
each other acyclic, solved as a linear ordering program by scipy's HiGHS
through `scipy.optimize.milp`. Each lost direction costs 1000 for each of its
folder uses and 1 more, so the uses are minimized first and two orders that
lose the same uses are told apart by losing fewer directions; no shelf makes
more than 1000 uses, so 1000 is above every count it outweighs.
"""

import json
from itertools import combinations

from scipy.optimize import Bounds, LinearConstraint, milp
import numpy as np

DATA = "doc/planning/cli-git-source-layout-groups.json"
GROUP_FILE = (
    "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json"
)
LIFTS = "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json"

data = json.load(open(DATA))
rescan = data["after_the_reformat"]
placements = rescan["placements"]
folder_placement = rescan["folder_placement"]
new_target_folders = rescan["new_target_folders"]
target_folder_uses = rescan["target_folder_uses"]
group_file = json.load(open(GROUP_FILE))
lifts = json.load(open(LIFTS))

folded = set(lifts["folded into the program"])
shelves = group_file["shelves"]
rows = group_file["target_folders"]

type_target_folders = set()
for crate, folder, _file in placements.values():
    if folder != "" and crate != "":
        type_target_folders.add(f"{crate}/{folder}")
for written in folder_placement.values():
    for row in written:
        type_target_folders.add(row["target"])
for one in new_target_folders:
    type_target_folders.add(one)

shelf_of_folder = {}
for name, shelf in shelves.items():
    for child in shelf["children"]:
        shelf_of_folder[child] = name


def shelf_of(key):
    crate, folder = key.split("/")[0], key.split("/")[1]
    if crate == "cli" or crate in folded:
        return shelf_of_folder.get(folder)
    return None


uses = []
outside = []
for source, targets in target_folder_uses.items():
    from_shelf = shelf_of(source)
    if from_shelf is None:
        continue
    for target in targets:
        to_shelf = shelf_of(target)
        if to_shelf is None:
            outside.append((source, target))
            continue
        if from_shelf == to_shelf:
            continue
        uses.append((source, target, from_shelf, to_shelf))

pairs_behind = {}
for source, target, from_shelf, to_shelf in uses:
    pairs_behind.setdefault((from_shelf, to_shelf), set()).add(
        f"{source.split('/')[1]} uses {'/'.join(target.split('/')[1:])}"
    )

directions = sorted(pairs_behind)
names = sorted({one[0] for one in directions} | {one[1] for one in directions})
index_of = {name: index for index, name in enumerate(names)}
reaches = {name: set() for name in names}
for left, right in directions:
    reaches[left].add(right)


def strongly_connected():
    """The sets of two or more shelves that reach each other, by Tarjan's walk."""
    index = {}
    low = {}
    on_stack = set()
    stack = []
    sets = []
    counter = [0]

    def visit(v):
        index[v] = counter[0]
        low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        on_stack.add(v)
        for w in sorted(reaches[v]):
            if w not in index:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in on_stack:
                low[v] = min(low[v], low[w])
        if low[v] != index[v]:
            return
        found = []
        while True:
            w = stack.pop()
            on_stack.discard(w)
            found.append(w)
            if w == v:
                break
        sets.append(sorted(found))

    for v in names:
        if v not in index:
            visit(v)
    return sorted([one for one in sets if len(one) > 1], key=len, reverse=True)


def fewest_uses_to_go(group):
    """The exact fewest uses whose loss leaves this set of shelves acyclic."""
    size = len(group)
    local = {name: i for i, name in enumerate(group)}
    inside = [
        (left, right)
        for left, right in directions
        if left in local and right in local
    ]
    # One binary per ordered pair: the binary of (i, j) is 1 when i stands before j.
    slots = {}
    count = 0
    for i, j in combinations(range(size), 2):
        slots[(i, j)] = count
        slots[(j, i)] = count + 1
        count += 2
    variables = count

    objective = np.zeros(variables)
    for left, right in inside:
        i, j = local[left], local[right]
        # The use left -> right is lost when right stands before left.
        objective[slots[(j, i)]] += 1000 * len(pairs_behind[(left, right)]) + 1

    rows_of_the_program = []
    lower = []
    upper = []
    # Every pair stands one way only.
    for i, j in combinations(range(size), 2):
        entry = np.zeros(variables)
        entry[slots[(i, j)]] = 1
        entry[slots[(j, i)]] = 1
        rows_of_the_program.append(entry)
        lower.append(1)
        upper.append(1)
    # The order is a total order: no three shelves run in a circle.
    for i, j, k in combinations(range(size), 3):
        for a, b, c in ((i, j, k), (i, k, j), (j, i, k), (j, k, i), (k, i, j), (k, j, i)):
            entry = np.zeros(variables)
            entry[slots[(a, b)]] = 1
            entry[slots[(b, c)]] = 1
            entry[slots[(a, c)]] = -1
            rows_of_the_program.append(entry)
            lower.append(-np.inf)
            upper.append(1)

    answer = milp(
        c=objective,
        constraints=[LinearConstraint(np.array(rows_of_the_program), lower, upper)],
        integrality=np.ones(variables),
        bounds=Bounds(0, 1),
        options={"time_limit": 600.0, "mip_rel_gap": 0.0},
    )
    if not answer.success:
        raise SystemExit(f"the order program did not solve: {answer.message}")
    pick = answer.x
    # The position of each shelf: the number of shelves that stand before it.
    before_count = {}
    for left in group:
        before_count[left] = sum(
            1
            for right in group
            if left != right and pick[slots[(local[right], local[left])]] > 0.5
        )
    order = sorted(group, key=lambda name: before_count[name])
    position = {name: i for i, name in enumerate(order)}
    removed = [
        (left, right)
        for left, right in inside
        if position[left] > position[right]
    ]
    lost = sum(len(pairs_behind[one]) for one in removed)
    return order, removed, lost


print(f"target folders of the placement data: {len(type_target_folders)}")
print(f"rows in the group file: {len(rows)}")
print(
    f"shelves: {len(shelves)} "
    f"(groups {sum(1 for one in shelves.values() if one['kind'] == 'group')}, "
    f"entries {sum(1 for one in shelves.values() if one['kind'] == 'entry')})"
)
print(f"uses of one shelf by another: {len(uses)}")
print(f"shelf directions with a use behind them: {len(directions)}")
print(f"folder pairs behind the directions: {sum(len(one) for one in pairs_behind.values())}")
print(f"uses that leave the program for a lifted library: {len(outside)}")

mutual = [
    (left, right)
    for left, right in directions
    if left < right and (right, left) in pairs_behind
]
print(f"\n## the shelves that use each other ({len(mutual)} pairs)")
for left, right in mutual:
    print(f"\n{left} <-> {right}")
    for pair in sorted(pairs_behind[(left, right)]):
        print(f"  {left} -> {right}: {pair}")
    for pair in sorted(pairs_behind[(right, left)]):
        print(f"  {right} -> {left}: {pair}")

sets = strongly_connected()
print("\n## the fewest uses that would have to go")
print(f"shelves on the graph: {len(names)}")
print(f"sets of two or more shelves that reach each other: {len(sets)}")
for one in sets:
    print(f"  a set of {len(one)} shelves: {', '.join(one)}")
total = 0
for one in sets:
    order, removed, lost = fewest_uses_to_go(one)
    total += lost
    print(f"\nset of {len(one)} shelves")
    print(f"fewest uses to go inside it: {lost}")
    print(f"order from the bottom: {' -> '.join(order)}")
    for left, right in sorted(removed):
        print(f"  remove {left} -> {right} ({len(pairs_behind[(left, right)])} uses):")
        for pair in sorted(pairs_behind[(left, right)]):
            print(f"    {pair}")
print(f"\nfewest uses to go over the whole graph: {total}")
