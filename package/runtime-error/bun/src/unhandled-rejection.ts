/**
 Intentionally triggers an unhandled promise rejection by creating a rejected
 promise with no handler. Bun prints the error with a stack trace and exits
 with code 1.
 */
export {};

void Promise.reject(new Error('Intentional unhandled rejection',),);
