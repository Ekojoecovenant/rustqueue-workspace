/* PART 1: TRAITS

trait Greet {
    fn name(&self) -> String;

    // default method — uses name() but anyone can override it
    fn greet(&self) -> String {
        format!("Hello, I am {}", self.name())
    }
}

struct Person {
    name: String,
}

impl Greet for Person {
    fn name(&self) -> String {
        self.name.clone()
    }
    // greet() not implemented — uses the default
}

struct Robot {
    id: u32,
}

impl Greet for Robot {
    fn name(&self) -> String {
        format!("UNIT-{}", self.id)
    }

    // Robot overrides the default
    fn greet(&self) -> String {
        format!("BEEP BOOP {}", self.name())
    }
}

fn main() {
    let p = Person {
        name: "Alphacode".to_string(),
    };
    let r = Robot { id: 42 };

    println!("{}", p.greet());
    println!("{}", r.greet());
}

*/

//=======================================================================

/* PART 2: Generics

trait Greet {
    fn name(&self) -> String;

    // default method — uses name() but anyone can override it
    fn greet(&self) -> String {
        format!("Hello, I am {}", self.name())
    }
}

struct Person {
    name: String,
}

impl Greet for Person {
    fn name(&self) -> String {
        self.name.clone()
    }
    // greet() not implemented — uses the default
}

struct Robot {
    id: u32,
}

impl Greet for Robot {
    fn name(&self) -> String {
        format!("UNIT-{}", self.id)
    }

    // Robot overrides the default
    fn greet(&self) -> String {
        format!("BEEP BOOP {}", self.name())
    }
}

fn print_greeting<T: Greet>(thing: &T) {
    println!("{}", thing.greet());
}

fn compare_greetings<T: Greet>(a: &T, b: &T) {
    println!("{} vs {}", a.greet(), b.greet());
}

fn main() {
    let p = Person {
        name: "Alphacode".to_string(),
    };
    let r = Robot { id: 42 };

    print_greeting(&p);
    print_greeting(&r);
}
*/

// ====================================================================

/* Exercise */

use std::f64::consts::PI;

trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("This shape has an area of {:.2}", self.area())
    }
}

struct Circle {
    radius: f64,
}
struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

// fn print_shape_info<T: Shape>(s: &T) {
//     println!("{}", s.describe());
// }

fn main() {
    let c: Circle = Circle { radius: 6.0 };
    let r: Rectangle = Rectangle {
        width: 4.5,
        height: 6.1,
    };

    // print_shape_info(&c);
    // print_shape_info(&r);

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(c), Box::new(r)];

    for shape in shapes.iter() {
        println!("{}", shape.describe());
    }
}
