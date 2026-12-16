// @ts-nocheck

// `with` has a space before its object.
// `with` is not allowed in strict mode, so this example is a CommonJS script.

var point = { x: 1 };

with (point) {
  console.log(x);
}
