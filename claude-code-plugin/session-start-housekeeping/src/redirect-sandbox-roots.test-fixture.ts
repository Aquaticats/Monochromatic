/**
 Preloaded, through `NODE_OPTIONS`, only into the hook processes that this package's tests start.

 The hook makes Claude Code's sandbox roots, `/tmp/claude` and `/tmp/claude-<uid>`,
 and reads their parent from no variable.
 This sends those two `mkdir` calls into the folder `HOOK_TEST_SANDBOX_PARENT` names,
 so a test writes nothing of this machine and can see that the roots are made.
 Every other call goes through as it was.

 @module
 */

import { syncBuiltinESMExports, } from 'node:module';
import { join, } from 'node:path';
import { env, } from 'node:process';

/**
 The module object the bundle's named imports read from.
 */
const promises = process.getBuiltinModule('node:fs/promises',);

/**
 The real call.
 */
const makeFolder = promises.mkdir;

/**
 Folder that stands for `/tmp`.
 */
const standInParent = env.HOOK_TEST_SANDBOX_PARENT;
if (standInParent === undefined)
  throw new Error('HOOK_TEST_SANDBOX_PARENT names no folder, so the hook would make its roots in the real one',);

Reflect.set(
  promises,
  'mkdir',
  async function makeFolderInStandIn(
    path: string,
    options: Parameters<typeof makeFolder>[1],
  ) {
    /**
     Name of a sandbox root under `/tmp`, or nothing for any other path.
     */
    const rootName = ((path === '/tmp/claude') || path.startsWith('/tmp/claude-',)) ? path.slice('/tmp/'.length,) : '';
    return await makeFolder(
      rootName === ''
        ? path
        : join(
          standInParent,
          rootName,
        ),
      options,
    );
  },
);
syncBuiltinESMExports();
