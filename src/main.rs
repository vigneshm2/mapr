mod shx_reader;

fn main() {
    println!("Hello, world!");

    shx_reader::read_test("countries/ne_10m_admin_0_countries.shx");
}
