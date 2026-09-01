fn main() {
    println!("Hello, world!");
    another_function();
    show_number(
        112 // argument: concreate value for parameter
    );

    display_value(24, 'h');

    let a = 2;
    let b = 10;
    let result = multiply(a, b);
    println!("{} x {} = {}", a, b, result);
}

// snake case (same as vars)
// hoisted
fn another_function() { 
    println!("Another function!");
}

fn show_number(
    x: i32 // parameter: spacial variable in the function scope
) {
    println!("The value of x is {}", x);
}

fn display_value(v: i32, unit: char) {
    println!("Value is {v}{unit}");
}

fn multiply(a: i32, b: i32) -> i32 { // return type
    // function body has statemens and optionally ending in an expression

    // statements: perform action, don't return value
    // let x = (let y = 6); // compiler error
    // other langs let you do 'x = y = 6', not rust

    // fn defs are also statements

    // expressions: evaluate to a result value
    let result = {
        // last expression without semi colon in a scope, is the returned value
        // expressions don't include ending semicolon, adding one turns them into a statement
        a * b 
    };

    result // same here, implicit return
    // return result;
}