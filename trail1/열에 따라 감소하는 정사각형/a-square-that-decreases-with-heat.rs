use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    for _ in 0..n {
        for i in (1..=n).rev() {
            print!("{i} ");
        }
        println!();
    }
}