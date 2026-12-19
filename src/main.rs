mod shape_reader;

fn main() {
    let index_filename = "countries/ne_10m_admin_0_countries.shx";
    let dbf_filename = "countries/ne_10m_admin_0_countries.dbf";

    println!("Reading index file {index_filename}");
    let index = shape_reader::read_index_file(index_filename).expect("Index read failed.");
    println!(
        "Index header: {header:?}, found {len} records",
        header = index.header,
        len = index.len()
    );

    println!("Reading dbf file {dbf_filename}");
    let db = shape_reader::read_dbf_file(dbf_filename).expect("DBF read failed.");
    println!("Found {} db records.\n Record 1: {:?}", db.len(), db[0]);
    assert_eq!(index.len(), db.len())
}
