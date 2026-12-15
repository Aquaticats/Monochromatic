# One of pCloud's two download hosts sends a corrupt copy of one Kopia index file, and Kopia 0.23.1 refuses the whole repository

Unapproved and non-final:
written by a Claude Code session from its own runs on this workstation on 2026-12-15.
The owner has reviewed nothing here.

## Symptom

Every Kopia command that opens the repository on the pCloud mount fails:

```text
# kopia repository status, 2026-12-15T15:56:45-05:00
unable to open repository: unable to create shared content manager: error loading indexes:
error downloading indexes: error loading index blob xs16_34456717d91c42bd694f9d044c0d99f3-sc9f23a909efa2a37-c1:
decrypt blob: error decrypting BLOB ...: unable to decrypt content: cipher: message authentication failed
```

It reads like a broken repository.
It was one bad download.

## Root cause

pCloud's `getfilelink` offered two hosts for the file.
One sent bytes that match the SHA-256 pCloud's own `checksumfile` records;
the other sent the same length with one damaged stretch:

- 15,493,993 bytes in both.
- 214,345 bytes differ,
  all between offsets 13,369,344 and 13,584,559.
- The first offset is 51 times 262,144,
  so the damage begins on a 256 KiB boundary.

The corrupt host's name began `eny`,
the good one's `ede`,
and the corrupt one was listed first each time.
That the first is a cache near this machine and the second is the store is a guess from the names.

Three layers then kept the bad bytes:

- The pCloud client takes the first host that answers and checks no checksum on an ordinary file,
  so the mount served them.
- Its page cache is keyed by the file's content hash,
  and held all 3,783 pages of the file,
  some last used on 2026-11-10.
- Kopia stores a downloaded index in `~/.cache/kopia/<repository>/index-blobs/` before it decrypts it,
  so it went on failing from its own cache.

Kopia refuses because it must:
that file is the only index of epoch 16.

## Verification

Version under test:
Kopia 0.23.1-3,
the pCloud client fork at its merge of pull request 209.

The session compared every repository file that is not a data pack with `checksumfile`:
1,324 of 1,325 equal,
this one different.

A scratch copy of those files,
opened read only with its own configuration and an empty cache:

- with the corrupt bytes:
  the same refusal;
- with the good bytes:
  it opens,
  with 539 snapshots from 10 sources.

## Verified workarounds

### Let Kopia read the good bytes once

1.  Save the copy from the host whose SHA-256 equals `checksumfile`.
    Both copies are kept at `/mnt/encrypted/kopia-index-blob-xs16-good-and-corrupt-copies-2026-12-15/`.
2.  Move the file's entry out of `~/.cache/kopia/<repository>/index-blobs/xs/`.
3.  Open the repository once in a private mount namespace where the good copy covers the file:

    ```sh
    # nothing outside this one process sees the bind mount
    unshare --user --map-root-user --mount sh -c '
      mount --bind <the good copy> <the file on the mount>
      kopia repository status'
    ```

After that `kopia repository status` works without the namespace,
from Kopia's cache.

That alone holds only while the cache does.

### Let Kopia's full maintenance retire the file

Full maintenance folds settled epochs into one range index once at least seven have passed the last one
([`getRangeToCompact`](https://github.com/kopia/kopia/blob/v0.23.1/internal/epoch/epoch_manager.go#L616-L632)),
and a later open reads the range file in their place.
Kopia runs it by itself after a command that ended without an error,
when it is due.
Here it wrote the range index of epochs 12 to 19 at 2026-12-15T16:22:01-05:00.

Read afterwards,
with the mount still serving the corrupt bytes:
the repository opened read only with an empty cache,
fetched the two range files and no single-epoch file,
and listed its snapshots.
So the damaged file is no longer read.

Tradeoff:
maintenance also collects contents no snapshot uses.
Beside it,
each new snapshot lets the retention policy expire old ones of its source,
counted back from the newest:
262 hourly snapshots of 2026-11-02 to 2026-11-16 went that way on this first run after a month,
by the policy's own numbers.

## What does not work

- Writing the good bytes back at the same path,
  by a new file renamed over the old.
  pCloud gave it a new file number and the same content hash,
  the same host still sent the corrupt bytes,
  and the mount still returned them.
- The namespace alone,
  with the corrupt copy still in Kopia's cache.

Not tried,
on purpose:
`kopia index recover`,
which rebuilds indexes from 1.2 TiB of packs read through the same hosts,
and a new repository,
which the owner allowed only if the data were in fact broken.

## Upstream filing decision

Nothing is filed.
The corrupt host is pCloud's to mend,
and writing to pCloud is the owner's decision.
No search of pCloud's or Kopia's trackers for the same report has been made.

## What stays open

Whether any data pack is served corrupt too.
The 10,316 packs were not compared:
`checksumfile` speaks for pCloud's record and not for what a host sends.
A read-back of one percent of the files of each source's newest snapshot ran from 2026-12-15T16:23:04-05:00
to 16:51:01.
All ten sources ended with no error:
Kopia found every object the ten snapshots name in its index,
and read,
decrypted and checked 2,988 files,
about 16.4 GB.
One source of ten files had none drawn.
So the backup can be restored as far as this sample shows,
and no second corrupt file was met.
What the pCloud client already held in its local cache it served from there,
so a clean read says what the mount gives and not what each host sends.
