// constants are always immutable
// const can be used in global scope
const CONSTANT: &str = "this is a constant";

fn main() {
    // Variables
    // let can only be used in functions
    // mut lets you change value of a variable
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is : {x}");
    println!("The constant is {CONSTANT}");

    // shadowing allows you to reassign a variable without making it mutable
    let y = 5;
    println!("{y}");
    let y = y + 1;
    println!("{y}");
    // shadowing also allows you to change type of variable, which is not possible with mut
    let _spaces: &str = "   ";
    let _spaces: usize = _spaces.len();

    // Data Types
    // scalar and compound types
    // scalars are single values, like bool, int, float, char
    let is_bool: bool = true;
    let floating_number: f32 = 0.3123217;
    // char literals use single quotes
    // char is 4 bytes, represents unicode value, more than ascii
    let c: char = 'a';
    // string literals use double quotes
    let s: &str = "string";

    // compound types represents multiple values
    // tuple are fixed length group of items. Can annotate type of each tuple item.
    let mut tup: (i32, f64, char) = (500, 6.4, 'a');
    // tuple destructuring
    let (x, y, z) = tup;
    // tuple access
    let tup_first = tup.0;
    // empty tuple has special name, unit. It represents empty value or empty return
    let unit = ();
    // mutable tuples
    tup.0 = 501;

    // array must have all same type, are also fixed length
    // array is useful when you want memory stored on stack, or want fixed number of elements
    // vector is similar that is allowed to grow and shrink becuase it is put on heap.
    // usually use vectors if unsure, array is useful for fixed elements, like a list of months
    let arr = [1, 2, 3, 4, 5];
    // type annotation for array is square bracket: [type; length]
    let months: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    // initialize array of value a with size b with [a; b]
    // same as [0, 0, 0, 0, 0]
    let array_of_5_0s = [0; 5];
    // array acess
    // array access or tuple access on invalid index literal will compile error due to fixed size at compile time
    // will also runtime error if using a runtime access value. this is what makes rust so safe
    let first = months[0];
}
