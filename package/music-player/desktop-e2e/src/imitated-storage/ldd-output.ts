/**
 Reads what `ldd` prints, on the host.

 @packageDocumentation
 */

/**
 What stands between a library's path and the address it was loaded at.
 */
const BEFORE_ADDRESS = ' (0x';

/**
 Gives every library `ldd` names by its path, the C library's loader included. A line without a path, such as the
 kernel's own `linux-vdso.so.1`, names none.

 @param printed - what `ldd` printed

 @returns the paths in the order printed

 @example
 ```ts
 libraryPaths('\tlibc.so.6 => /usr/lib/libc.so.6 (0x00007f0000000000)\n',);
 ```
 */
export function libraryPaths(printed: string,): string[] {
  return printed.split('\n',)
    .flatMap(function pathOfLine(line,): string[] {
      /**
       Where the address begins.
       */
      const address = line.indexOf(BEFORE_ADDRESS,);
      if (address === (-1))
        return [];
      /**
       The word before the address.
       */
      const word = line.slice(
        0,
        address,
      )
        .replaceAll(
        '\t',
        ' ',
        )
        .split(' ',)
        .at(-1,)
        ?? '';
      /**
       Where its path begins.
       */
      const slash = word.indexOf('/',);
      return (slash === (-1)) || (slash === (word.length
        - 1)) ? [] : [word.slice(slash,),];
    },);
}
