use crate::projection::mercator;
use crate::shape_reader::{Point, Polygon, Shape};
use anyhow::{Context, Result, bail, ensure};
use image::{Rgb, RgbImage};

#[derive(Debug)]
pub struct Canvas {
    xmin: i32,
    ymin: i32,
    width: usize,
    height: usize,
    c: Vec<Vec<u32>>,
}

impl Canvas {
    pub fn new(width: usize, height: usize, xmin: i32, ymin: i32) -> Self {
        Self {
            xmin,
            ymin,
            width,
            height,
            c: vec![vec![0u32; width]; height],
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, col: u32) -> bool {
        if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
            self.c[y as usize][x as usize] = col;
            true
        } else {
            false
        }
    }
    pub fn plot_point(&mut self, p: &Point, thickness: i32) -> Result<(usize, usize)> {
        let (px, py) = (
            p.x.round() as i32 - self.xmin,
            p.y.round() as i32 - self.ymin,
        );
        let mut ok_p = None;
        for i in -thickness..thickness {
            for j in -thickness..thickness {
                let (x, y) = (px + i, py + j);
                if self.fill(x, y, 1) {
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
        let img = RgbImage::from_fn(self.width as u32, self.width as u32, |x, y| {
            let row = (self.height - 1) - y as usize; // flip y so +y (north) is at the top
            match self.c[row][x as usize] {
                0 => Rgb([255, 255, 255]), // white background
                _ => Rgb([0, 0, 0]),       // black pixel
            }
        });
        img.save(path)?
    }
}

pub fn draw_shape(s: &Shape, filename: &str) -> Result<Canvas> {
    if let Shape::Polygon(poly) = s {
        draw_polygon(poly, filename)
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

pub fn draw_polygon(poly: &Polygon, filename: &str) -> Result<Canvas> {
    let corners = bbox_to_corners(poly.bbox);
    let proj_corners = corners.map(|c| mercator(&c, 0.0));
    println!("Corners: {proj_corners:?}");
    let xscale = proj_corners[1].x - proj_corners[0].x;
    let yscale = proj_corners[2].y - proj_corners[0].y;
    let (xscale, yscale, ratio) = scale_largest_to(xscale, yscale, 100.0);
    println!("{xscale} {yscale} {ratio}");
    let (width, height) = (
        usize::try_from(xscale.round() as i32)?,
        usize::try_from(yscale.round() as i32)?,
    );
    let min_corner = proj_corners[0].scale(ratio);

    let (xmin, ymin) = (min_corner.x.round() as i32, min_corner.y.round() as i32);
    let mut canvas: Canvas = Canvas::new(width, height, xmin, ymin);

    for p in &poly.points[0..10] {
        let proj = mercator(p, 0.0).scale(ratio);
        println!("Plotting {p:?} -> {proj:?}");
        canvas.plot_point(&proj, 5)?;
    }
    Ok(canvas)
}
