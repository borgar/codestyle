// @ts-nocheck

// The body of `if`, `for`, and `while` always goes on its own line, never `if (x) { y(); }`.

declare const items: number[];
declare function handle (n: number): void;

for (const item of items) {
  handle(item);
}

if (items.length) {
  handle();
}

while (items.length) {
  items.pop();
}
