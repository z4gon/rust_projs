use std::cmp::Ordering; // enum
use std::io;
use rand::Rng; // trait

fn main() {
    println!("Guess the number!");

    // start..=end inclusive on lower/upper ends
    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // shadow var, trim new line and whitespace, parse to number (annotate u32 so parse knows)
        // this annotation + the cmp with guess make rust infer secret number is u32 too
        let guess: u32 = guess.trim().parse().expect("Please enter a number!");

        println!("You guessed: {guess}");

        // match forces to cover all possible enum variants
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too Small!"),
            Ordering::Greater => println!("Too Large!"),
            Ordering::Equal => {
                println!("You Win!");
                break;
            },
        }
    }
}