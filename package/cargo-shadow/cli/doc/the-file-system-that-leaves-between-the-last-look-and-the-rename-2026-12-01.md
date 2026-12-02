# The file system that leaves between the last look and the rename

Status:
**unapproved and non-final**.
Written by the round that answers issue 6856,
the window issue 6842 left open.
The owner declares completion.

## What this round answers

Issue 6856:
the cleanup pass asks the kernel, at the moment its rule would answer on the mount table
alone, whether a file system is still mounted at a folder the table named
(merge `37170653dd`,
issue 6842).
The removal that follows that question is a protocol of several steps
(`src/lean_idle_trees/qualified_tree_removal.rs`):
the profile directories' locks,
the tree's activity read again,
a scan of every process,
the tree's identity read,
and the rename into the trash.
A file system unmounted inside that protocol is still read as mounted,
and the tree is removed although its workspace only went away with its file system.

The bar this counts against is the project's own
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The cleanup timer's bar"),
and its rule for a finding is that it goes to a fix round and a new alpha.

The base this round works on is commit `85ce34dfd5` of `main`.

This page is the round's report,
one section per step of the brief.

## Step 1: the state built for real

To be written.

## Step 2: the ways

To be written.

## Step 3: the way built, and what it leaves

To be written.

## Step 4: the control in the crate's own suite

To be written.

## Step 5: the cost, as a ratio to the pass before it

To be written.

## Step 6: the words

To be written.

## What is left, for the project's owner

To be written.

## What was run

To be written.

## What was not verified, what this round chose, and what was not run

To be written.
