/**
 The machine one AWS name stands for: from this computer's record, else by
 asking every region.

 @module
 */

import {
  NO_AWS_RECORD,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import { validateAwsName, } from './machine-name.ts';
import { searchAwsRegions, } from './machines-found.ts';
import { readRegions, } from './reads.ts';

/**
 The machine one name stands for: from this computer's record, else by asking
 every region.

 @param name - machine name

 @returns its id and region

 @throws Error when no machine, or more than one, holds the name

 @example
 ```ts
 const target = await awsTargetOf('dev-01');
 ```
 */
export async function awsTargetOf(name: string,): Promise<{
  readonly commandUser?: string;
  readonly instanceId: string;
  readonly region: string;
}> {
  validateAwsName(name,);
  /**
   What this computer keeps of the name.
   */
  const record = await readAwsRecord(name,);
  if ((record !== NO_AWS_RECORD) && (record.instanceId !== undefined)) {
    return {
      ...(record.commandUser === undefined ? {} : { commandUser: record.commandUser, }),
      instanceId: record.instanceId,
      region: record.region,
    };
  }
  /**
   The machines of this name in every region.
   */
  const { found, } = await searchAwsRegions({
    name,
    regions: await readRegions(),
  },);
  /**
   The one machine, and any other of the name.
   */
  const [
    first,
    second,
  ] = found;
  if (first === undefined) {
    throw new Error(
      `no mvm-managed AWS machine named ${name}: run mvm --backend aws create ${name} to make one, or mvm --backend aws list to see the machines that stand`,
    );
  }
  if (second !== undefined) {
    throw new Error(
      `${String(found.length,)} AWS machines are named ${name}: end them with mvm --backend aws destroy ${name}`,
    );
  }
  return {
    ...(first.commandUser === undefined ? {} : { commandUser: first.commandUser, }),
    instanceId: first.id,
    region: first.region,
  };
}
