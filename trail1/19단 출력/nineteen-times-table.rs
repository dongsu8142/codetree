use std::io;

fn main() {
    for i in 1..=19 {
        for j in 1..=19 {
            if j != 1 && j % 2 == 0 {
                print!(" / ");
            }
            print!("{i} * {j} = {}", i * j);
            if j % 2 == 0 || j == 19 {
                println!();
            }
        }
    }
}