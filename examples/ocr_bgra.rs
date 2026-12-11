use gorustocr::{Bgra, GoRustOcr, OcrResult, Tier};
use std::{fs, path::Path};
fn main() -> OcrResult<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 6 {
        return Err("usage: ocr_bgra <ort-library> <models-dir> <tiny|small> <frame.bgra> <width> <height>".into());
    }
    let tier = match args[2].as_str() {
        "tiny" => Tier::Tiny,
        "small" => Tier::Small,
        _ => return Err("tier must be tiny or small".into()),
    };
    let (w, h): (u32, u32) = (args[4].parse()?, args[5].parse()?);
    let stride = w.checked_mul(4).ok_or("invalid width")?;
    let data = fs::read(&args[3])?;
    let mut ocr = GoRustOcr::open(Path::new(&args[0]), Path::new(&args[1]), tier, 4)?;
    for word in ocr.recognize(&Bgra { data: &data, w, h, stride })? {
        println!("{:.3}\t{}", word.score, word.text);
    }
    Ok(())
}
