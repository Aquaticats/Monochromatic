# A pack entry holds the deflated object alone, and `inflate returned -5` names the framing that was added

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/commit/commit_objects_pack.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_objects_pack.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c84ebee5c0`.

Date:
2026-12-07.
Subject:
a pack file written in process,
whose entries hold `blob <size>\0` followed by the object's bytes,
as a loose object does.
`git index-pack`,
`git verify-pack -v` and `git fsck` all refuse it with "pack has bad object at offset N:
inflate returned -5",
while `git cat-file -e` and `git write-tree` accept the same pack and its objects.
Owner's rule this bears on:
a commit through the wrapper adds at most the larger of five seconds and twice real Git's time,
and the route that writes corrections into one pack exists to meet it
(`package/git-policy/cli/SPEC.md`,
the rule's own passage).

## Symptom

Two commands that read a pack's *index* pass,
and every command that reads its *entries* fails:

```text
$ git cat-file -e 5626abf0f72e58d7a153368ba57db4c673c0e171 ;
  echo $?
0
$ git verify-pack -v .git/objects/pack/pack-5eb5bdcd....idx
...pack-5eb5bdcd....pack:
  bad
fatal:
  pack has bad object at offset 12:
  inflate returned -5
$ git fsck --no-dangling
error:
  cannot unpack 5626abf0...
  from .git/objects/pack/pack-5eb5bdcd....pack at offset 12
```

`inflate returned -5` is zlib's `Z_BUF_ERROR`:
the stream could not produce what the entry's header promised.

## Cause

A **loose object** is a file holding the zlib stream of `"<type> <size>\0"` followed by the object's bytes,
because the file carries no header of its own.

A **pack entry** holds that type and size in the entry header,
one to six bytes before the stream,
and its body is the zlib stream of **the object's bytes alone**.
Writing the loose framing into the body makes every entry inflate to `<type> <size>\0` plus the object,
which the header's size denies,
and Git refuses the whole pack.

Real Git never shows the difference in the place one would look,
because `cat-file -e` answers from the `.idx` and never inflates anything,
and `write-tree` builds trees from the names the index holds and never reads a blob.

## Diagnosing it in one command

`git index-pack --stdin` reads a pack and inflates every entry,
so it names the fault and the offset:

```text
$ git -C some-repository index-pack --stdin < mine.pack
fatal:
  pack has bad object at offset 12:
  inflate returned -5
```

To see what a body really inflates to,
and how many bytes it really takes,
ask a decompressor for its unused tail:

```python
d = zlib.decompressobj()
out = d.decompress(pack[13:])          # 12 bytes of pack header,
  then this entry's header
consumed = len(pack) - 13 - len(d.unused_data)
print(out,
  consumed,
  d.eof)
```

A body Git itself wrote for `one\n` prints `b'one\n'`;
a body carrying the loose framing prints `b'blob 4\x00one\n'`.
Comparing an entry with `git pack-objects --stdout` of the same objects settles it too:
Git's own entry for `one\n` is `34` then `789c cb cf 4b e5 02 00 03 de 01 4d`,
one byte of header and twelve of stream.

## The fix

Deflate the object's own bytes,
never the framed form,
and keep the type and size in the entry header.
`package/git-policy/cli/src/native/commit/commit_objects_pack.rs` does that,
and its control asks `git fsck --no-dangling` about the store a correcting commit leaves,
which is the check that catches this class of fault.

## What to check on any pack written in process

- `git index-pack --stdin < the.pack` in a throwaway repository exits 0;
- `git verify-pack -v the.idx` exits 0 and lists every object as `blob`;
- `git cat-file -p <name>` returns the object's bytes,
  not a framed copy of them;
- `git fsck --no-dangling` in the repository the pack was written into exits 0.

`cat-file -e` and `write-tree` alone prove nothing about a pack's entries.

Unapproved and non-final:
the owner declares completion.
