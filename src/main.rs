extern crate flate2;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::File;
use std::io;
use std::io::copy;
use std::io::BufReader;

fn main() {
    let mut path = String::new();
    let output = File::create("comppressed.txt").expect("error to create file");
    let mut encoder = GzEncoder::new(output, Compression::default());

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
        copy(&mut reader, &mut encoder).unwrap();
        let output = encoder.finish().unwrap();
                if let Ok(metadata) = output.metadata() {
            println!("size after  compressing {}", metadata.len())
        } else {
            println!("failed to find size ")
        }
    } else {
        println!("failed to read file")
    }
}
