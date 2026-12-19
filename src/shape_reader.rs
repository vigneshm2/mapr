use anyhow::{Context, Result, bail, ensure};
use dbase::FieldValue;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

pub type ShpDBRecord = HashMap<String, FieldValue>;
pub type ShpDB = Vec<ShpDBRecord>;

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

pub struct ShpIndex {
    pub header: ShpHeader,
    pub records: Vec<ShpIndexRecord>,
}

impl ShpIndexRecord {
    pub fn from_bytes(buf: &[u8; 8]) -> Result<Self> {
        Ok(Self {
            offset: u32::try_from(read_int_big(&buf[0..4])?)?,
            content_length: u32::try_from(read_int_big(&buf[4..8])?)?,
        })
    }
}

impl ShpHeader {
    pub fn from_bytes(header: &[u8; 100]) -> Result<Self> {
        for i in 1..=5 {
            for j in 0..4 {
                let idx = 4 * i + j;
                ensure!(header[idx] == 0u8, "byte {} is not 0", idx);
            }
        }
        Ok(ShpHeader {
            file_code: read_int_big(&header[0..4])?,
            file_length: u32::try_from(read_int_big(&header[24..28])?)?,
            version: read_int_little(&header[28..32])?,
            shape_type: read_int_little(&header[32..36])?,
        })
    }
}

impl ShpIndex {
    pub fn len(&self) -> usize {
        self.records.len()
    }
}

pub fn read_int_big(bytes: &[u8]) -> Result<i32> {
    Ok(i32::from_be_bytes(bytes.try_into()?))
}

pub fn read_int_little(bytes: &[u8]) -> Result<i32> {
    Ok(i32::from_le_bytes(bytes.try_into()?))
}

// See https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf
pub fn read_index_file(path: impl AsRef<Path>) -> Result<ShpIndex> {
    let path = path.as_ref();
    let mut file = BufReader::new(
        File::open(path).with_context(|| format!("Can't open file {}", path.display()))?,
    );
    parse_index_file(&mut file)
}

pub fn read_dbf_file(path: impl AsRef<Path>) -> Result<ShpDB> {
    Ok(dbase::read(path)?.into_iter().map(HashMap::from).collect())
}

pub fn parse_index_file(reader: &mut impl Read) -> Result<ShpIndex> {
    let mut header = [0u8; 100];
    reader.read_exact(&mut header)?;

    let header = ShpHeader::from_bytes(&header)?;

    let mut records: Vec<ShpIndexRecord> = Vec::new();
    for _ in 0..((header.file_length * 2)
        .checked_sub(100)
        .context("file_length too small")?
        / 8)
    {
        let mut record_bytes = [0u8; 8];
        reader.read_exact(&mut record_bytes)?;
        records.push(ShpIndexRecord::from_bytes(&record_bytes)?);
    }

    let mut rest = Vec::new();
    reader.read_to_end(&mut rest)?;
    if rest.is_empty() {
        Ok(ShpIndex { header, records })
    } else {
        bail!("Found {len} remaining bytes: {rest:?}", len = rest.len())
    }
}
