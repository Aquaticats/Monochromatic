// cadence run record for inspect-cadence.
/**
 What the compositor reported and when, collected while the input runs and read by the report.
 */
export type CadenceRun = {
  readonly record: string;
  readonly command: string;
  readonly commandReply: string;
  readonly inputMs: number;
  readonly offsetMs: number;
  readonly recordStop: string;
};
