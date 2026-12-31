//! Local asset pipeline. No proprietary archive decoder is claimed.
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub species_hash: u32,
    pub variant: String,
    pub model_source: String,
    pub game_version: Option<String>,
    pub fingerprint: String,
    pub generated_at: u64,
    pub width: u32,
    pub height: u32,
    pub file: String,
    pub provenance: String,
    pub fidelity: String,
}
pub fn discover_archives(game: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
        if depth > 3 {
            return;
        }
        if let Ok(es) = std::fs::read_dir(dir) {
            for e in es.flatten() {
                let p = e.path();
                if p.is_symlink() {
                    continue;
                }
                if p.is_dir() {
                    walk(&p, depth + 1, out);
                } else if p
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("arc") || s.eq_ignore_ascii_case("tab"))
                {
                    out.push(p);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(game, 0, &mut out);
    out.sort();
    out
}
pub fn import_png(
    source: &Path,
    cache: &Path,
    hash: u32,
    provenance: &str,
) -> Result<Manifest, String> {
    let meta = std::fs::metadata(source).map_err(|e| e.to_string())?;
    if meta.len() > 32 * 1024 * 1024 {
        return Err("Image trop volumineuse (32 Mio maximum)".into());
    }
    let mut reader = image::ImageReader::open(source)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    reader.limits(image::Limits::default());
    let img = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
    if img.width() > 8192 || img.height() > 8192 {
        return Err("Dimensions maximales : 8192 × 8192".into());
    }
    let mask = alpha_crop(&img)?;
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    let file = format!("{hash:08X}.png");
    mask.save(cache.join(&file)).map_err(|e| e.to_string())?;
    let raw = std::fs::read(source).map_err(|e| e.to_string())?;
    let m = Manifest {
        species_hash: hash,
        variant: "representative".into(),
        model_source: source.display().to_string(),
        game_version: None,
        fingerprint: format!("{:x}", Sha256::digest(&raw)),
        generated_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        width: mask.width(),
        height: mask.height(),
        file,
        provenance: provenance.into(),
        fidelity: "Import utilisateur — fidélité non vérifiée".into(),
    };
    std::fs::write(
        cache.join(format!("{hash:08X}.json")),
        serde_json::to_vec_pretty(&m).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(m)
}
pub fn alpha_crop(img: &RgbaImage) -> Result<RgbaImage, String> {
    let mut bounds = (img.width(), img.height(), 0, 0);
    let mut found = false;
    let mut transparent = false;
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] < 255 {
            transparent = true;
        }
        if p[3] > 0 {
            found = true;
            bounds.0 = bounds.0.min(x);
            bounds.1 = bounds.1.min(y);
            bounds.2 = bounds.2.max(x);
            bounds.3 = bounds.3.max(y);
        }
    }
    if !found {
        return Err("Image entièrement transparente".into());
    }
    if !transparent {
        return Err("Fond opaque : importez un PNG avec un canal alpha détourage effectué".into());
    }
    let mut out = image::imageops::crop_imm(
        img,
        bounds.0,
        bounds.1,
        bounds.2 - bounds.0 + 1,
        bounds.3 - bounds.1 + 1,
    )
    .to_image();
    for p in out.pixels_mut() {
        *p = Rgba([255, 255, 255, p[3]]);
    }
    Ok(out)
}
pub fn load(cache: &Path, hash: u32) -> Option<RgbaImage> {
    image::open(cache.join(format!("{hash:08X}.png")))
        .ok()
        .map(|i| i.into_rgba8())
}
/// Original rough demo shape; deliberately not attributed to the game's models.
pub fn demo_mask(bear: bool) -> RgbaImage {
    let polygon: Vec<(f32, f32)> = if bear {
        vec![
            (12., 43.),
            (20., 27.),
            (58., 24.),
            (78., 31.),
            (85., 22.),
            (90., 24.),
            (91., 31.),
            (104., 36.),
            (110., 45.),
            (99., 50.),
            (89., 49.),
            (85., 79.),
            (76., 79.),
            (74., 57.),
            (42., 56.),
            (35., 80.),
            (26., 80.),
            (28., 53.),
            (14., 55.),
        ]
    } else {
        vec![
            (13., 37.),
            (20., 30.),
            (60., 30.),
            (78., 24.),
            (79., 17.),
            (72., 8.),
            (71., 1.),
            (76., 9.),
            (82., 13.),
            (87., 5.),
            (86., 0.),
            (90., 6.),
            (87., 17.),
            (94., 18.),
            (101., 25.),
            (112., 29.),
            (110., 35.),
            (97., 34.),
            (87., 43.),
            (81., 77.),
            (76., 77.),
            (77., 49.),
            (67., 48.),
            (64., 78.),
            (59., 78.),
            (59., 48.),
            (35., 48.),
            (28., 78.),
            (23., 78.),
            (26., 48.),
            (21., 47.),
            (16., 77.),
            (11., 77.),
            (15., 43.),
            (8., 39.),
            (3., 28.),
            (9., 33.),
        ]
    };
    let mut out = RgbaImage::new(120, 84);
    for y in 0..84 {
        for x in 0..120 {
            let mut inside = false;
            let xf = x as f32 + 0.5;
            let yf = y as f32 + 0.5;
            let mut j = polygon.len() - 1;
            for i in 0..polygon.len() {
                let (xi, yi) = polygon[i];
                let (xj, yj) = polygon[j];
                if (yi > yf) != (yj > yf) && xf < (xj - xi) * (yf - yi) / (yj - yi) + xi {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                out.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_is_color_independent_and_cropped() {
        let mut i = RgbaImage::new(8, 8);
        i.put_pixel(3, 4, Rgba([1, 2, 3, 200]));
        let m = alpha_crop(&i).expect("mask");
        assert_eq!(m.dimensions(), (1, 1));
        assert_eq!(m.get_pixel(0, 0).0, [255, 255, 255, 200]);
    }
    #[test]
    fn rejects_opaque_screenshots() {
        assert!(alpha_crop(&RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]))).is_err());
    }
}
