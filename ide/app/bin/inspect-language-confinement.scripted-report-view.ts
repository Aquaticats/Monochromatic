// parsed scripted report view for inspect-language-confinement.
import {
  scriptedReport,
  type ScriptedLine
} from './inspect-language-confinement.scripted-audit.ts';

/**
 Read the scripted report and expose its audit, writes and initialize parameters.

 @param state - The scripted state root.

 @returns The scratch directory, audit, write entries and initialize parameters.

 @internal
 */
export async function readScriptedReport(state: string): Promise<{
  readonly scratch: string;
  readonly audit: ScriptedLine['audit'];
  readonly writes: Record<string, NonNullable<NonNullable<ScriptedLine['audit']>['writes']>[number]>;
  readonly initialize: ScriptedLine['params']
}> {
  /**
   The scripted report bundle.
   */
  const {
    scratch,
    lines
  } = await scriptedReport(state);
  /**
   The audit record from the report.
   */
  const audit = lines.find(function findLine(line) {
    return line.audit;
  })
    ?.audit;
  /**
   The write entries keyed by path.
   */
  const writes = Object.fromEntries((audit?.writes ?? []).map(function mapEntry(entry) {
    return [
      entry.path,
      entry
    ];
  }));
  /**
   The initialize reply parameters.
   */
  const initialize = lines.find(function findLine(line) {
    return line.received === 'initialize';
  })
    ?.params;
  return {
    scratch,
    audit,
    writes,
    initialize
  };
}
