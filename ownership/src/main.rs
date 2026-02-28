use std::ops::Add;

fn main() {
    // safety is hte absense of undefined behavior runtiem checks reduce
    // performance rust aims to to use as few reuntime checks, and as many
    // compile time checks
    // undefined behavior eg. using varibale before initialization, segfault, execution with wrong value, security issues
    println!("Hello, world!");
    // variables live on the stack, inside frames, which limit scope
    // rust uses pointers, which describe location in memory
    // pointers can be used to reference memory in the heap
    // example: use Box construct to put a million element array on the heap
    // b is pointing to the same point in heap memory as a
    let a = Box::new([0; 1_000]);
    let b = a;
    // rust does not allow manual memory management, no allocating or freeing memory
    // rust automatically manages the stack and heap for us, it will free boxes a box when the variable that owns has its stack freed
    // this comes with an issue: only 1 variable can 'own' the box at one time
    // in the previous example, when we do let b = a, b becomes the box's owner
    // rust uses Boxes for collection data structures like Vec, STring, and HashMap that hold a variable number of elements
    // variables cannot be used after being moved, so using a now would result in an error
    println!("{}", b[0]);
    // if you want to copy the box from a to b instead of just transfering ownership, you can use clone method
    // now there are two boxes on the heap
    let a = Box::new(10);
    let b = a.clone();
    // ownership will change if you pass the variable to a function
    let c = owners_changed(a);
    println!("{c}");
    borrow();
    permission();
    mutable_reference();
    slices();
}

fn owners_changed(new_box: Box<i32>) -> Box<i32> {
    // new_box is now the owner of the heap box
    // if the return value of this function is not bound to another variable, the heap box will be deallocated
    new_box
}

fn borrow() {
    // use & to create a reference to a heap item
    // use * to dereference a reference
    // references are non-owning pointers
    // a is still the owner, b is a reference to a
    let mut a = Box::new(5);
    let b = &a;
    println!("b: {}", b);
    // dereference a, which is a pointer to the heap, to get the stored value
    let value_in_box = *a;
    println!("value in box: {}", value_in_box);
    // increments the item on the heap
    *a += 1;
    println!("a: {}", a);
    // create reference to a
    let ref_to_a = &a;
    // dereference once to get a, dereference again to get value in box
    let value_in_box = **ref_to_a;
    // direct reference to the heap, skipping a
    let ref_to_box = &*a;
    let c = *ref_to_box;
    // usually in rust we do not manually dereference. Rust automatically references and dereferences when using methods with the dot operator. It can handle multiple levels of referencing / dereferencing
    i32::abs(**ref_to_a); // explicit dereference
    ref_to_a.abs(); // implicit dereference

    // The read_only_reference function uses references, so ownership is never transfered to f_s1 and f_s2. If it was not using references, s1 and s2 would not be usable after calling the function
    let s1 = String::from("Hello");
    let s2 = String::from("world");
    read_only_reference(&s1, &s2);
}

fn read_only_reference(f_s1: &String, f_s2: &String) {
    println!("{} {}!", f_s1, f_s2);
}

fn permission() {
    // v is owner of data
    let mut v = vec![1, 2, 3];
    let mut v2 = vec![4, 5, 6];
    // num is reference to third element in v, num is now owner. v cannot mutate the data until num is done using it
    let mut num = &v[2];
    // num and *num have different permission, num can be reassinged to a difference reference, but *num cannot be written to through a
    num = &v2[2];
    // compiler knows this is the last place num is used, so ownership returns to v after this line. v is no longer borrowed
    println!("{}", num);
    // v is owner again, so can mutate data
    v.push(4);
    // the borrow checker is responsible for finding cases of aliasing and mutating at the same time in rust
}

fn mutable_reference() {
    let mut v = vec![1, 2, 3];
    // mutable reference using &mut gives reference write permission to the data through *num. creating a mutable reference means v does not have read permission anymore. this is what makes it safe. allow mutation, prevent aliasing by removing read permission.
    let num = &mut v[2];
    *num += 1;
    // v is now [1,2,4]
    println!("v: {:?}", v);
    // lifetime of a reference is the time of creation to the time of last use
    let mut x = 3;
    let y = &x;
    let mut z = *y;
    z += 1;
    x += z;
    println!("x: {}, z: {}", x, z);
    // data must outlive all its reference
    // flow is a different permission from read, write, and own. it specifies if it's allowed to be used in a particular expression
    // if a value does not own heap data, it can be copied without a move
}

fn slices() {
    // slices are way to represents a contiguous sequence of a string or array. they are "fat" references that contain both pointer and metadata
    let my_string = String::from("hello world");
    let first_word = &my_string[..6];
    let second_word = &my_string[6..];
    println!("first word: {first_word}");
    println!("second word: {second_word}");
    let string_vec = vec![String::from("hello")];
    // mutable slices
    let mut v = vec![1, 2, 3, 4];
    let (r0, r1) = v.split_at_mut(2);
    println!("r0: {:?}, r1: {:?}", r0, r1);
    r0[0] += 1;
    r1[1] += 1;
    println!("r0: {:?}, r1: {:?}", r0, r1);
    // type coercion? &Vec<String> -> &[String]
    let a: &[String] = &string_vec;
    println!("string pointer {:?}", a);
}

/*
Garbage collection downsides: performance overhead, unpredicatable, cannot tell when something is garbage collected from code alone
Garbage collection upsides: avoids issues like use after free
Ownership has no performance overhead at runtime, is predicable, and avoids undefined behavior. Downside is verbosity with complex types
*/
