use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();

    for i in 1..=n {
        println!("{}", "*".repeat(i as usize));
        println!();
    }
    for i in (1..n).rev() {
        println!("{}", "*".repeat(i as usize));
        println!();
    }
}