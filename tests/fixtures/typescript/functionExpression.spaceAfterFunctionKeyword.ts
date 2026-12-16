// @ts-nocheck

// Anonymous function expressions have no extra space after `function`.
// `functionExpression.spaceBeforeParentheses: true` still puts a space before the parameters.

const greet = function (name: string) {
  return `Hello, ${name}`;
};
