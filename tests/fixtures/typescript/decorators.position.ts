// @ts-nocheck

// Decorators stay on the same line or the line above, as written.

@sealed
class Above {
  @observable value = 1;

  @action
  update () {
    this.value++;
  }
}

@sealed class Beside {}
