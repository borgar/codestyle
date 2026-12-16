/* eslint-disable @typescript-eslint/no-unused-vars */

// ====================
// === declarations ===
// ====================

export type Foo = {
  bar: boolean;
};

// 1 line per variable
const rowing = 1;
const jumping = 2;
const swinging: number = 2;

// allow lax-spacing in json-style structures
const myTable: [ string, number, number, number, number ][] = [
  [ 'foo', 1, 12, 12, 1234 ], // multi spaces before comment
  [ 'foo', 1234, 123, 1, 12 ],
  [ 'foo', 12, 1234, 1, 1234 ],
];

// object props quoting and lax value spacing
const obj1: Record<string, number> = {
  foo1: 123,
  foo2: 123,
};
const obj2 = {
  'fo-o1': 123,
  'foo1': 123,
  'foo2': 123,
};

// ====================
// === control flow ===
// ====================

const opt = rowing ? 'foo' : 'bar';
if (opt === 'foo') {
  // case 1
}
else if (opt === 'bar') {
  // case 2
}
else {
  // case else
}

switch (opt) {
  case 'foo':
    // case 1
    break;
  case 'bar':
    // case 2
    break;
  default:
    // case else
    break;
}

// =================
// === functions ===
// =================

// space after name when declaring a function
function myFunc (val = 1): number {
  const n = 10;
  const j = 20;
  return (val * j * (val / n));
}

// no space when calling a function
myFunc(10 + 10);

// arrow functions
const arr = [ 1, 2, 3 ].map(d => d * d);
arr.forEach(d => {
  myFunc(d);
});

// generators
export const anonGenerator = function* () {
  yield 1;
};
function* generator () {
  yield* anonGenerator();
}
export const objectWithGen = { *generator () {} };

// =============
// === loops ===
// =============

for (let x = 0; x < 10; x++) {
  myFunc(x);
}

let i = 0;
while (i < 10) {
  myFunc(i++);
}

i = 0;
do {
  i++;
}
while (i < 10);

// ===============
// === classes ===
// ===============

class Bar extends Document {
  value: number;

  static who () {
    return 'Bar';
  }

  static *generator () {
  }

  *generator () {}

  constructor (init = 0) {
    super();
    this.value = init;
  }

  get val () {
    return this.value;
  }

  inc () {
    this.value++;
  }
}
