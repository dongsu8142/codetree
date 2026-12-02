use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.split_whitespace().map(|s| s.parse::<u8>().unwrap());
    let n = iter.next().unwrap();
    let m = iter.next().unwrap();

    for _ in 0..n {
        println!("{}", "* ".repeat(m as usize));
    }
}