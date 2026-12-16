// @ts-nocheck

// `else`, `catch`, and `finally` start on a new line (Stroustrup brace style).

declare const ready: boolean;
declare function run (): void;
declare function wait (): void;

if (ready) {
  run();
}
else {
  wait();
}

try {
  run();
}
catch (err) {
  console.error(err);
}
finally {
  wait();
}
