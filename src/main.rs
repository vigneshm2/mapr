mod draw;
mod projection;
mod shape_reader;
use dbase::FieldValue;

use crate::{draw::draw_polygon, projection::read_prj_toml, shape_reader::Shape};

fn test_shpfile() {
    let index_filename = "countries/ne_10m_admin_0_countries.shx";
    let dbf_filename = "countries/ne_10m_admin_0_countries.dbf";
    let shp_filename = "countries/ne_10m_admin_0_countries.shp";

    println!("Reading index file {index_filename}");
    let index = shape_reader::read_index_file(index_filename).expect("Index read failed.");
    println!(
        "Index header: {header:?}, found {len} records",
        header = index.header,
        len = index.len()
    );

    println!("Reading dbf file {dbf_filename}");
    let db = shape_reader::read_dbf_file(dbf_filename).expect("DBF read failed.");
    println!("Found {} db records.\n", db.len());
    assert_eq!(index.len(), db.len());
    println!("db entry 8: {:?}", db[8]);
    // for (idx, record) in db.iter().enumerate() {
    //     println!("Index: {}, Name: {}", idx, record["NAME_EN"]);
    // }

    println!("Reading shape file {shp_filename}");
    let shp = shape_reader::read_shape_file(shp_filename).expect("Shp read failed.");
    let poly0 = &shp.shapes[8];
    println!(
        "Shape header: {:?}, found {} records",
        shp.header,
        shp.shapes.len(),
    );
    if let Shape::Polygon(p) = poly0 {
        println!("Polygon 8 (Bbox={:?}): ", p.bbox);
        println!("{:?}... (len={})", &p.points[0..4], p.points.len());
        let c = draw_polygon(p, "").expect("No draws!");
        c.save_to("countries/out.png").expect("write faile");
    }
}

fn test_prj() {
    let prj_toml_filename = "countries/ne_10m_admin_0_countries.toml";
    let out = read_prj_toml(prj_toml_filename).expect("Prj Toml read failed.");
    println!("{out:?}");
}

fn main() {
    test_shpfile();
    // test_prj();
}
