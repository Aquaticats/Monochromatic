# A review of the design for the music player's cache in the music folder, 2026-12-23

By Claude Sonnet,
reading only,
before the design was put to the owner.
Its line numbers are those of [the design](../planning/music-player-cache-in-the-music-folder.md) as it stood in commit `6b64d8567ca`.
The design was changed for each finding;
only the button in Settings that removes the cache was not taken up,
since deleting the hidden folder does it.

**Review of `~/Monochromatic/doc/planning/music-player-cache-in-the-music-folder.md`,
most serious first.**
Line numbers are the design's.
Nothing was changed or run beyond reads and searches.

**1.
Facts carry no measurement identity or kind (lines 87-95).**
- **Sequence:**
  A phone measures with `android:symphonia-0.6+opus-rev-…` and the desktop with `desktop:…` (`android-app/rust/src/service_run.rs:49`,
  `desktop-app/src/peakcache.rs:113`).
  Or one device has updated its policy or meter.
  The other takes the "level" over on size and time alone.
- **Lost:**
  Levels from another meter,
  policy or decoder are used as current.
  A probe estimate can replace an exact scan,
  and a builder has no rule for two levels for one file.
- **Fix:**
  Store `CacheIdentity` and `DecisionKind` in each record or in the file header.
  Say which identities are accepted across platforms,
  and that exact beats estimate.
  If the Android and desktop stacks are not accepted as each other's,
  no levels cross them,
  which contradicts lines 355-356.

**2. "A complete look" deletes facts that are still wanted (lines 96-97,
110-115).**
- **Sequences:**
  - `Music/Artist` is opened and uses the cache in `Music`.
    A complete look at the opened folder removes every fact outside `Artist`.
  - A sync or restore is half done,
    or the card goes away mid-listing (the Android report saw a null cursor,
    not an error),
    or one subfolder is unreadable.
- **Lost:**
  Measured levels.
  Unchanged files from other devices are not read again,
  so their copies do not come back.
- **Fix:**
  Remove only inside the subtree that was listed with no error.
  Mark records as gone and keep the levels until compaction after a later complete look agrees.

**3.
A torn record can cost the whole file,
or everything written afterwards (lines 382-389,
450-456).**
- **Sequence A:**
  The app is killed or the disk fills mid-append.
  At the next launch it appends after the half record.
  A reader that stops at the first bad checksum never sees anything after it.
- **Sequence B:**
  A builder takes "highest number whose checksums hold" (line 454) literally.
  One torn tail rejects the newest file,
  and the older one was already deleted (line 453).
- **Lost:**
  All later facts and listening state,
  or all of them.
- **Fix:**
  A bad tail invalidates only the tail.
  Before the first append,
  truncate to the last good record or write a new numbered file.
  Say what happens with a bad record in the middle.

**4.
Two writers can share one random number (lines 78-80).**
- **Sequences:**
  - Android Auto Backup or device transfer carries the number to a new phone while the old one stays in use.
    `allowBackup` is true,
    and the rules in `res/xml` exclude only the files they name.
  - A home folder is copied to a second computer.
  - Two desktop processes run at once.
    I found no single-instance guard.
- **Lost:**
  Interleaved appends,
  sync conflict copies,
  and one writer deleting the other's compacted file.
- **Fix:**
  Keep the number out of backup and transfer.
  Take a lock per installation on desktop.
  Before appending,
  take a new number if the file's length or tail is not what was last written.
  Define which file names are read,
  so that conflict copies are either read or ignored on purpose.

**5.
Matching on size and time alone uses wrong levels (lines 87-89).**
- **Sequence:**
  On FAT,
  or with whole-second or album-stamped times,
  two different songs share size and time.
  The rule requires no path or name.
- **Lost:**
  One song plays at another's level.
- **Fix:**
  Require the path,
  or the file name plus folder,
  as `truepeak-core` already does for coarse times (privacy design,
  section 5).

**6.
The fallback check opens files one by one (lines 81-89,
120-121).**
- **Sequence:**
  A library is copied or synced without preserving times,
  or a FAT card is read with a shifted zone.
  The next normal launch finds another device's file,
  no time matches,
  and "or the same content" computes a content ID for each file.
- **Also:**
  - The new design drops the old 15-minute rule for FAT times.
  - Matching another device's records against unmeasured files needs their size and time,
    which the own facts file does not hold.
  - Carrying over the encrypted cache needs a lookup for each file.
- **Lost:**
  The owner's rule that files are not gone through one by one at a normal launch.
- **Fix:**
  Never read content just to take something over.
  Do it only when the file is opened for playing or measuring,
  keep the foreign record until then,
  and apply the FAT time rule.
  Also say whether the launch list comes from the facts file.
  It holds only measured tracks (line 100),
  so it cannot be the list as written.

**7.
The listening state has no working rule (lines 98-105,
357).**
- **Sequence:**
  The computer has an old state of its own.
  You listen on the phone and sync.
  At launch the computer uses its own (line 98),
  but the planned page promises "the place where another device stopped" (line 357).
- **Second sequence:**
  The track changes,
  the write to the folder fails or is delayed,
  and the app is killed.
  The bare position in the app folder is then applied to the previous track,
  or to another library's track.
- **Missing:**
  - What "newest" is measured by.
    With a clock set ahead,
    one device wins forever.
  - What the state contains (volume,
    mode,
    can't-play list).
- **Lost:**
  The place you stopped.
- **Fix:**
  Decide whether a newer state from another device wins,
  and order states by something better than wall time alone or say that wall time is accepted.
  Store the position together with its library and track.
  The owner's words decide only that the listening state stands there readable,
  not which device's state is used.

**8.
Levels measured while writing fails are stranded (lines 108-109,
120-121,
286-311).**
- **Sequence A:**
  The drive is full,
  levels go "in this app",
  the app exits,
  and room returns.
  Nothing says where they were kept or that they are written back.
- **Sequence B:**
  The one-time carry-over runs while the keyring is locked,
  finds nothing,
  and is recorded as done.
- **Lost:**
  Levels measured during the outage,
  or all levels from the old cache.
- **Fix:**
  Persist pending records in the app folder and append them at the next successful write.
  Mark carry-over done only after the old store opened and the results were written.

**9.
Deleted music stays named,
and nobody is told in the writable case (lines 96-97,
116,
363,
423-431).**
- **Sequence:**
  A track is deleted.
  Its record stays in the appended file until compaction.
  It also stays in other devices' files,
  in a retired or reinstalled app's files (never deleted),
  in the child cache "left where it is",
  and in the sync service's history.
- **Second sequence:**
  You copy the folder to a friend's stick.
  Your last track and position go with it.
- **Effect:**
  Line 97's claim that the cache does not go on naming deleted music is false.
  A user with a writable folder gets no notice;
  only the read-only page says who can read it.
- **Fix:**
  Compact after removals,
  or narrow the claim.
  Add one settings line for writable folders that says what is written there,
  with the link and a way to remove it.
  Widen the open question to copied and synced folders,
  not just shared ones.

**10. "Use the cache of the dir above" is underspecified (lines 110-117).**
- **Sequences:**
  - `Music/Artist` was opened first and has its own cache.
    Looking upward from it,
    one builder takes its own cache and another takes `Music`'s.
  - A cache once made in `$HOME` or at a drive root captures every folder below,
    and the app writes outside the opened folder.
  - Finding caches "further down" requires walking the tree.
- **Lost:**
  A split listening state,
  and facts written to a place the user did not open.
- **Fix:**
  Say whether the topmost or nearest ancestor wins over one's own.
  Stop at the mount point and at the home folder.
  Say that lower caches are noticed only during a listing that happens anyway.

**11.
Several notices name causes the app cannot know (lines 188-197,
232-268,
319-326).**
- **Sequences:**
  - Read-only storage and a provider that takes no files both lack `FLAG_DIR_SUPPORTS_CREATE`.
    The first gets "Files from this app can be played".
    The report tested neither case.
  - macOS privacy protection,
    Windows Controlled Folder Access,
    AppArmor,
    a sandbox or your own `chmod` refuse a write.
    You are told the folder "belongs to another account".
  - Neither report shows Android can see a card lock or a read-only connection.
- **Fix:**
  Recognize "another account" only when the folder's owner differs.
  Never infer "another app" for the system storage provider.
  Lines 326-329 already require each situation to be produced first,
  so mark these texts as waiting on that.
- **Smaller point:**
  "A card that is taken out and put back keeps its grant" (line 474) rests only on an emulator `sm unmount`.

**12.
Other things two builders would do differently.**
- The hidden folder's name,
  the file names,
  the header and version,
  and the handling of a newer format.
- How a removal is recorded,
  and when to compact.
- Where "last taken over" is stored.
- How writability is probed.
  A probe file at each open starts a sync (lines 67-70).
- Whether the desktop watcher ignores the app's own writes.
  It watches the root and drops only access events (`desktop-app/src/change_set.rs`,
  `watch.rs`);
  the no-wake trial was Android only.

**Checked and found right:**
- There is no `releasePersistableUriPermission` call in the Android sources.
- The format figures match the audit (about 1 ms;
  206 and 577 ms;
  118 B;
  8 KB;
  232 and 78 of 512;
  114 and 215 MB).
- These Android points match the report for the emulator it used:
  the hidden folder,
  no one-step replace,
  the picker's refusals,
  the refusal to write non-media files into Music,
  and the 512-grant cap (from source only).
- Normalization gain is capped at 1.0 (`truepeak-core/src/gain.rs`),
  so a wrong level cannot boost a track above its native loudness.

I did not check the phone's grant mode,
the owner's sync behaviour,
or the linked AOSP `ActionHandler.java`.
