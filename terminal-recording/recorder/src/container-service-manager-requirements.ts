/**
 A scenario's request for a service manager inside the throwaway recording
 container and for commands run there before the recording starts.

 A service manager starts as the container's first process, so a scenario
 that names one asks for a writable root filesystem and the mount namespaces
 its units declare. Its pre-recording commands run through `podman exec` as
 either the invented user or root, before `node-pty` and asciinema start.
 */

import { ScenarioError, } from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Names of the service managers a scenario may request.

 `systemd` starts `/sbin/init` as the container's first process with an
 invented machine id, so `systemctl` and unit files work in the container.
 */
export const KNOWN_CONTAINER_SERVICE_MANAGERS = ['systemd',] as const;

/**
 One service manager a scenario may request.
 */
export type ContainerServiceManager =
  (typeof KNOWN_CONTAINER_SERVICE_MANAGERS)[number];

/**
 One command run inside the container before the recording starts.

 `program` is an absolute path inside the container. `arguments` are passed
 unchanged without a shell.
 */
export type ContainerPreparationStep = {
  readonly program: string;
  readonly arguments: readonly string[];
  readonly asRoot?: boolean;
};

/**
 Sentinel returned when a scenario requests no service manager.
 */
export const NO_CONTAINER_SERVICE_MANAGER: unique symbol = Symbol(
  'scenario requests no container service manager',
);

/**
 Sentinel returned when a scenario declares no pre-recording commands.
 */
export const NO_PREPARATION_STEPS: unique symbol = Symbol(
  'scenario declares no pre-recording commands',
);

/**
 Reports whether a value names a service manager the recorder can start.

 @param value - candidate service manager name

 @returns whether the value can be requested

 @example
 ```ts
 isContainerServiceManager('systemd'); // true
 ```
 */
export function isContainerServiceManager(
  value: string,
): value is ContainerServiceManager {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = KNOWN_CONTAINER_SERVICE_MANAGERS;
  return known.includes(value,);
}

/**
 Validates the optional `serviceManager` field of a scenario's container.

 @param value - raw `serviceManager` field

 @param where - field context shown in errors

 @returns checked service manager name, or the absence sentinel

 @throws ScenarioError when the value is not a known service manager

 @example
 ```ts
 const checked = validateServiceManager({ value: 'systemd', where: 'scenario: "container"' });
 ```
 */
export function validateServiceManager({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): ContainerServiceManager | typeof NO_CONTAINER_SERVICE_MANAGER {
  if (value === undefined)
    return NO_CONTAINER_SERVICE_MANAGER;
  if (
    ((typeof value) !== 'string')
      || (!isContainerServiceManager(value,))
  ) {
    throw new ScenarioError(
      `${where}: "serviceManager" does not know ${JSON.stringify(value,)}; known values are ${KNOWN_CONTAINER_SERVICE_MANAGERS.join(', ',)}`,
    );
  }
  return value;
}

/**
 Validates one pre-recording command.

 @param value - raw command object

 @param where - field context shown in errors

 @returns checked preparation command

 @throws ScenarioError when a field has the wrong type or an unsafe value
 */
function validatePreparationStep({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): ContainerPreparationStep {
  if (!isUnknownRecord(value,)) {
    throw new ScenarioError(
      `${where} must be an object with "program" and "arguments"`,
    );
  }
  /**
   Raw command program path from the scenario.
   */
  const { program, } = value;
  if (
    ((typeof program) !== 'string')
      || (program.length === 0)
      || (!program.startsWith('/',))
      || program.includes('\0',)
  ) {
    throw new ScenarioError(
      `${where}: "program" must be an absolute path without a zero byte`,
    );
  }
  /**
   Raw command arguments from the scenario.
   */
  const { arguments: rawArguments, } = value;
  if (!Array.isArray(rawArguments,)) {
    throw new ScenarioError(
      `${where}: "arguments" must be an array of strings`,
    );
  }
  /**
   Checked argument strings in declared order.
   */
  const argumentsList: string[] = [];
  for (const argument of rawArguments) {
    if (((typeof argument) !== 'string') || argument.includes('\0',)) {
      throw new ScenarioError(
        `${where}: "arguments" must hold strings without zero bytes`,
      );
    }
    argumentsList.push(argument,);
  }
  /**
   Raw root-user flag from the scenario.
   */
  const { asRoot, } = value;
  if ((asRoot !== undefined) && ((typeof asRoot) !== 'boolean')) {
    throw new ScenarioError(`${where}: "asRoot" must be a boolean`,);
  }
  return {
    program,
    arguments: argumentsList,
    ...asRoot === undefined ? {} : { asRoot, },
  };
}

/**
 Validates the optional `beforeRecording` list of a scenario's container.

 @param value - raw `beforeRecording` field

 @param where - field context shown in errors

 @returns checked commands in declaration order, or the absence sentinel

 @throws ScenarioError when the list or one command is malformed

 @example
 ```ts
 const steps = validatePreparationSteps({ value: [], where: 'scenario: "container"' });
 ```
 */
export function validatePreparationSteps({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): readonly ContainerPreparationStep[] | typeof NO_PREPARATION_STEPS {
  if (value === undefined)
    return NO_PREPARATION_STEPS;
  if (!Array.isArray(value,)) {
    throw new ScenarioError(`${where}: "beforeRecording" must be an array`,);
  }
  /**
   Checked commands in declaration order.
   */
  const steps: ContainerPreparationStep[] = [];
  for (const [index, entry,] of (value as readonly unknown[]).entries()) {
    steps.push(validatePreparationStep({
      value: entry,
      where: `${where}.beforeRecording[${String(index,)}]`,
    },),);
  }
  return steps;
}
