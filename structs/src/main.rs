fn main() {
    println!("Hello, world!");
    structs();
    tuple_structs();
    derive_traits();
}

// a struct groups variables together
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

fn structs() {
    // create an instance of the User struct
    let mut user = User {
        active: true,
        sign_in_count: 0,
        username: String::from("hello_world"),
        email: String::from("hello_world@gmail.com"),
    };
    // shorthand when variable and field name is same
    let active = true;
    let sign_in_count = 0;
    let user2 = User {
        active,
        sign_in_count,
        username: String::from("goodbye_world"),
        email: String::from("goodbye_world@gmail.com"),
    };
    // update syntax to create a new struct from an existing instance
    let user3 = User {
        username: String::from("a_new_world"),
        ..user2
    };
    // user2 is invalidated now since the email now belongs to user3
}

// tuple structs are like tuples in that they only specify types and not named fields. they are useful if you don't need to give names but want to differentiate from other tuples
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
// even though both are tuples of [i32, 3], they cannot be used interchangeably
fn tuple_structs() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    // tuple struct destructuring requires using the tuple struct name
    let Point(x, y, z) = origin;
}

// dervied traits add functionality to our structs, the Debug allows us to debug print the struct
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// methods are functions defined on a struct
impl Rectangle {
    // method must take self as first argument. can be self or &self
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn derive_traits() {
    let rectangle = Rectangle {
        width: 100,
        height: 50,
    };
    // the derive debug allows printing with the debug format the rectangle with :?
    println!("rectangle: {rectangle:?}");
    // dbg! macro will print the debug format. it prints to stderr instead of stdout. the macro takes ownership of the expression and returns it. it will print the debug format as well as the file name and line number
    let scale = 2;
    let rectangle = Rectangle {
        // dbg! will return ownership of the expression scale * 30
        width: dbg!(scale * 30),
        height: 100,
    };

    // we do not want dbg to take ownership of rect, so we pass reference
    dbg!(&rectangle);

    println!("area: {}", rectangle.area());
}
