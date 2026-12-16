import data from 'external-package-with-attributes' with { type: 'text', };

/**
 Returns the external package's default export so the bundle keeps the import.
 
 @returns text the external package exports
 */
export function getExternalData(): string {
  return data;
}
