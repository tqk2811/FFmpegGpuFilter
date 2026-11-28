//! gpufx: load effect packages (zip with `manifest.json` + WGSL compute shaders) at runtime
//! and run them on any GPU wgpu supports. This crate is the engine behind the FFmpeg
//! `gpufx` filter; the C ABI lives in `gpufx-ffi`.

mod convert;
#[cfg(windows)]
pub mod d3d12;
#[cfg(windows)]
mod dxil;
/// The expression parser lives in its own crate so CPU-only users (the editor) need no GPU stack.
pub use gpufx_expr as expr;
pub mod frame;
pub mod graph;
pub mod hdr;
mod lru;
pub mod manifest;
mod mips;
pub mod nn;
pub mod package;
pub mod params;
mod pool;
mod profile;
pub mod requires;
pub mod runtime;
mod shader_cache;
mod stage;
mod texture;
pub mod used_for;
#[cfg(target_vendor = "apple")]
pub mod videotoolbox;
#[cfg(any(windows, all(unix, not(target_vendor = "apple"))))]
pub mod vulkan;

pub use frame::{ChromaLocation, ColorInfo, Frame, FrameMut, GpuFrame, Matrix, PixelFormat, Primaries, Range, Transfer};
pub use graph::{parse_effect_item, BypassPad, EffectGraph, InlineOptions, MemoryStats, Source};
pub use manifest::{Manifest, StreamInfo};
pub use package::Package;
pub use pool::PoolStats;
pub use runtime::{Backend, Effect, FrameInfo, GpuContext, Image, ImageMut, Program, REQUIRED_DEVICE_FEATURES};
pub use shader_cache::{precompile, ShaderCacheStats};
/// The wgpu gpufx is built on: a device for [`GpuContext::from_device`] must come from this one.
pub use wgpu;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("package: {0}")]
    Package(String),
    #[error("manifest: {0}")]
    Manifest(String),
    #[error("param: {0}")]
    Param(String),
    #[error("shader: {0}")]
    Shader(String),
    #[error("gpu: {0}")]
    Gpu(String),
    /// An input or output does not satisfy the rules of the manifest.
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("frame: {0}")]
    Frame(String),
    /// A graph description is malformed or wired wrongly (labels, pads, cycles).
    #[error("graph: {0}")]
    Graph(String),
}

impl From<expr::Error> for Error {
    fn from(e: expr::Error) -> Self {
        Error::Param(e.0)
    }
}
