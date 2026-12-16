// @ts-nocheck

// Arguments that don't fit on one line continue on the next line, instead of one argument per line.

declare function render (...args: unknown[]): void;

render('first argument', 'second argument', 'third argument', 'fourth argument', 'fifth argument', 'sixth',
  'seventh argument');
