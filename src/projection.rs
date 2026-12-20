use crate::shape_reader::Point;
use anyhow::{Context, Result, bail, ensure};
use core::f64;
use serde::Deserialize;
use std::fs::read;
use std::path::Path;

#[derive(Deserialize, Debug)]
pub struct PrjConfig {
    title: String,
    spheroid: Spheroid,
    unit: DegreeUnit,
}

#[derive(Deserialize, Debug)]
pub struct Spheroid {
    a: f64,
    inv_f: f64,
}

#[derive(Deserialize, Debug)]
pub struct DegreeUnit {
    name: String,
    value: f64,
}

impl Spheroid {
    pub fn major(&self) -> f64 {
        self.a
    }
    pub fn minor(&self) -> f64 {
        self.a * (1.0 - 1.0 / self.inv_f)
    }
}

pub fn read_prj_toml(path: impl AsRef<Path>) -> Result<PrjConfig> {
    let path = path.as_ref();
    let buf = read(path).with_context(|| format!("Can't open file {}", path.display()))?;
    Ok(toml::from_slice(&buf)?)
}

pub fn mercator(p: &Point, meridian: f64) -> Point {
    // Converts (lat, long) to (x,y) based on merdian (-180 .. 180)
    // Its unscaled - scale it after
    //
    // x ranges from -180 to +180
    // y is unbounded (need to clip it)
    Point {
        x: (p.x - meridian) * f64::consts::PI / 180.0,
        y: f64::ln(f64::tan(
            p.y * f64::consts::PI / 360.0 + f64::consts::PI / 4.0,
        )),
    }
}
