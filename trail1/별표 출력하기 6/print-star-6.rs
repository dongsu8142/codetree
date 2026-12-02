use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    for i in (1..=n).rev() {
        print!("{}", "  ".repeat((n - i) as usize));
        println!("{}", "* " .repeat((i * 2 - 1) as usize));
    }
    for i in 2..=n {
        print!("{}", "  ".repeat((n - i) as usize));
        println!("{}", "* " .repeat((i * 2 - 1) as usize));
    }
}