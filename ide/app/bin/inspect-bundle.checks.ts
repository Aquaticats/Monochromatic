// checks for inspect-bundle.
import type { Check } from './inspect-bundle.check-type.ts';
import { inventoryCheck } from './inspect-bundle.inventory-check.ts';
import { licenseTextsCheck } from './inspect-bundle.license-texts-check.ts';

/**
 The checks value.
 */
export const checks: Record<string, Check> = {
  inventory: inventoryCheck,
  'license-texts': licenseTextsCheck
};
