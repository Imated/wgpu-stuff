use wgpu::TextureFormat;

pub const SURFACE_FORMAT: TextureFormat = TextureFormat::Bgra8UnormSrgb;

pub mod render_target;
pub mod renderer;
pub mod shader_library;
pub mod window;
