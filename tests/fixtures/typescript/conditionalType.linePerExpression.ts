// @ts-nocheck

// When a conditional type breaks, the check and each branch go on separate lines.

type Describe<T> = T extends string
  ? 'this is a string value of some kind or other, and it is long'
  : 'this is not a string value';
