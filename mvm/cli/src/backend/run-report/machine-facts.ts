/**
 Facts every create already knows about the machine it made: its size, kind,
 provider and the hourly price the create's own line printed.

 The run report reads these instead of parsing the size line back out of prose,
 so the price in a record is the same number the create priced its machine at.

 @module
 */

//region Shapes

/**
 One hourly price, in the currency the provider's own list or rate stated.
 */
export type RunMachineHourlyPrice = {
  /**
   Hourly amount the create priced the machine at.
   */
  readonly amount: number;
  /**
   Currency the amount is stated in.
   */
  readonly currency: string;
};

/**
 The size and price facts of one created machine.
 */
export type RunMachineSize = {
  /**
   Virtual CPUs the machine was made with, when the create knows them.
   */
  readonly vcpus?: number;
  /**
   Memory the machine was made with, in gibibytes, when the create knows it.
   */
  readonly memoryGiB?: number;
  /**
   Provider's name for the size, such as `n4-highcpu-4`, `cx33` or `spot`,
   when one exists.
   */
  readonly name?: string;
  /**
   Hourly price the create's line named, absent when the create had no price.
   */
  readonly hourlyPrice?: RunMachineHourlyPrice;
};

//endregion Shapes
