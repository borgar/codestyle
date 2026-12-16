// @ts-nocheck

// When a conditional type breaks over lines, `?` and `:` start the new lines.

type Describe<T> = T extends string
  ? 'this is a string value of some kind or other'
  : T extends number
    ? 'this is a numeric value of some kind or other'
    : never;
