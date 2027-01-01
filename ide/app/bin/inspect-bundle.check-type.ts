// Check type for inspect-bundle.

/**
 One check returns the numbers it measured, or throws what was wrong.
 */
export type Check = () => Promise<Record<string, unknown>>;
