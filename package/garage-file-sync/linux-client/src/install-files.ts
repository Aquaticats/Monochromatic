/**
 Copies this package's units and watcher config into the user's config folders, and
 reports an installed copy that drifted.

 The user manager reads a unit while loading it, and a copy stays loadable whatever
 happens to the checkout, so every installed file is a regular copy and never a link
 into the repository. The check names each file that is missing, is a link, or differs.

 @module
 */

export {
  type InstalledProblem,
  listFiles,
  type PlannedCopy,
  planCopies,
  installFiles,
} from './install-plan.ts';
export { checkInstalled, } from './installed-drift-check.ts';
