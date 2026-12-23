use crate::projection::mercator;
use crate::shape_reader::{Point, Polygon, Shape};
use anyhow::{Context, Result, bail, ensure};
use hsv::hsv_to_rgb;
use image::{Rgb, RgbImage};

pub type HSVCol = [f64; 3]; // expects [0..360.0, 0..1.0, 0..1.0]
pub const HSV_WHITE: HSVCol = [0f64, 0f64, 1f64];
#[derive(Debug)]
pub struct Canvas {
    xmin: i32,
    ymin: i32,
    width: usize,
    height: usize,
    c: Vec<Vec<HSVCol>>, // hsv colors
}

fn rgb(col: HSVCol) -> Rgb<u8> {
    Rgb(hsv_to_rgb(col[0], col[1], col[2]).into())
}
impl Canvas {
    pub fn new(width: usize, height: usize, xmin: i32, ymin: i32) -> Self {
        Self {
            xmin,
            ymin,
            width,
            height,
            c: vec![vec![HSV_WHITE; width]; height],
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, col: HSVCol) -> bool {
        if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
            self.c[y as usize][x as usize] = col;
            true
        } else {
            false
        }
    }
    pub fn plot_point(
        &mut self,
        p: &Point,
        thickness: usize,
        col: HSVCol,
    ) -> Result<(usize, usize)> {
        let (px, py) = (
            p.x.round() as i32 - self.xmin,
            p.y.round() as i32 - self.ymin,
        );
        let thickness = thickness as i32;
        let mut ok_p = None;
        for i in -thickness..=thickness {
            for j in -thickness..=thickness {
                let (x, y) = (px + i, py + j);
                if self.fill(x, y, col) {
                    ok_p = Some((x as usize, y as usize));
                }
            }
        }
        match ok_p {
            None => bail!("No point in range"),
            Some(k) => Ok(k),
        }
    }
    pub fn save_to(&self, path: &str) -> Result<()> {
        let img = RgbImage::from_fn(self.width as u32, self.height as u32, |x, y| {
            let row = (self.height - 1) - y as usize; // flip y so +y (north) is at the top
            rgb(self.c[row][x as usize])
        });
        img.save(path)
            .with_context(|| format!("Can't save image at {path}"))
    }
}

pub fn draw_shape(s: &Shape) -> Result<Canvas> {
    if let Shape::Polygon(poly) = s {
        draw_polygon(poly)
    } else {
        panic!("Only poly supported");
    }
}

fn bbox_to_corners(bbox: [f64; 4]) -> [Point; 4] {
    // bbox = [long_min, lat_min, long_max, lat_max]
    // corners = [bot left, bot right, top left, top right]
    let mut corners = [Point { x: 0.0, y: 0.0 }; 4];
    for i in 0..2 {
        for j in 0..2 {
            corners[2 * i + j] = Point {
                x: bbox[2 * j],
                y: bbox[1 + 2 * i],
            };
        }
    }
    corners
}

pub fn scale_largest_to(xscale: f64, yscale: f64, length: f64) -> (f64, f64, f64) {
    let ratio = length / f64::max(xscale, yscale);
    (xscale * ratio, yscale * ratio, ratio)
}

pub fn draw_polygon(poly: &Polygon) -> Result<Canvas> {
    let corners = bbox_to_corners(poly.bbox);
    let proj_corners = corners.map(|c| mercator(&c, 0.0));
    let xscale = proj_corners[1].x - proj_corners[0].x;
    let yscale = proj_corners[2].y - proj_corners[0].y;
    let (xscale, yscale, ratio) = scale_largest_to(xscale, yscale, 1000.0);
    let (width, height) = (
        usize::try_from(xscale.round() as i32)?,
        usize::try_from(yscale.round() as i32)?,
    );
    let min_corner = proj_corners[0].scale(ratio);

    let (xmin, ymin) = (min_corner.x.round() as i32, min_corner.y.round() as i32);
    let mut canvas: Canvas = Canvas::new(width, height, xmin, ymin);

    let n_parts = poly.parts.len();
    for (i, points) in poly.parts.iter().enumerate() {
        let col: HSVCol = [
            (1.0 - (i as f64) / (n_parts as f64 + 4.0)) * 360.0,
            0.5,
            0.5,
        ];
        for p in points {
            let proj = mercator(p, 0.0).scale(ratio);
            canvas.plot_point(&proj, 1, col)?;
        }
    }
    Ok(canvas)
}
