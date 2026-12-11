//! Read a label inside a region already verified by the caller. Diagnostic only.
//! The region is the text band of this screenshot, not a fixed game coordinate.
use gorustocr::{Bgra, GoRustOcr, OcrResult, Tier};
use std::{fs::File, io::Read, path::Path};

const MAX_SIDE: u32 = 4096;

fn frame_size(width: u32, height: u32) -> OcrResult<(u32, usize)> {
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err("width and height must be in 1..=4096".into());
    }
    let stride = width * 4;
    Ok((stride, (stride * height) as usize))
}

fn validate_band(band: [u32; 4], width: u32, height: u32) -> OcrResult<[f32; 4]> {
    let [x0, y0, x1, y1] = band;
    if x0 >= x1 || y0 >= y1 || x1 > width || y1 > height {
        return Err("label band must be nonempty and lie within this frame".into());
    }
    Ok(band.map(|coord| coord as f32))
}

fn read_frame(path: &Path, expected: usize) -> OcrResult<Vec<u8>> {
    let file = File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() != expected as u64 {
        return Err("expected one packed BGRA frame with no stride padding".into());
    }
    let mut bytes = Vec::with_capacity(expected);
    file.take(expected as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() != expected {
        return Err("frame size changed while reading".into());
    }
    Ok(bytes)
}

fn main() -> OcrResult<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 9 {
        return Err("usage: popup_label_probe <ort-lib> <models-dir> <frame.bgra> <w> <h> <x0> <y0> <x1> <y1>".into());
    }
    let (w, h) = (args[3].parse()?, args[4].parse()?);
    let (stride, bytes) = frame_size(w, h)?;
    let band = validate_band(
        [args[5].parse()?, args[6].parse()?, args[7].parse()?, args[8].parse()?],
        w,
        h,
    )?;
    let data = read_frame(Path::new(&args[2]), bytes)?;
    let mut engine = GoRustOcr::open(Path::new(&args[0]), Path::new(&args[1]), Tier::Tiny, 4)?;
    match engine.recognize_line(&Bgra { data: &data, w, h, stride }, band)? {
        Some(word) if word.score.is_finite() && !word.text.trim().is_empty() => {
            println!("candidate_text={:?}\tocr_score={:.3}", word.text, word.score);
        }
        _ => println!("no_candidate_text"),
    }
    // Never infer button count, focus or an input action from this result.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_does_not_silently_clip_or_reorder_input() {
        assert_eq!(validate_band([12, 21, 44, 45], 100, 80).unwrap(), [12., 21., 44., 45.]);
        assert!(validate_band([12, 21, 101, 45], 100, 80).is_err());
        assert!(validate_band([12, 21, 12, 45], 100, 80).is_err());
        assert!(validate_band([44, 21, 12, 45], 100, 80).is_err());
    }

    #[test]
    fn packed_frame_size_is_bounded() {
        assert_eq!(frame_size(1280, 720).unwrap(), (5120, 1280 * 720 * 4));
        assert!(frame_size(0, 720).is_err());
        assert!(frame_size(u32::MAX, 720).is_err());
    }
}
