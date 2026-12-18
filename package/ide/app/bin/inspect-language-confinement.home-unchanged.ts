// home unchanged for inspect-language-confinement.
import { isEmptyDirectoryDifference } from './home-write-control.ts';
import {
  treeDiff,
  snapshot
} from './inspect-language-confinement.observation-helpers.ts';
import {
  homeBefore,
  home
} from './inspect-language-confinement.environment.ts';
import { record } from './inspect-language-confinement.summary-and-verdicts.ts';
// region the disposable home stays unchanged by the confined sessions.
{
  /**
   The difference value.
   */
  const difference = treeDiff({
    before: homeBefore,
    after: await snapshot(home)
  });
  (await record({
    name: 'no-real-state-pollution',
    checks: [[
      'the disposable home cargo, cache, and npm directories are unchanged',
      isEmptyDirectoryDifference(difference)
    ]],
    extra: { difference }
  }));
}
// endregion
