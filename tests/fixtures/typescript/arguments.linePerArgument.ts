// @ts-nocheck

// When arguments do not hang, each argument goes on its own line.
// `arguments.preferHanging: "always"` overrides this for calls that do not fit.

declare function render (...args: unknown[]): void;

render(
  'first',
  'second',
  'third',
);

render('first', 'second', 'third');
