// @ts-nocheck

// A member chain written on one line stays on one line if it fits.
// A chain that breaks anywhere puts each call on its own line.

declare const items: number[];

const result = items
  .filter(n => n > 0)
  .map(n => n * 2)
  .filter(n => n % 3 === 0)
  .map(n => n.toFixed(2))
  .toReversed()
  .join(', ');

const result = items.filter(n => n > 0).map(n => n * 2).filter(n => n % 3 === 0).join(', ');
