// @ts-nocheck

// A long binary expression breaks only where it must, not after every operator.

declare const firstValueFromSomewhere: number, secondValueFromSomewhere: number, thirdValueFromSomewhere: number;

const total = firstValueFromSomewhere + secondValueFromSomewhere + thirdValueFromSomewhere + firstValueFromSomewhere +
  secondValueFromSomewhere;
