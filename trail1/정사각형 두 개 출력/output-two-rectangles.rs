use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();

    for _ in 0..n {
        println!("{}", "*".repeat(n as usize));
    }
    println!();
    for _ in 0..n {
        println!("{}", "*".repeat(n as usize));
    }
}