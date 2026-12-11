//! Standalone, CPU-only entry point for the GoRustOcr inference core.
mod rust_ocr;

use std::{error::Error, path::Path};
pub type OcrResult<T> = Result<T, Box<dyn Error>>;
const REREAD_MAX_W: u32 = 1024;

pub struct Bgra<'a> {
    pub data: &'a [u8],
    pub w: u32,
    pub h: u32,
    pub stride: u32,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub score: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Tier {
    Tiny,
    Small,
}

pub struct GoRustOcr {
    core: rust_ocr::RustOcr,
}

impl GoRustOcr {
    /// Load a local ONNX Runtime and an exact model tier. No model downloads or tier fallback.
    pub fn open(runtime: &Path, model_root: &Path, tier: Tier, threads: usize) -> OcrResult<Self> {
        let (folder, name, side, tiny) = match tier {
            Tier::Tiny => ("v6_tiny", "tiny", 800, true),
            Tier::Small => ("v6", "small", 832, false),
        };
        let env = ort::init_from(runtime)?
            .with_name("GoRustOcr")
            .with_telemetry(false)
            .build()?;
        let base = model_root.join(folder);
        let core = rust_ocr::RustOcr::new(
            &env,
            &base.join(format!("PP-OCRv6_det_{name}.onnx")),
            &base.join(format!("PP-OCRv6_rec_{name}.onnx")),
            &base.join(format!("ppocrv6_{name}_dict.txt")),
            side,
            threads,
            tiny,
        )?;
        Ok(Self { core })
    }

    /// Detect and recognize text. Box coordinates are normalized to the input frame.
    pub fn recognize(&mut self, frame: &Bgra<'_>) -> OcrResult<Vec<Word>> {
        self.core.recognize(frame)
    }

    /// Recognize one known text region without detection. Bounds are pixel [x0, y0, x1, y1].
    pub fn recognize_line(
        &mut self,
        frame: &Bgra<'_>,
        bounds: [f32; 4],
    ) -> OcrResult<Option<Word>> {
        self.core.recognize_line(frame, bounds)
    }
}
