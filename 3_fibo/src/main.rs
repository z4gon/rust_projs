fn main() {
    fibonacci(0);
    fibonacci(1);
    fibonacci(2);
    fibonacci(3);
    fibonacci(4);
    fibonacci(5);
    fibonacci(6);
    fibonacci(7);
    fibonacci(8);
    fibonacci(9);
    fibonacci(10);
}

fn fibonacci(n: u32) {
    let mut a = 0;
    let mut b = 1;

    if n < 0 {
        panic!();
    }

    if n < 2 {
        let result = if n == 0 { a } else { b };
        println!("Fibo({n}) = {result}");
        return;
    }

    let mut i = 1;
    while i < n {
        let x = a + b;
        a = b;
        b = x;

        i += 1;
    }
    println!("Fibo({n}) = {b}");
}