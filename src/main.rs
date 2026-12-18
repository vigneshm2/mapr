mod shx_reader;

fn main() {
    let index_filename = "countries/ne_10m_admin_0_countries.shx";

    println!("Reading index file {index_filename}");
    let e = shx_reader::read_index_file(index_filename);
    assert!(e.is_ok_and(|v| v.is_empty()));
}
