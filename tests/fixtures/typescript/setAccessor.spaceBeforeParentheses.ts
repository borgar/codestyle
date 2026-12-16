// @ts-nocheck

// Setters have a space before the parameter list.

class Temperature {
  celsius = 0;

  set fahrenheit (value: number) {
    this.celsius = (value - 32) * 5 / 9;
  }
}
