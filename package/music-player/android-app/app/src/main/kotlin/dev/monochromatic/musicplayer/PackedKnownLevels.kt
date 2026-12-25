// Known levels of tracks the app's list does not hold, kept in packed arrays instead of a map entry with a string.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the folder's owner and its tests see the map without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * What:     `BYTE_MASK` reads a Kotlin `Byte` as an unsigned number from 0 to 255.
 * Why:      hashing UTF-8 bytes must not treat their high bit as a minus sign.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const BYTE_MASK = 0xff;
 * ```
 */
private const val BYTE_MASK: Int = 0xFF

/**
 * What:     `HASH_MULTIPLIER` is the multiplier of the running byte hash.
 * Why:      it gives each byte position a different weight so nearby keys spread their slots.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HASH_MULTIPLIER = 31;
 * ```
 */
private const val HASH_MULTIPLIER: Int = 31

/**
 * What:     `HASH_SHIFT` is the number of high hash bits mixed into the low ones.
 * Why:      the table uses the low bits as a slot, so mixing spreads short keys' low-bit patterns.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HASH_SHIFT = 16;
 * ```
 */
private const val HASH_SHIFT: Int = 16

/**
 * What:     `FOUR_SLOTS` is the multiplier of the three-quarter load limit's numerator.
 * Why:      one multiplication checks whether the next insert would fill three quarters.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const FOUR_SLOTS = 4;
 * ```
 */
private const val FOUR_SLOTS: Int = 4

/**
 * What:     `TABLE_SHARE` is the numerator of the three-quarter load limit.
 * Why:      open addressing slows down near a full table and the limit keeps chains short.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TABLE_SHARE = 3;
 * ```
 */
private const val TABLE_SHARE: Int = 3

/**
 * What:     `FIRST_TABLE` is the table's first size in slots.
 * Why:      a power of two lets a slot be the hash's low bits without a division.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const FIRST_TABLE = 16;
 * ```
 */
private const val FIRST_TABLE: Int = 16

/**
 * What:     `FIRST_ENTRIES` is the first number of value slots kept.
 * Why:      a small start keeps an empty map small and the arrays double when they fill.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const FIRST_ENTRIES = 64;
 * ```
 */
private const val FIRST_ENTRIES: Int = 64

/**
 * What:     `KEY_BLOCK_BYTES` is the size of each block of key bytes.
 * Why:      keys lie in a few large blocks, so a million keys do not make a million strings or byte arrays.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const KEY_BLOCK_BYTES = 1 << 16;
 * ```
 */
private const val KEY_BLOCK_BYTES: Int = 1 shl HASH_SHIFT

/**
 * What:     `NONE_SLOT` marks a slot table position that was never used.
 * Why:      the table stores an entry number plus one, so zero means no entry.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const NONE_SLOT = 0;
 * ```
 */
private const val NONE_SLOT: Int = 0

/**
 * What:     `TOMBSTONE` marks a slot table position whose entry was removed.
 * Why:      a removed entry still ends a probe chain until a later insert reuses its place.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TOMBSTONE = -1;
 * ```
 */
private const val TOMBSTONE: Int = -1

/**
 * What:     `class PackedKnownLevels` maps a track's address to its known level, keeping key bytes in blocks and
 *           the four level values in parallel arrays with an open-addressing table of entry numbers.
 * Why:      a million songs held by address cost a few bytes each in arrays and their key bytes once, instead of a
 *           String, a map node and a KnownTrack object for every song.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedKnownLevels { get(key: string): KnownTrack | undefined; set(key: string, value: KnownTrack): void; }
 * ```
 */
internal class PackedKnownLevels {
    // What:     the key's bytes live in blocks of `ByteArray`; the scratch buffer encodes the key being looked up.
    // Why:      lookups compare bytes without making a String or a new byte array for each song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Uint8Array(0);
    // ```
    /** Blocks of the keys' UTF-8-like bytes. */
    private var keyBlocks: ArrayList<ByteArray> = ArrayList()

    /** Bytes used in the last key block. */
    private var keyUsed: Int = 0

    /** Room of the reusable encoding buffer. */
    private var scratch: ByteArray = ByteArray(0)

    // What:     each entry is one slot of parallel arrays, present when `present[index]` is 1.
    // Why:      the table holds a number per slot, not an object; removal pushes the slot on a free list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let present = new Uint8Array(64); const free = new Int32Array(64);
    // ```
    /** Whether each entry slot holds a live key. */
    private var present: ByteArray = ByteArray(FIRST_ENTRIES)

    /** Block of each entry's key. */
    private var keyBlock: IntArray = IntArray(FIRST_ENTRIES)

    /** Start of each entry's key bytes in its block. */
    private var keyStart: IntArray = IntArray(FIRST_ENTRIES)

    /** Length of each entry's key bytes. */
    private var keyLength: IntArray = IntArray(FIRST_ENTRIES)

    /** Hash of each entry's key. */
    private var hashes: IntArray = IntArray(FIRST_ENTRIES)

    /** Gain of each entry, NaN when none. */
    private var gains: FloatArray = FloatArray(FIRST_ENTRIES)

    /** Kind of each entry's level. */
    private var kinds: ByteArray = ByteArray(FIRST_ENTRIES)

    /** Peak of each entry, NaN when none. */
    private var peaks: FloatArray = FloatArray(FIRST_ENTRIES)

    /** Length of each entry, NaN when none. */
    private var seconds: DoubleArray = DoubleArray(FIRST_ENTRIES)

    /** Entry slots that were removed and may be used again. */
    private var free: IntArray = IntArray(FIRST_ENTRIES)

    /** Number of slots on [free]. */
    private var freeCount: Int = 0

    /** Number of entry slots ever made. */
    private var entries: Int = 0

    /** Number of live entries. */
    private var live: Int = 0

    /** Number of removed table slots still in the probe chains. */
    private var tombstones: Int = 0

    /** Table of entry numbers plus one, zero for never used and -1 for a tombstone. */
    private var slots: IntArray = IntArray(FIRST_TABLE)

    /** Slot where the last [probe] found its entry or the place to insert it. */
    private var probeSlot: Int = 0

    /** Number of live entries. */
    val size: Int get() = live

    /** Whether no entry is held. */
    val isEmpty: Boolean get() = live == 0

    // What:     `get(key)` packs the key into the scratch buffer, hashes it and probes the table.
    // Why:      a question about one song answers in one key scan and a few byte comparisons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get(key: string): KnownTrack | undefined {
    //   if (!this.pack(key)) return undefined;
    //   const index = this.probe(this.hashOf(length), length);
    //   return index < 0 ? undefined : new KnownTrack(...);
    // }
    // ```
    /** The level kept for [key], or null when none is. */
    fun get(key: String): KnownTrack? {
        /** Bytes of [key] in the scratch buffer. */
        val length: Int = packKey(key)
        /** Entry found, or -1. */
        val index: Int = probe(hashOf(length), length)
        if (index < 0) {
            return null
        }
        return KnownTrack(
            gain = gains[index].takeUnless { it.isNaN() },
            kind = kinds[index],
            peak = peaks[index].takeUnless { it.isNaN() },
            seconds = seconds[index].takeUnless { it.isNaN() },
        )
    }

    // What:     `set(key, track)` updates the existing entry or appends one, removing when the track is empty.
    // Why:      one operation serves a new level, a changed level and a forgotten level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // set(key: string, track: KnownTrack | null) {
    //   if (!track || track.isEmpty) { this.remove(key); return; }
    //   ...
    // }
    // ```
    /** Keeps [track] under [key], or forgets [key] when [track] is null or knows nothing. */
    fun set(key: String, track: KnownTrack?) {
        if (track == null || track.isEmpty) {
            remove(key)
            return
        }
        /** Bytes of [key] in the scratch buffer. */
        val length: Int = packKey(key)
        /** Hash of those bytes. */
        val hash: Int = hashOf(length)
        growBeforeInsert()
        /** Entry found or -1. */
        var index: Int = probe(hash, length)
        if (index >= 0) {
            writeValue(index, track)
            return
        }
        index = allocateEntry()
        /** Where the key bytes begin in their block. */
        val start: Int = storeKey(length)
        present[index] = 1
        keyBlock[index] = keyBlocks.size - 1
        keyStart[index] = start
        keyLength[index] = length
        hashes[index] = hash
        writeValue(index, track)
        live += 1
        if (slots[probeSlot] == TOMBSTONE) {
            tombstones -= 1
        }
        slots[probeSlot] = index + 1
    }

    // What:     `remove(key)` finds the entry and makes its table slot a tombstone.
    // Why:      a song that changed or left no longer answers; the slot may be used by a later key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remove(key: string): boolean { const i = this.probe(...); if (i < 0) return false; ... }
    // ```
    /** Forgets [key], answering whether it was held. */
    fun remove(key: String): Boolean {
        if (live == 0) {
            return false
        }
        /** Bytes of [key] in the scratch buffer. */
        val length: Int = packKey(key)
        /** Entry found, or -1. */
        val index: Int = probe(hashOf(length), length)
        if (index < 0) {
            return false
        }
        slots[probeSlot] = TOMBSTONE
        present[index] = 0
        tombstones += 1
        live -= 1
        free[freeCount] = index
        freeCount += 1
        if (live == 0) {
            clear()
        } else if (tombstones > FIRST_ENTRIES && tombstones > live) {
            rehash(tableFor(live))
        }
        return true
    }

    /** Forgets every entry and lets the old blocks and arrays go. */
    fun clear() {
        keyBlocks = ArrayList()
        keyUsed = 0
        scratch = ByteArray(0)
        present = ByteArray(FIRST_ENTRIES)
        keyBlock = IntArray(FIRST_ENTRIES)
        keyStart = IntArray(FIRST_ENTRIES)
        keyLength = IntArray(FIRST_ENTRIES)
        hashes = IntArray(FIRST_ENTRIES)
        gains = FloatArray(FIRST_ENTRIES)
        kinds = ByteArray(FIRST_ENTRIES)
        peaks = FloatArray(FIRST_ENTRIES)
        seconds = DoubleArray(FIRST_ENTRIES)
        free = IntArray(FIRST_ENTRIES)
        freeCount = 0
        entries = 0
        live = 0
        tombstones = 0
        slots = IntArray(FIRST_TABLE)
        probeSlot = 0
    }

    // What:     `packKey` encodes the key the way `PackedTracks` encodes paths into the reusable scratch buffer.
    // Why:      the key's bytes are hashed and compared without allocating a new array on every lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function packKey(key: string): number { /* packInto(key, 0, key.length, scratch, 0) */ }
    // ```
    /** Packs [key] into the scratch buffer and answers its byte count. */
    private fun packKey(key: String): Int {
        /** Room the longest outcome needs. */
        val most: Int = key.length * MOST_BYTES_PER_CHAR
        if (scratch.size < most) {
            scratch = ByteArray(most)
        }
        return packInto(key, 0, key.length, scratch, 0)
    }

    /** Hash of the first [length] bytes of the scratch buffer. */
    private fun hashOf(length: Int): Int {
        /** Running hash. */
        var hash = 1
        for (at in 0 until length) {
            hash = hash * HASH_MULTIPLIER + (scratch[at].toInt() and BYTE_MASK)
        }
        // What:     `ushr HASH_SHIFT` moves the high bits down and `xor` mixes them in.
        // Why:      spreads short keys' low-bit patterns over the whole slot index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (hash ^ (hash >>> 16)) | 0;
        // ```
        return hash xor (hash ushr HASH_SHIFT)
    }

    // What:     `probe` walks the table from the hash's slot until it finds the key or an empty slot.
    // Why:      equal keys always land in one chain; [probeSlot] tells where an update or insert goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function probe(hash: number, length: number): number { ... }
    // ```
    /** Entry index for the scratch key, or -1 with [probeSlot] at its place. */
    private fun probe(hash: Int, length: Int): Int {
        /** Current table position. */
        var at: Int = hash and (slots.size - 1)
        /** First tombstone seen, or -1. */
        var firstTombstone = -1
        while (true) {
            /** Value in the table slot. */
            val held: Int = slots[at]
            if (held == NONE_SLOT) {
                probeSlot = if (firstTombstone >= 0) firstTombstone else at
                return -1
            }
            if (held == TOMBSTONE) {
                if (firstTombstone < 0) {
                    firstTombstone = at
                }
            } else {
                /** Entry number the slot names. */
                val index: Int = held - 1
                if (present[index].toInt() != 0 && hashes[index] == hash && sameKey(index, length)) {
                    probeSlot = at
                    return index
                }
            }
            at = (at + 1) and (slots.size - 1)
        }
    }

    // What:     `sameKey` compares the entry's key bytes with the scratch buffer byte by byte.
    // Why:      no String is made and two keys differing in letter case or in bytes above ASCII stay different.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function sameKey(index: number, length: number): boolean { ... }
    // ```
    /** Whether entry [index] holds the same byte run as [length] bytes of scratch. */
    private fun sameKey(index: Int, length: Int): Boolean {
        if (keyLength[index] != length) {
            return false
        }
        /** Block of the stored key. */
        val block: ByteArray = keyBlocks[keyBlock[index]]
        /** Start of the stored key. */
        val start: Int = keyStart[index]
        for (at in 0 until length) {
            if (block[start + at] != scratch[at]) {
                return false
            }
        }
        return true
    }

    // What:     `storeKey` copies the packed key into a key block and answers its start offset.
    // Why:      each key's bytes are kept once; a key longer than a block gets a block of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function storeKey(length: number): number { ... }
    // ```
    /** Stores [length] bytes of scratch in a key block and answers the start. */
    private fun storeKey(length: Int): Int {
        if (keyBlocks.isEmpty() || keyUsed + length > keyBlocks.last().size) {
            keyBlocks.add(ByteArray(maxOf(KEY_BLOCK_BYTES, length)))
            keyUsed = 0
        }
        /** Block written. */
        val block: ByteArray = keyBlocks.last()
        /** Where the key begins. */
        val start: Int = keyUsed
        scratch.copyInto(block, start, 0, length)
        keyUsed += length
        return start
    }

    /** Writes [track]'s values into entry [index]. */
    private fun writeValue(index: Int, track: KnownTrack) {
        gains[index] = track.gain ?: Float.NaN
        kinds[index] = track.kind
        peaks[index] = track.peak ?: Float.NaN
        seconds[index] = track.seconds ?: Double.NaN
    }

    /** Takes a free entry slot or adds one. */
    private fun allocateEntry(): Int {
        if (freeCount > 0) {
            freeCount -= 1
            return free[freeCount]
        }
        if (entries == present.size) {
            growEntries()
        }
        /** The new slot's number. */
        val index: Int = entries
        entries += 1
        return index
    }

    /** Doubles the entry arrays when they are full. */
    private fun growEntries() {
        /** Larger slot count. */
        val size: Int = present.size * 2
        present = present.copyOf(size)
        keyBlock = keyBlock.copyOf(size)
        keyStart = keyStart.copyOf(size)
        keyLength = keyLength.copyOf(size)
        hashes = hashes.copyOf(size)
        gains = gains.copyOf(size)
        kinds = kinds.copyOf(size)
        peaks = peaks.copyOf(size)
        seconds = seconds.copyOf(size)
        free = free.copyOf(size)
    }

    /** Rehashes the table before a new size would fill three quarters of it. */
    private fun growBeforeInsert() {
        if ((live + tombstones + 1) * FOUR_SLOTS > slots.size * TABLE_SHARE) {
            rehash(if (live * 2 > slots.size) slots.size * 2 else tableFor(live * 2 + 1))
        }
    }

    /** Makes a table of [capacity] slots or more, a power of two, and places every live entry in it. */
    private fun rehash(capacity: Int) {
        /** Power-of-two table size at least [capacity]. */
        var size: Int = FIRST_TABLE
        while (size < capacity) {
            size *= 2
        }
        slots = IntArray(size)
        tombstones = 0
        for (index in 0 until entries) {
            if (present[index].toInt() == 0) {
                continue
            }
            /** Table position for this entry. */
            var at: Int = hashes[index] and (size - 1)
            while (slots[at] != NONE_SLOT) {
                at = (at + 1) and (size - 1)
            }
            slots[at] = index + 1
        }
    }

    /** Smallest power-of-two table size comfortably holding [count] entries. */
    private fun tableFor(count: Int): Int {
        /** Candidate table size. */
        var size: Int = FIRST_TABLE
        while (size * TABLE_SHARE / FOUR_SLOTS < count) {
            size *= 2
        }
        return size
    }
}
