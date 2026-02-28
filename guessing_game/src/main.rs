// import io library
use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    // ! indicates macro
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is: {secret_number}");

    // loop to run forever
    loop {
        println!("Please input your guess.");
        // mut means mutable variable, immutable by default
        // :: means associated function of the type String
        let mut guess = String::new();

        io::stdin()
            // read_line appends user input to the string
            // & means the argument is a reference to the variable
            // references are also immutable by default, so need &mut
            .read_line(&mut guess)
            // read_line returns a Result, an enum with possible types Ok and Err
            // Ok contains successful value, Err means operation failed
            // expect will cuase program to fail with message if Result is Err
            .expect("Failed to read line");

        // create a new variable guess that shadows the old variable guess
        // annotate the type as u32 (unsigned 32 bit int)
        // parse will try to parse input as int
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        // cmp returns Ordering enum with 3 options, Less, Greater, Equal
        // match return of cmp with patterns then execute arm
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
