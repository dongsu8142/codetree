use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();

    for i in 0..(n * 2) {
        if i == 0 {
            println!("*");
        } else if i % 2 == 0 {
            println!("{}", "* ".repeat((1 + i / 2) as usize));
        } else {
            println!("{}", "* ".repeat((n - (i - 1) / 2) as usize));
        }
    }
}