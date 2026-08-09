use std::env;
use std::fs::File;
use std::io::{self, BufReader, Read};

const CHUNK_SIZE: usize = 16;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let mut reader: Box<dyn Read> = if args.len() > 1 {
        Box::new(BufReader::new(File::open(&args[1])?))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    let mut buffer = [0u8; CHUNK_SIZE];
    let mut offset: usize = 0;

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }

        print!("{:08x}  ", offset);

        for i in 0..CHUNK_SIZE {
            if i < bytes_read {
                print!("{:02x} ", buffer[i]);
            } else {
                print!("   ");
            }

            if i == 7 {
                print!(" ");
            }
        }

        print!(" |");

        for &byte in &buffer[..bytes_read] {
            if byte.is_ascii_graphic() || byte == b' ' {
                print!("{}", byte as char);
            } else {
                print!(".");
            }
        }

        println!("|");

        offset += bytes_read;
    }

    if offset > 0 {
        println!("{:08x}", offset);
    }

    Ok(())
}
