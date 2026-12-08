use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    for i in 0..n {
        for j in (0..=i).rev() {
            print!("{} ", n - j);
        }
        println!()
    }
}