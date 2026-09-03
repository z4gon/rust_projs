fn main() {
    let chunks = [
        "Twelve drummers drumming,",
        "Eleven pipers piping,",
        "Ten lords a-leaping,",
        "Nine ladies dancing,",
        "Eight maids a-milking,",
        "Seven swans a-swimming,",
        "Six geese a-laying,",
        "Five golden rings,",
        "Four calling birds,",
        "Three French hens,",
        "Two turtle doves,",
    ];

    let days = [
        "first",  "second",  "third",  "fourth",  "fifth",  "sixth",
        "seventh",  "eighth",  "ninth",  "tenth",  "eleventh",  "twelfth",
    ];

    for i in 0..12 {
        println!("On the {} day of Christmas,", days[i]);
        println!("my true love sent to me");

        if i > 0 {
            for j in 11 - i..11 {
                println!("{}", chunks[j]);
            }
        }

        let start = if i == 0 { "a" } else { "And a" };
        let end = if i == 11 { "!" } else { "" };
        println!("{start} partridge in a pear tree{end}");

        println!("");
    }
}
