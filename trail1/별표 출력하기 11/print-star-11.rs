use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();

    for i in 1..=(n * 2 + 1) {
        if i % 2 == 1 {
            println!("{}", "* ".repeat((n * 2 + 1) as usize));
        } else {
            println!("{}", "*   ".repeat((n + 1) as usize));
        }
    }
}