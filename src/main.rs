use std::env;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};

const CHUNK_SIZE: usize = 16;

fn read_chunk_or_eof<R: Read>(reader: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

fn format_hex_line(offset: usize, chunk: &[u8]) -> String {
    let mut line = String::with_capacity(80);
    let _ = write!(line, "{offset:08x}  ");

    for i in 0..CHUNK_SIZE {
        if i < chunk.len() {
            let _ = write!(line, "{:02x} ", chunk[i]);
        } else {
            line.push_str("   ");
        }
        if i == 7 {
            line.push(' ');
        }
    }

    line.push_str(" |");
    for &byte in chunk {
        if byte.is_ascii_graphic() || byte == b' ' {
            line.push(byte as char);
        } else {
            line.push('.');
        }
    }
    line.push('|');
    line
}

fn dump<R: Read, W: Write>(reader: &mut R, out: &mut W) -> io::Result<usize> {
    let mut buffer = [0u8; CHUNK_SIZE];
    let mut offset = 0usize;

    loop {
        let bytes_read = read_chunk_or_eof(reader, &mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        writeln!(out, "{}", format_hex_line(offset, &buffer[..bytes_read]))?;
        offset += bytes_read;
    }

    if offset > 0 {
        writeln!(out, "{offset:08x}")?;
    }
    Ok(offset)
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let mut reader: Box<dyn Read> = if args.len() > 1 {
        Box::new(BufReader::new(File::open(&args[1])?))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    dump(&mut reader, &mut out)?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct ShortReader<'a> {
        data: &'a [u8],
        step: usize,
        pos: usize,
    }

    impl<'a> Read for ShortReader<'a> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = self.step.min(buf.len()).min(self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    #[test]
    fn formats_partial_chunk_with_ascii_and_dots() {
        let line = format_hex_line(0x10, b"AB\x00\n!");
        assert_eq!(
            line,
            "00000010  41 42 00 0a 21                                    |AB..!|"
        );
    }

    #[test]
    fn handles_short_reads_across_chunks() {
        let input = b"0123456789abcdefXYZ";
        let mut reader = ShortReader {
            data: input,
            step: 3,
            pos: 0,
        };
        let mut out = Vec::new();
        let total = dump(&mut reader, &mut out).unwrap();
        assert_eq!(total, input.len());

        let mut expected = Vec::new();
        dump(&mut Cursor::new(input), &mut expected).unwrap();
        assert_eq!(out, expected);
    }
}
