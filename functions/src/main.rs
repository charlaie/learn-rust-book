fn main() {
    println!("Hello, world!");

    another_function(17, 5, "Hello!");
}

// can be called in main even though it is defined afterwards
// order doesn't matter as long as they are in the same scope
fn another_function(x: i32, y: i32, start: &str) {
    println!("Another function with parameter {x}");
    println!("{start} {x} x {y} is {}", x * y);

    // statements perform actions but do not return value
    // expressions evaluate to a resultant value
    // let is a statement, it does not return anything, and cannot be assinged to a variable
    let y = 6;
    // expressions return something, and can be assigned
    // new scope created by curly brackets is an expression
    let y = {
        let temp = 10;
        // expression doesn't have semicolon
        // adding a semicolon at the end will turn it to a statement
        temp * 2
    };
    println!("The value of the expression is {y}");

    let x = function_with_return_value();
    println!("The value of function return is {x}");
}

// functions with return values must declare type of return value
fn function_with_return_value() -> i32 {
    let x = 5;
    // note no return keyword, but the final expression is the return value
    x * 2
}

/* Multi line comments
are written like this
*/
