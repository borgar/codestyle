// @ts-nocheck

// When an expression breaks over lines, binary operators stay at the end of the line.

declare const firstValueFromSomewhere: number;
declare const secondValueFromSomewhere: number;
declare const thirdValueFromSomewhere: number;

const total = firstValueFromSomewhere + secondValueFromSomewhere + thirdValueFromSomewhere +
  firstValueFromSomewhere * secondValueFromSomewhere;
