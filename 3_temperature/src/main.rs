fn main() {
    let values = [-10, 0, 100];
    for c in values {
        let f = celsius_to_fahrenheit(c);
        println!("{c} °C = {f} °F");
    }

    let values = [-20, 0, 200];
    for f in values {
        let c = fahrenheit_to_celsius(f);
        println!("{f} °F = {c:.2} °C"); // :.2 shows only 2 decimal numbers
    }
}

fn celsius_to_fahrenheit(degrees: i32) -> f32 {
    (degrees as f32 * 9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celsius(degrees: i32) -> f32 {
    (degrees as f32 - 32.0) * 5.0 / 9.0
}