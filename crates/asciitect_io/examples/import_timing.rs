//! Times the import of a large photograph as a reference picture, as the application runs it: the
//! reduction to the limits and the PNG a project stores, which are most of its cost.
//!
//! Run it in release, where the numbers mean something:
//!   cargo run --release -p asciitect_io --example import_timing [photo.jpg ...]
//! Without a file, it times two photo-like pictures made here, of 12 and 48 million pixels:
//! smooth gradients, a few soft blobs and a little noise, as a camera gives. A file is read with
//! `import_picture`, its decoding included; a picture made here, with `import_rgba`.

use std::time::Instant;

use asciitect_io::{ImageError, Imported, import_picture, import_rgba};

/// Times each import this many times: the first run also pays for the memory the process takes.
const RUNS: usize = 3;

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        for (width, height) in [(4000, 3000), (8000, 6000)] {
            let rgba = photo_like(width, height, 7);
            time(&format!("photo-like {width} x {height}"), || {
                import_rgba(width, height, rgba.clone())
            });
        }
    }
    for file in files {
        let bytes = std::fs::read(&file).unwrap_or_else(|error| panic!("{file}: {error}"));
        time(&format!("{file} ({} bytes)", bytes.len()), || {
            import_picture(&bytes)
        });
    }
}

/// Runs `import` `RUNS` times and prints how long each took and what it kept.
fn time(name: &str, import: impl Fn() -> Result<Imported, ImageError>) {
    println!("{name}");
    for run in 1..=RUNS {
        let start = Instant::now();
        let imported = import().unwrap_or_else(|error| panic!("{name}: {error}"));
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        let picture = &imported.picture;
        println!(
            "  run {run}: {ms:6.0} ms, kept {} x {} (reduced from {:?}), PNG of {} bytes",
            picture.width(),
            picture.height(),
            imported.reduced_from,
            picture.png().len()
        );
    }
}

/// A photo-like picture, opaque, the same for the same seed.
fn photo_like(width: u32, height: u32, seed: u64) -> Vec<u8> {
    let mut random = Random(seed | 1);
    // Soft blobs, each a separable Gaussian: a factor for its column times one for its row.
    let blobs: Vec<(Vec<f32>, Vec<f32>, f32)> = (0..12)
        .map(|_| {
            let (x, y) = (random.unit(), random.unit());
            let spread = 0.03 + 0.12 * random.unit();
            let bell = |centre: f32, size: u32| -> Vec<f32> {
                (0..size)
                    .map(|at| {
                        let off = at as f32 / size as f32 - centre;
                        (-off * off / (2.0 * spread * spread)).exp()
                    })
                    .collect()
            };
            (
                bell(x, width),
                bell(y, height),
                random.unit() * 120.0 - 60.0,
            )
        })
        .collect();
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for row in 0..height as usize {
        let y = row as f32 / height as f32;
        for column in 0..width as usize {
            let x = column as f32 / width as f32;
            let blob: f32 = blobs
                .iter()
                .map(|(columns, rows, depth)| columns[column] * rows[row] * depth)
                .sum();
            let r = 60.0 + 150.0 * x + 30.0 * (6.0 * y).sin() + blob;
            let g = 40.0 + 120.0 * y + 40.0 * (5.0 * x + 2.0 * y).cos() + blob * 0.7;
            let b = 90.0 + 80.0 * (1.0 - x) * y + 30.0 * (9.0 * x * y).sin() - blob * 0.5;
            for channel in [r, g, b] {
                rgba.push((channel + random.noise()).clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

/// A xorshift generator: enough for pictures, not for anything else.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in [0, 1).
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Noise of mean 0 and a deviation of about 6, as a camera's: the sum of four uniform numbers.
    fn noise(&mut self) -> f32 {
        let sum: f32 = (0..4).map(|_| self.unit()).sum();
        // Four uniform numbers in [0, 1) have a mean of 2 and a deviation of 1 / sqrt(3).
        (sum - 2.0) * 6.0 * 3f32.sqrt()
    }
}
