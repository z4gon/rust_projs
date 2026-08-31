use std::io;

fn main() {
    // in Rust everything is on the stack, unless explicitly put in heaph using Box, Vec, Rc, Arc, etc

    // ------------------------------------
    // scalar
    // ------------------------------------

    // signed integer
    // −2^(n − 1) to 2^(n − 1) − 1
    // uses two complement repr

    let _signed_1: i8 = -1; // -128..=127
    let _signed_2: i16 = -2; // -32768..=32767
    let _signed_3: i32 = -3; // -2147483648..=2147483647
    let _signed_4: i64 = -4; // -9223372036854775808..=9223372036854775807
    let _signed_5: i128 = -5; // -170141183460469231731687303715884105728..=170141183460469231731687303715884105727
    let _signed_6: isize = -6; // arch dependent, 64x or 32x

    // unsigend integer
    // 0 to 2^n − 1

    let _unsigned_1: u8 = 1; // 0..=255
    let _unsigned_2: u16 = 2; // 0..=65535
    let _unsigned_3: u32 = 3; // 0..=4294967295
    let _unsigned_4: u64 = 4; // 0..=18446744073709551615
    let _unsigned_5: u128 = 5; // max 340282366920938463463374607431768211455
    let _unsigend_6: usize = 6; // arch dependent, 64x or 32x

    // NOTE: never rely on integer overflow wrapping behavior

    // literals

    let _decimal = 98_222;
    let _hex = 0xff; // 255 = 240 + 15 = 16^1 * 15 + 16^0 * 15
    let _oct = 0o77; // 63 = 56 + 7 = 8^1 * 7 + 8^0 * 7
    let _binary = 0b1111_0000; // 240 = 128 + 64 + 32 + 16 = 2^7 + 2^6 + 2^5 + 2^4
    let _byte = b'A'; // 65

    // floating point IEEE-754

    let _double = 2.0; // f64 by default
    let _float: f32 = 2.0; // f32

    // booleans

    let _is_raining = true;
    let _is_sunny: bool = false;

    // char
    // 4 bytes, Unicode

    let _char_1 = 'Z';
    let _char_2: char = 'C';
    let _emoji = '🚀';

    // ------------------------------------
    // compound
    // ------------------------------------

    // tuples
    // fixed length

    let _tuple_1: (i32, f64, u8) = (500, 6.4, 2);
    let _tuple_2 = (200, 4.5, 3);

    let (x, y, z) = _tuple_2; // destructure
    println!("The tuple is x={}, y={}, z={}", x, y, z);

    let w = (350, 23.1, 10);
    let a = w.0; // acces with period
    let b = w.1;
    let c = w.2;
    println!("The tuple is a={}, b={}, c={}", a, b, c);

    let _unit_value = (); // represents empty value, empty return type

    // arrays
    // fixed length, homogeneous types, stack allocated

    let _my_list = [1, 2, 3, 4, 5];

    // not flexible like vec, vec can grow/shrink because lives in heap
    let _months = [ "January", "February", "March", "April", "May", "June", "July", "August", "September", "November", "December"];

    let _list_typed: [i32; 6] = [1, 2, 3, 4, 5, 6]; // [type;length]

    // 5 elems all set to value 3
    let _list_threes = [3; 5]; // [3, 3, 3, 3, 3]

    // access
    let _first = _my_list[0];
    let _last = _my_list[1];

    // invalid access
    // 10 raises
    // index out of bounds: the len is 5 but the index is 10
    // other langs don't check this and let you access invalid memory
    access_elem();

    let mut _some_list = [1, 2, 3, 4, 5]; // mutable
    _some_list[1] = 100;
    println!("Value at pos [1] is: {}", _some_list[1]);
}

fn access_elem() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered is not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}