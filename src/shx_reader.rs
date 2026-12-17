use std::fs::File;
use std::io::Read;

pub fn read_test(filename: &str){
    let mut file = File::open(filename);
    
    let mut header = [0u8 ; 100];
    let n = file.read(&mut header)?;
    println!("{file:?} {n:?} {header:?}");
}
