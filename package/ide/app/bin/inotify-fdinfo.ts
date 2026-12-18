// The watch count of one inotify descriptor, read from the fdinfo text the kernel prints for it.
// What: how many lines of that text open with the marker of one watch.
// Why: the idle-cost measurement counts the watches of a running IDE, and asked for this answer through a global
// pattern with a line-start anchor, which the repository lint bans where one pass over the lines reads the same
// text.
// Tested in inotify-fdinfo.test.ts.
import {
  isLineTerminator,
  isLowercaseHexadecimalDigit,
  isWhitespace
} from './scan-characters.ts';

/**
 Text that opens the fdinfo line of one inotify watch.
 */
const watchLineStart = 'inotify wd:';

/**
 Watches one inotify descriptor holds.
 
 
 @returns How many lines of that text open with the watch marker.
 
 @example
 ```ts
 inotifyWatchCount({ fdinfo: 'pos:\t0\ninotify wd:1 ino:1a2b sdev:fd obj:ide\tmask:3ce\n' }); // 1
 ```
 
 @param fdinfo - `fdinfo` holds the whole text of the descriptor's fdinfo file.
 */
export function inotifyWatchCount({ fdinfo }: { readonly fdinfo: string }): number {
  /**
   The watches value.
   */
  let watches = 0;
  /**
   The line start value.
   */
  let lineStart = 0;
  // Each line start is visited once, so the text is read in one pass whatever it holds.
  while (lineStart <= fdinfo.length) {
    if (fdinfo.startsWith(
      watchLineStart,
      lineStart
    )) {
      watches++;
    }
    /**
     The cursor value.
     */
    let cursor = lineStart;
    while ((cursor < fdinfo.length) && (!isLineTerminator(fdinfo[cursor] ?? ''))) {
      cursor++;
    }
    lineStart = cursor + 1;
  }
  return watches;
}

/**
 The words that open the fdinfo line of one inotify watch with an inode.
 */
const watchInodePrefix = 'inotify wd:';

/**
 The field name that carries the watched inode after the watch descriptor.
 */
const inodeField = ' ino:';

/**
 Watched inodes one inotify descriptor holds.
 
 What: one pass over the text's lines, finding each line-start watch record whose watch descriptor is followed by an
 inode field and reading the maximal run of lowercase hexadecimal digits after `ino:`; the answer a global
 `/^inotify wd:\S+ ino:([0-9a-f]+)/gm` match gave to the same text.
 
 Why: the server-watch measurement names each watched directory by inode, so the inode of every watch in the
 descriptor is read from the line that states it.
 
 
 @returns The inodes in the order their watch lines appear.
 
 @example
 ```ts
 inotifyWatchInodes({ fdinfo: 'inotify wd:1 ino:1a2b sdev:fd\n' }); // [0x1a2b]
 ```
 
 @param fdinfo - `fdinfo` holds the whole text of the descriptor's fdinfo file.
 */
export function inotifyWatchInodes({ fdinfo }: { readonly fdinfo: string }): number[] {
  /**
   The inodes value.
   */
  const inodes: number[] = [];
  /**
   The line start value.
   */
  let lineStart = 0;
  while (lineStart <= fdinfo.length) {
    if (fdinfo.startsWith(
      watchInodePrefix,
      lineStart
    )) {
      /**
       The cursor value.
       */
      let cursor = lineStart + watchInodePrefix.length;
      /**
       The descriptor start value.
       */
      const descriptorStart = cursor;
      while ((cursor < fdinfo.length) && (!isWhitespace(fdinfo[cursor] ?? ''))) cursor++;
      if ((cursor > descriptorStart) && fdinfo.startsWith(
        inodeField,
        cursor
      )) {
        /**
         The digits start value.
         */
        const digitsStart = cursor + inodeField.length;
        /**
         The digits end value.
         */
        let digitsEnd = digitsStart;
        while ((digitsEnd < fdinfo.length) && isLowercaseHexadecimalDigit(fdinfo[digitsEnd] ?? '')) digitsEnd++;
        if (digitsEnd > digitsStart) inodes.push(Number.parseInt(
          fdinfo.slice(
            digitsStart,
            digitsEnd
          ),
          16
        ));
      }
    }
    /**
     The cursor value.
     */
    let cursor = lineStart;
    while ((cursor < fdinfo.length) && (!isLineTerminator(fdinfo[cursor] ?? ''))) cursor++;
    lineStart = cursor + 1;
  }
  return inodes;
}
