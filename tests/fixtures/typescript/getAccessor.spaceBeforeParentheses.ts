// @ts-nocheck

// Getters have a space before the parameter list.

class Circle {
  radius = 1;

  get area () {
    return Math.PI * this.radius ** 2;
  }
}
