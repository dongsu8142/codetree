use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    let mut cnt: usize = 0;

    for i in 1..=n {
        for _ in 1..=i {
            cnt += 1;
            print!("{cnt} ");
        }
        println!();
    }
}