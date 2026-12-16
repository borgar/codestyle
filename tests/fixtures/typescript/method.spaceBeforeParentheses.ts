// @ts-nocheck

// Methods have a space before the parameter list, in classes and object literals.

class Greeter {
  greet (name: string) {
    return `Hello, ${name}`;
  }
}

const greeter = {
  greet (name: string) {
    return `Hello, ${name}`;
  },
};
