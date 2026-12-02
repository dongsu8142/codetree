use std::io::{self, Read};

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();
    let iter = input.split_whitespace()
        .map(|s| s.parse::<u8>().unwrap())
        .filter(|s| s % 3 == 0);
    
    println!("{}", if iter.count() == 5 {1} else {0});
}