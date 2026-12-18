use anyhow::{Context, Result, ensure};
use std::fs::File;
use std::io::Read;

#[derive(Debug)]
pub struct ShpHeader {
    file_code: i32,
    file_length: u32, // content length is measured in 16 bit words
    version: i32,
    shape_type: i32,
}

#[derive(Debug)]
pub struct ShpIndexRecord {
    /*
     * number of 16-bit words from the start of the
     * main file to the first byte of the record header for the record.
     */
    offset: u32,
    /*
     * content length stored in the index record is the same
     * as the value stored in the main file record header
     */
    content_length: u32, //e length is the total length of the file in 16-bit words
}

impl ShpIndexRecord {
    pub fn from_bytes(buf: &[u8; 8]) -> Result<Self> {
        Ok(Self {
            offset: read_int_big(&buf[0..4])? as u32,
            content_length: read_int_big(&buf[4..8])? as u32,
        })
    }
}

pub fn read_int_big(bytes: &[u8]) -> Result<i32> {
    Ok(i32::from_be_bytes(bytes.try_into()?))
}

pub fn read_int_little(bytes: &[u8]) -> Result<i32> {
    Ok(i32::from_le_bytes(bytes.try_into()?))
}

// See https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf
pub fn read_index_file(filename: &str) -> Result<Vec<u8>> {
    let mut file = File::open(filename).with_context(|| format!("Can't open file {filename}"))?;
    let mut header = [0u8; 100];
    file.read_exact(&mut header)?;

    let res = read_header(&header)?;
    println!("{res:?}");

    let mut records: Vec<ShpIndexRecord> = Vec::new();
    for _ in 0..((res.file_length * 2)
        .checked_sub(100)
        .context("file_length too small")?
        / 8)
    {
        let mut record_bytes = [0u8; 8];
        file.read_exact(&mut record_bytes)?;
        records.push(ShpIndexRecord::from_bytes(&record_bytes)?);
    }

    println!("Found {} records.", records.len());
    let mut rest = Vec::new();
    file.read_to_end(&mut rest)?;
    Ok(rest)
}

pub fn read_header(header: &[u8]) -> Result<ShpHeader> {
    for i in 1..=5 {
        for j in 0..4 {
            let idx = 4 * i + j;
            ensure!(header[idx] == 0u8, "byte {} is not 0", idx);
        }
    }
    Ok(ShpHeader {
        file_code: read_int_big(&header[0..4])?,
        file_length: read_int_big(&header[24..28])? as u32,
        version: read_int_little(&header[28..32])?,
        shape_type: read_int_little(&header[32..36])?,
    })
}

pub fn _read_test(filename: &str) {
    let mut file = File::open(filename).expect("Can't open file {filename}");
    let mut header = [0u8; 100];
    match file.read(&mut header) {
        Ok(100) => println!("got header {header:?}"),
        Ok(_) => panic!("Unexpected header"),
        Err(e) => panic!("{e}"),
    }
}
