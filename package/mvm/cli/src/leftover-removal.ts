/**
 The command that removes each kind of leftover, and the lines `leftovers`
 prints.

 Each kind names the backend operation that really removes it, so a line's
 hint comes from that remover and cannot name another command. Adding a kind
 without a remover makes `leftoverRemoverFor` fail rather than print a hint
 that removes nothing.

 @module
 */

import type {
  BackendKind,
  Leftover,
  LeftoverKind,
} from './backend/types.ts';
import { machineFolder, } from './vm-folder.ts';

//region Kinds and removers

/**
 A kind of leftover a command of mvm removes: every kind but what AWS keeps for
 later machines, which mvm does not remove.
 */
export type RemovableLeftoverKind = Exclude<LeftoverKind, 'aws-kept'>;

/**
 Every kind of leftover a command of mvm removes.

 @example
 ```ts
 LEFTOVER_KINDS.includes('run-commit-template'); // true
 ```
 */
export const LEFTOVER_KINDS: readonly RemovableLeftoverKind[] = [
  'aws-left-by-create',
  'host-leftover',
  'iap-nat-pair',
  'machine-folder',
  'run-commit-template',
  'stored-image',
];

/**
 The backend operation that removes one kind of leftover and the subcommand a
 person runs to invoke it.

 @example
 ```ts
 const remover: LeftoverRemover = { method: 'removeTemplate', subcommand: 'remove-template' };
 ```
 */
export type LeftoverRemover = {
  /**
   Backend method that really removes this kind of leftover.
   */
  readonly method: 'destroy' | 'removeImage' | 'removeNetwork' | 'removeTemplate';
  /**
   CLI subcommand that reaches that method.
   */
  readonly subcommand: 'destroy' | 'remove-image' | 'remove-network' | 'remove-template';
};

/**
 Removers registered for each leftover kind; a kind absent here fails the
 completeness test and refuses rendering.

 @example
 ```ts
 LEFTOVER_REMOVERS['machine-folder']?.subcommand; // 'destroy'
 ```
 */
export const LEFTOVER_REMOVERS: Readonly<Record<string, LeftoverRemover>> = {
  'aws-left-by-create': {
    method: 'destroy',
    subcommand: 'destroy',
  },
  'host-leftover': {
    method: 'destroy',
    subcommand: 'destroy',
  },
  'iap-nat-pair': {
    method: 'removeNetwork',
    subcommand: 'remove-network',
  },
  'machine-folder': {
    method: 'destroy',
    subcommand: 'destroy',
  },
  'run-commit-template': {
    method: 'removeTemplate',
    subcommand: 'remove-template',
  },
  'stored-image': {
    method: 'removeImage',
    subcommand: 'remove-image',
  },
};

/**
 The remover for one leftover kind.

 @param kind - leftover kind whose remover is asked

 @returns the backend operation and subcommand that remove it

 @throws Error when no remover is registered for the kind

 @example
 ```ts
 leftoverRemoverFor('run-commit-template').method; // 'removeTemplate'
 ```
 */
export function leftoverRemoverFor(kind: LeftoverKind,): LeftoverRemover {
  /**
   Registered remover of this kind, when one exists.
   */
  const remover = LEFTOVER_REMOVERS[kind];
  if (remover === undefined) {
    throw new Error(`no remover is registered for leftover kind ${kind}`,);
  }
  return remover;
}

//endregion Kinds and removers

//region Lines

/**
 The command that removes one leftover entry.

 @param backend - backend whose command really removes the leftover

 @param kind - kind of leftover whose remover is named

 @param name - folder or template name the command takes

 @returns the `mvm` command that removes it

 @example
 ```ts
 leftoverRemovalCommand({ backend: 'libvirt', kind: 'run-commit-template', name: 'wt-a' });
 // 'mvm --backend libvirt remove-template wt-a'
 ```
 */
export function leftoverRemovalCommand({
  backend,
  kind,
  name,
}: {
  readonly backend: BackendKind;
  readonly kind: LeftoverKind;
  readonly name: string;
},): string {
  /**
   The remover registered for this kind.
   */
  const remover = leftoverRemoverFor(kind,);
  return `mvm --backend ${backend} ${remover.subcommand} ${name}`;
}

/**
 One printed `leftovers` line: what stands there, then the command that removes
 it, or, for what AWS keeps for later machines and mvm does not remove, that a
 person removes it in the AWS console.

 @param entry - leftover entry to print

 @returns the display followed by its removing command

 @example
 ```ts
 leftoverLine({ backend: 'beam', display: 'left-over  /vms/left-over', kind: 'machine-folder', name: 'left-over' });
 ```
 */
export function leftoverLine(entry: Leftover,): string {
  if (entry.kind === 'aws-kept')
    return `kept on purpose: ${entry.display}; it costs nothing, and mvm does not remove it (the AWS console does)`;
  /**
   The command that removes this entry, naming its host when it lies on one.
   */
  const removal = leftoverRemovalCommand(entry,);
  return entry.host === undefined
    ? `${entry.display}; remove it with \`${removal}\``
    : `${entry.display}; remove it with \`${removal} --host ${entry.host}\``;
}

/**
 Builds the entry of a free thing AWS keeps for later machines.

 @param display - what stands, and where

 @returns the structured leftover entry

 @example
 ```ts
 awsKeptLeftover('IAM role mvm-machine');
 ```
 */
export function awsKeptLeftover(display: string,): Leftover {
  return {
    backend: 'aws',
    display,
    kind: 'aws-kept',
    name: '',
  };
}

/**
 Builds the entry of what a create that did not finish, or a machine that is
 gone, left behind, which a destroy of the name removes.

 @param display - what stands, and where

 @param name - machine name the destroy takes

 @returns the structured leftover entry

 @example
 ```ts
 awsLeftByCreateLeftover({ display: 'launch template mvm-dev-0a1b2c3d in us-east-1', name: 'dev' });
 ```
 */
export function awsLeftByCreateLeftover({
  display,
  name,
}: {
  readonly display: string;
  readonly name: string;
},): Leftover {
  return {
    backend: 'aws',
    display,
    kind: 'aws-left-by-create',
    name,
  };
}

/**
 Builds one machine-folder leftover entry.

 @param backend - backend whose destroy removes the folder

 @param name - folder name under the vms directory

 @returns the structured leftover entry

 @example
 ```ts
 machineFolderLeftover({ backend: 'ovh', name: 'left-over' });
 ```
 */
export function machineFolderLeftover({
  backend,
  name,
}: {
  readonly backend: BackendKind;
  readonly name: string;
},): Leftover {
  return {
    backend,
    display: `${name}  ${machineFolder({ name, },)}`,
    kind: 'machine-folder',
    name,
  };
}

/**
 Builds one kept Cloud Router and Cloud NAT pair entry, set apart from a
 leftover by its display text.

 @param backend - backend whose remove-network removes the pair

 @param display - description of the kept pair

 @param name - router name the removing command takes

 @returns the structured kept-pair entry

 @example
 ```ts
 iapNatPairLeftover({ backend: 'gcloud', display: 'kept on purpose: Cloud Router r and Cloud NAT n in us-east1', name: 'r' });
 ```
 */
export function iapNatPairLeftover({
  backend,
  display,
  name,
}: {
  readonly backend: BackendKind;
  readonly display: string;
  readonly name: string;
},): Leftover {
  return {
    backend,
    display,
    kind: 'iap-nat-pair',
    name,
  };
}

/**
 Builds one kept `run-commit` template leftover entry.

 @param backend - backend whose remove-template removes the template

 @param display - description of the template's place

 @param name - template name the removing command takes

 @returns the structured leftover entry

 @example
 ```ts
 runCommitTemplateLeftover({ backend: 'libvirt', display: 'run-commit template wt-a', name: 'wt-a' });
 ```
 */
export function runCommitTemplateLeftover({
  backend,
  display,
  name,
}: {
  readonly backend: BackendKind;
  readonly display: string;
  readonly name: string;
},): Leftover {
  return {
    backend,
    display,
    kind: 'run-commit-template',
    name,
  };
}

/**
 Builds one stored dev-tools image leftover entry.

 @param backend - backend whose remove-image removes the image

 @param display - description of the image and its age

 @param name - image name the removing command takes

 @returns the structured leftover entry

 @example
 ```ts
 storedImageLeftover({ backend: 'gcloud', display: 'stored dev-tools image mvm-devtools-x (1 hour old)', name: 'mvm-devtools-x' });
 ```
 */
export function storedImageLeftover({
  backend,
  display,
  name,
}: {
  readonly backend: BackendKind;
  readonly display: string;
  readonly name: string;
},): Leftover {
  return {
    backend,
    display,
    kind: 'stored-image',
    name,
  };
}

//endregion Lines
