use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    let mut x: u8 = 65;

    for _ in 0..n{
        for _ in 0..n {
            print!("{}", x as char);
            x += 1;
        }
        println!()
    }
}