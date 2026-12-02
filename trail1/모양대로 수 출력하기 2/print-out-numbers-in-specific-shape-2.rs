use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    let mut cnt = 0;

    for _ in 0..n {
        for _ in 0..n {
            cnt = if cnt == 8 {2} else {cnt + 2};
            print!("{cnt} ");
        }
        println!();
    }
}