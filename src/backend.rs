//! Local adapter for the OCR-specific ONNX Runtime provider setup.
use ort::{environment::Environment, session::{Session, builder::SessionBuilder}};
use std::error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Cpu,
    DirectML { device: Option<i32> },
    Cuda,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ep { Cpu, Dml, Cuda }
impl Backend {
    pub(crate) fn ep(self) -> Ep { match self { Self::Cpu => Ep::Cpu, Self::DirectML { .. } => Ep::Dml, Self::Cuda => Ep::Cuda } }
    pub(crate) fn device(self) -> Option<i32> { match self { Self::DirectML { device } => device, _ => None } }
}
pub(crate) fn provider_builder(env: &Environment, ep: Ep, threads: usize, device: Option<i32>) -> Result<SessionBuilder, Box<dyn Error>> {
    let b = Session::builder(env)?.with_intra_threads(threads.max(1))?;
    match ep {
        Ep::Cpu => Ok(b.with_intra_op_spinning(false)?),
        Ep::Dml => {
            #[cfg(feature = "directml")] {
                let mut dml = ort::ep::DirectML::default();
                if let Some(device) = device { dml = dml.with_device_id(device); }
                Ok(b.with_parallel_execution(false)?.with_memory_pattern(false)?
                    .with_execution_providers([dml.build().error_on_failure()])?)
            }
            #[cfg(not(feature = "directml"))] { let _ = (b, device); Err("GoRustOcr was built without the directml feature".into()) }
        }
        Ep::Cuda => {
            #[cfg(feature = "cuda")] {
                Ok(b.with_execution_providers([ort::ep::CUDA::default().build().error_on_failure()])?)
            }
            #[cfg(not(feature = "cuda"))] { let _ = b; Err("GoRustOcr was built without the cuda feature".into()) }
        }
    }
}
