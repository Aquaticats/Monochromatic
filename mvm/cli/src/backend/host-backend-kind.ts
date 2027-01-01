/**
 The three backends that make machines on a host computer, named apart from the
 hosts file so the registry can check a kind without loading a host backend.

 @module
 */

/**
 The three backends that make machines on a host computer.
 */
export const HOST_BACKEND_KINDS = [
  'hyper-v',
  'utm',
  'windows-sandbox',
] as const;

/**
 Name of one backend that uses a host.
 */
export type HostBackendKind = (typeof HOST_BACKEND_KINDS)[number];

/**
 Says whether a value names one of the host backends.

 @param value - candidate word

 @returns whether it is a host backend kind

 @example
 ```ts
 isHostBackendKind('utm'); // true
 ```
 */
export function isHostBackendKind(value: string,): value is HostBackendKind {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = HOST_BACKEND_KINDS;
  return known.includes(value,);
}

/**
 The host alias a command asks for, refusing --host on a backend that is not
 reached through a host.

 @param hostValue - host alias the command line named

 @param kind - backend kind the command line named

 @returns the alias, empty when none was named

 @throws Error when --host names a backend that is not a host backend

 @example
 ```ts
 hostAliasForKind({ hostValue: 'a-host', kind: 'utm' }); // 'a-host'
 ```
 */
export function hostAliasForKind({
  hostValue,
  kind,
}: {
  readonly hostValue: string;
  readonly kind: string;
},): string {
  if ((hostValue !== '') && (!isHostBackendKind(kind,))) {
    throw new Error(`--host names a host computer only for the host backends (hyper-v, utm, windows-sandbox); the ${kind} backend does not use one`,);
  }
  return hostValue;
}
