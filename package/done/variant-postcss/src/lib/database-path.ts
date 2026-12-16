/**
 Resolves the SQLite database file path from CLI arguments, environment, or
 the per-user data directory.

 Kept separate from `db.ts` so the path rule can be tested through the built
 package without opening a database as an import side effect.
 */
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  ARGUMENT_ABSENT,
  getArgumentValue,
} from './args.ts';

/**
 Default database file path when neither `--db=` nor `DB_PATH` env var is
 provided.

 Lives under the user's XDG data directory rather than the package's tracked
 `data/` folder, so starting the server never mutates a tracked file and task
 data survives a checkout or clean. The filename differs from the canonical
 app's `done.db` so both apps can run side by side without sharing one
 database.
 */
export const DEFAULT_DATABASE_PATH: string = join(
  homedir(),
  '.local',
  'share',
  'done',
  'done-postcss.db',
);

/**
 Strips the `file:` URI prefix if present, returning a plain filesystem path.

 @param value - Raw path that may use `file:` scheme

 @returns Plain filesystem path without URI prefix

 @example
 ```ts
 const path = normalizeDatabasePath('file:/data/done-postcss.db');
 // '/data/done-postcss.db'
 ```
 */
export function normalizeDatabasePath(value: string,): string {
  if (!value.startsWith('file:',))
    return value;
  return value.slice('file:'.length,);
}

/**
 Resolves the database file path from CLI arguments, environment, or the
 default.
 Priority: `--db=PATH` \> `DB_PATH` env var \> {@link DEFAULT_DATABASE_PATH}.

 @returns Resolved filesystem path to the database file; reads the flag via
 {@link getArgumentValue}, falling through the priority chain when it
 returns {@link ARGUMENT_ABSENT}

 @example
 ```ts
 const path = resolveDatabasePath();
 ```
 */
export function resolveDatabasePath(): string {
  /**
   Highest-priority source: explicit `--db=` flag.
   */
  const argumentPath = getArgumentValue('db',);
  /**
   Mid-priority source: `DB_PATH` env var when no flag is given.
   */
  const environmentPath = process.env
    .DB_PATH;
  /**
   Falls back to the default constant when neither source supplies a value.
   */
  const rawPath = argumentPath === ARGUMENT_ABSENT
    ? (environmentPath ?? DEFAULT_DATABASE_PATH)
    : argumentPath;
  return normalizeDatabasePath(rawPath,);
}
