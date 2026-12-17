/**
 The one fuzz coverage gate: both counting generations live here.

 @module
 */

export {
  type FunctionCoverageGateConfig,
  runFunctionCoverageGate,
} from './function-coverage-report.ts';
export {
  type LineCoverageGateConfig,
  runLineCoverageGate,
} from './line-coverage-report.ts';
