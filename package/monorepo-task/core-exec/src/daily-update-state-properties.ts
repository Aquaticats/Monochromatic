/**
 Reading one `key=value` line block from the local service manager's text answers.

 @module
 */

/**
 Reads `Name=Value` lines the way `systemctl show` prints them.

 @param text - the program's standard output

 @returns each property's value, the empty string for a property printed empty

 @example
 ```ts
 propertiesOf('ActiveState=active\nSubState=running\n'); // Map { 'ActiveState' => 'active', 'SubState' => 'running' }
 ```
 */
export function propertiesOf(text: string,): ReadonlyMap<string, string> {
  /**
   Property values by name, as the answer printed them.
   */
  const properties = new Map<string, string>();
  /**
   Every line of the answer, in order.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    /**
     Where the property name ends and its value begins.
     */
    const separator = line.indexOf('=',);
    if (separator <= 0)
      continue;
    properties.set(
      line.slice(
        0,
        separator,
      ),
      line.slice(separator + 1,),
    );
  }
  return properties;
}
