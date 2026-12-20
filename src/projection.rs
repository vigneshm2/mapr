use anyhow::{Context, Result, bail, ensure};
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
    pub fn major(self) -> f64 {
        self.a
    }
    pub fn minor(self) -> f64 {
        self.a * (1.0 - 1.0 / self.inv_f)
    }
}

pub fn read_prj_toml(path: impl AsRef<Path>) -> Result<PrjConfig> {
    let path = path.as_ref();
    let buf = read(path).with_context(|| format!("Can't open file {}", path.display()))?;
    Ok(toml::from_slice(&buf)?)
}
