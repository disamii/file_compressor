use std::fs::File;
use std::io;
use std::io::copy;
use std::io::{BufReader, BufWriter};

fn main() {
    let mut path = String::new();
    let output = File::create("comppressed.txt").expect("error to create file");
    let mut writer = BufWriter::new(output);

    println!("enter the path file you want to compress");
    io::stdin().read_line(&mut path).expect("path is must");
    let path = path.trim();

    if let Ok(file) = File::open(path) {
        if let Ok(metadata) = file.metadata() {
            println!("size before compressing {}", metadata.len())
        } else {
            println!("failed to find size ")
        }
        let mut reader = BufReader::new(file);
        copy(&mut reader, &mut writer);
        if let Ok(metadata) = writer.get_ref().metadata() {
            println!("size of new copied file {}", metadata.len())
        } else {
            println!("failed to find size of copied  ")
        }


    } else {
        println !("failed to read file")
    }
}
