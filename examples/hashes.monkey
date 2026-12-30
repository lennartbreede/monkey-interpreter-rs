let people = [{"name": "Alice", "age": 24}, {"name": "Anna", "age": 28}];

let getName = fn(person) { person["name"] };
puts(getName(people[0]));
puts(getName(people[1]));

puts(people[1]["age"] + 2);

let missing = people[0]["email"];
puts(missing);
