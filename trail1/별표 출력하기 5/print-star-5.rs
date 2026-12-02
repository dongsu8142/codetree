use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    for i in (1..=n).rev() {
        for _ in 0..i {
            print!("{}", "*".repeat(i as usize));
            print!(" ");
        }
        println!();
    }
}