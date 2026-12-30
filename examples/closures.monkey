let newAdder = fn(a, b) {
  fn(c) { a + b + c };
};

let adder = newAdder(1, 2);
puts(adder(8));

let addTwo = newAdder(1, 1);
puts(addTwo(3));
