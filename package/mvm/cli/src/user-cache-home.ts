/**
 Where this account keeps the files a program can read again after they are
 deleted.

 The XDG Base Directory Specification names `$XDG_CACHE_HOME` for those files,
 and says a relative value is invalid, so a relative one is ignored and `.cache`
 in the home directory is read instead. `package/git-policy/cli/src/native/invocation/git_version_cache.rs`
 (`cache_directory`) applies the same rule for the Git policy's own cache.

 @module
 */

import {
  isAbsolute,
  join,
} from 'node:path';

/**
 The folder a program's caches live under: `$XDG_CACHE_HOME` when that holds an
 absolute path, else `.cache` in the home directory.

 The environment is passed in rather than read here, so a caller decides what
 the values are and a test can hand in values of its own.

 @param home - home directory the fallback is built from

 @param xdgCacheHome - text of `XDG_CACHE_HOME`, `''` when unset

 @returns absolute path of the cache home

 @example
 ```ts
 userCacheHome({ home: '/home/somebody', xdgCacheHome: '' });               // '/home/somebody/.cache'
 userCacheHome({ home: '/home/somebody', xdgCacheHome: '/var/cache/user' }); // '/var/cache/user'
 userCacheHome({ home: '/home/somebody', xdgCacheHome: 'cache' });           // '/home/somebody/.cache'
 ```
 */
export function userCacheHome({
  home,
  xdgCacheHome,
}: {
  readonly home: string;
  readonly xdgCacheHome: string;
},): string {
  if (isAbsolute(xdgCacheHome,))
    return xdgCacheHome;
  return join(
    home,
    '.cache',
  );
}
