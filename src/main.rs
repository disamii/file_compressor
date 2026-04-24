use std::io;
fn main() {
    let mut  my_name=String::new();
    io::stdin().read_line(&mut my_name).expect("failed to read");
    let input = my_name.trim(); 
    println!("this the input you have submitted: {}", input);
}
