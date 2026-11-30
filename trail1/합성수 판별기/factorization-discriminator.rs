use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u16 = input.trim().parse().unwrap();
    let mut bo = false;
    for i in 2..n {
        if n % i == 0 {
            bo = true;
        }
    }
    if bo {
        println!("C");
    } else {
        println!("N");
    }
}