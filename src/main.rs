mod shx_reader;

fn main() {
    println!("Hello, world!");

    let e = shx_reader::read_index_file("countries/ne_10m_admin_0_countries.shx");
    println!("{e:?}")
}
