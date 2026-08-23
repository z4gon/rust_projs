fn main() {
    // ------------------------------------
    // immutable
    // ------------------------------------

    let x = 5;
    println!("The value of x is: {x}");
    // x = 6; // compiler error

    // ------------------------------------
    // mutable
    // ------------------------------------

    let mut y = 5;
    println!("The value of y is: {y}");
    y = 6;
    println!("The value of y is: {y}");

    // ------------------------------------
    // constants
    // ------------------------------------
    //  - can't be mutable
    //  - type must be annotated
    //  - can be declared in any scope

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3; // compiler can evaluate this expr at compile time

    println!("Three Hours have {} seconds!", THREE_HOURS_IN_SECONDS);

    // ------------------------------------
    // shadowing
    // ------------------------------------
    
    let z = 5;
    let z = z + 1;

    {
        let z = z * 2;
        println!("The value of z in the inner scope is: {z}");
    }

    println!("The value of z is: {z}");

    // let mut spaces = "     ";
    // spaces = spaces.len(); // compiler error

    // change types when shadowing
    let spaces = "     ";
    let spaces = spaces.len();

    println!("The amount of spaces is {}", spaces);
}
