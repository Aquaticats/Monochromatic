/**
 What the planning data could not answer, which no retry of a later step mends.

 A reading of `doc/planning/cli-git-source-layout-groups.json`, of a file of rows under `layout-placement/decided/`, or of
 one source folder throws this when the file or the shape it owes is missing, and the command that asked stops rather than
 placing a file against a guess. The class stands in this file of its own so that the readings which throw it and the
 readers which catch it name one type without depending on each other.

 @module
 */



/**
 What the planning data itself could not answer, which no retry of a later step mends.
 */
export class PlacementDataError extends Error {
  /**
   Names the data file and the shape of it that this reading did not find.

   @param message - what is wrong with the data file
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'PlacementDataError';
  }
}
