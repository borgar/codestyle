// @ts-nocheck

// `for`-`in` loops have a space after `for`.

declare const record: Record<string, number>;

for (const key in record) {
  console.log(key);
}
