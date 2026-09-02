fn main() {
    // -------------------------
    // if statements
    // -------------------------

    let number = 3;

    if number < 5 {
        println!("condition was true"); // arm
    } else {
        println!("condition was false"); // arm
    }

    // if number { ... } // compiler error, rust doesn't auto convert non booleans to booleans

    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3 or 2");
    }

    let condition = true;
    let number = if condition { 3 } else { 4 }; // similar to ternary: cond ? a : b

    println!("Ternary operator assignment is {number}");

    // let x = if condition { 3 } else { "hello" }; // compiler error, type mismatch

    // -------------------------
    // loops
    // -------------------------

    let mut counter = 0;
    loop {
        counter += 1;
        println!("count {counter}");

        if counter == 3 {
            break; // exits the loop
        }
    }

    let mut counter = 0;
    loop {
        counter += 1;

        if counter % 2 == 0 {
            continue; // skips remaining code in iteration, and goes to next iteration 
        }

        println!("odds {counter}");

        if counter == 11 {
            break; // exits the loop
        }
    }

    // infinite loop
    // loop {
    //     println!("again!");
    // }

    let mut counter = 0;
    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2; // return a value when breaking, can assign the loop itself to a var
        }
    }; // needs ; here to assign

    println!("result {result}");

    // return; will exit the func where the loop is running

    // loop labels
    let mut outer_count = 0;
    'outer_loop: loop {
        outer_count += 1;
        println!("outer_count {outer_count}");

        let mut inner_count = 0;
        loop {
            inner_count += 1;
            println!("    inner_count {inner_count}");

            if inner_count == 9 {
                break;
            }
            if outer_count == 2 {
                break 'outer_loop;
            }
        }
    }

    // -------------------------
    // while
    // -------------------------

    let mut number = 3;

    while number != 0 {
        println!("number {number}");
        number -= 1;
    }

    // -------------------------
    // for
    // -------------------------

    let list = [1, 2, 3, 4, 5];
    for element in list {
        println!("the value is {element}");
    }

    // fors with ranges
    for number in (1..4).rev() { // range, reversed
        println!("T minus {number}");
    }
    println!("liftoff!");
}
