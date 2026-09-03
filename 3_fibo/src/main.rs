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

    for _i in 0..n {
        let x = a + b;
        a = b;
        b = x;
    }

    println!("Fibo({n}) = {a}");
}