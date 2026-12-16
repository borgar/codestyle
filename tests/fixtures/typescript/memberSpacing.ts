// @ts-nocheck

// Blank lines between class members stay as written.

class Point {
  x = 0;
  y = 0;

  move (dx: number, dy: number) {
    this.x += dx;
    this.y += dy;
  }
  reset () {
    this.x = 0;
    this.y = 0;
  }
}
