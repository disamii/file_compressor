use std::fs::File;
use std::io;
fn main() {
    let mut path = String::new();
    println!("enter the path file you want to compress");
    io::stdin().read_line(&mut path).expect("path is must");
    let path = path.trim();

    if let Ok(file) = File::open(path) {
        if let Ok(metadata) = file.metadata() {
            print!("size before compressing {}", metadata.len())
        } else {
            print!("failed to find size ")
        }
    } else {
        print!("failed to read file")
    }
}
