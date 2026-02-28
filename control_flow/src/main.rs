fn main() {
    println!("Hello, world!");
    let number = 4;
    // expression after if must be a boolean, will not automatically convert
    if number == 3 {
        println!("number is three");
    } else if number == 4 {
        println!("number is 4");
    } else {
        println!("number is not three or four");
    }

    // inline if expression in a let statement
    let condition = true;
    // the type of each expression in an inline if must be the same
    let option_a = 12;
    let option_b = 15;
    let number = if condition { option_a } else { option_b };
    println!("the value of number is {number}");

    // loops: loop, for, while
    // loop will keep running forever until a break or return
    let mut count = 0;
    // label the loop as 'outer_loop
    'outer_loop: loop {
        println!("outer loop coutn {count}");

        let mut remaining = count;
        loop {
            println!("remaining is {remaining}");
            if remaining == 10 {
                // can use label to break the outer loop from another scope
                break 'outer_loop;
            } else if remaining <= 2 {
                // break without a label will exit the loop of the current scope, the inner loop
                break;
            }
            remaining -= 1;
        }
        count += 1;
    }

    // while: syntax sugar for loop and break
    let mut count = 0;
    while count < 3 {
        println!("count: {count}");
        count += 1;
    }

    // for loops over items in a collction, like array
    let a = ["a", "b", "c", "d", "e"];
    for element in a {
        println!("element in a is {element}");
    }
    // for in range with (a..b) syntax, rev to reverse
    for i in (1..10).rev() {
        println!("counting down {i}");
    }

    println!("72f in celsius is {}", f_to_c(72.0));

    println!("the 5th fib number is {}", fib_n(5));

    twelve_days_of_christmas();
}

fn f_to_c(f: f32) -> f32 {
    (f - 32.0) / 1.8
}

fn fib_n(n: i32) -> i32 {
    if n == 0 {
        return 1;
    } else if n == 1 {
        return 1;
    }
    fib_n(n - 1) + fib_n(n - 2)
}

fn twelve_days_of_christmas() {
    let day_and_verses = [
        ("first", "a partridge in a pear tree"),
        ("second", "two turtle doves"),
        ("third", "three french hens"),
        ("fourth", "four calling birds"),
        ("fifth", "five golden rings"),
        ("sixth", "six geese a-laying"),
        ("seventh", "seven swans a-swimming"),
        ("eighth", "eight maids a-milking"),
        ("ninth", "nine ladies dancing"),
        ("tenth", "ten lords a-leaping"),
        ("eleventh", "eleven pipers piping"),
        ("twelveth", "twelve drummers drumming"),
    ];

    for i in (0..day_and_verses.len()) {
        let (day, verse) = day_and_verses[i];
        println!("On the {day} day of Christmas my true love sent to me");
        println!("{}", verse);
        for j in (0..i).rev() {
            let (_day, verse) = day_and_verses[j];
            if j == 0 {
                print!("and ")
            }
            println!("{}", verse);
        }
        println!();
    }
}
