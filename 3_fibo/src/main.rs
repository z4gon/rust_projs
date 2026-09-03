fn main() {
    for i in 0..=10 {
        fibonacci(i);
    }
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