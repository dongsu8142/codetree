use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();

    for i in 1..=n {
        for j in 1..=n {
            print!("{} ", 7 + (i * 2) + (j * 2));
        }
        println!();
    }
}