use crate::rendering::render_target::RenderTarget;
use crate::rendering::window::Window;
use log::error;
use std::process::abort;
use std::{io, mem};
use thiserror::Error;
use wgpu::util::DeviceExt;
use wgpu::{Adapter, CommandEncoder, Device, DeviceDescriptor, ExperimentalFeatures, Features, Instance, Limits, MemoryHints, PowerPreference, Queue, RenderPipeline, RequestAdapterError, RequestAdapterOptions, RequestDeviceError, Trace};

#[derive(Error, Debug)]
pub enum CreateRendererError {
    #[error("RequestAdapterError: {0}")]
    AdapterError(#[from] RequestAdapterError),
    #[error("RequestDeviceError: {0}")]
    DeviceError(#[from] RequestDeviceError),
}

pub struct Renderer {
    pub(super) device: Device,
    pub(super) adapter: Adapter,
    pub(super) queue: Queue,
    pub(super) vertex_buffer: wgpu::Buffer,
    pub(super) index_buffer: wgpu::Buffer,
    pub(super) num_indices: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

const VERTICES: &[Vertex] = &[
    // Front face (red)
    Vertex { position: [-0.5, -0.5,  0.5], color: [1.0, 0.0, 0.0] },
    Vertex { position: [0.5, -0.5,  0.5], color: [1.0, 0.0, 0.0] },
    Vertex { position: [0.5, 0.5, 0.5], color: [1.0, 0.0, 0.0] },
    Vertex { position: [-0.5, 0.5, 0.5], color: [1.0, 0.0, 0.0] },

    // Back face (green)
    Vertex { position: [0.5, -0.5, -0.5], color: [0.0, 1.0, 0.0] },
    Vertex { position: [-0.5, -0.5, -0.5], color: [0.0, 1.0, 0.0] },
    Vertex { position: [-0.5, 0.5, -0.5], color: [0.0, 1.0, 0.0] },
    Vertex { position: [0.5, 0.5, -0.5], color: [0.0, 1.0, 0.0] },

    // Left face (blue)
    Vertex { position: [-0.5, -0.5, -0.5], color: [0.0, 0.0, 1.0] },
    Vertex { position: [-0.5, -0.5, 0.5], color: [0.0, 0.0, 1.0] },
    Vertex { position: [-0.5, 0.5, 0.5], color: [0.0, 0.0, 1.0] },
    Vertex { position: [-0.5,  0.5, -0.5], color: [0.0, 0.0, 1.0] },

    // Right face (yellow)
    Vertex { position: [0.5, -0.5, 0.5], color: [1.0, 1.0, 0.0] },
    Vertex { position: [0.5, -0.5, -0.5], color: [1.0, 1.0, 0.0] },
    Vertex { position: [0.5, 0.5, -0.5], color: [1.0, 1.0, 0.0] },
    Vertex { position: [0.5, 0.5, 0.5], color: [1.0, 1.0, 0.0] },

    // Top face (cyan)
    Vertex { position: [-0.5, 0.5, 0.5], color: [0.0, 1.0, 1.0] },
    Vertex { position: [0.5, 0.5, 0.5], color: [0.0, 1.0, 1.0] },
    Vertex { position: [0.5, 0.5, -0.5], color: [0.0, 1.0, 1.0] },
    Vertex { position: [-0.5, 0.5, -0.5], color: [0.0, 1.0, 1.0] },

    // Bottom face (magenta)
    Vertex { position: [-0.5, -0.5, -0.5], color: [1.0, 0.0, 1.0] },
    Vertex { position: [0.5, -0.5, -0.5], color: [1.0, 0.0, 1.0] },
    Vertex { position: [0.5, -0.5, 0.5], color: [1.0, 0.0, 1.0] },
    Vertex { position: [-0.5, -0.5, 0.5], color: [1.0, 0.0, 1.0] },
];

const INDICES: &[u16] = &[
    0, 1, 2, 0, 2, 3,  // front
    4, 5, 6, 4, 6, 7,  // back
    8, 9, 10, 8, 10, 11, // left
    12, 13, 14, 12, 14, 15, // right
    16, 17, 18, 16, 18, 19, // top
    20, 21, 22, 20, 22, 23, // bottom
];

impl Renderer {
    pub async fn new(
        instance: &Instance,
        window: &mut Window,
    ) -> Result<Self, CreateRendererError> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&window.surface),
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::empty(),
                required_limits: Limits::defaults(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: MemoryHints::MemoryUsage,
                trace: Trace::Off,
            })
            .await?;

        window.configure_internal(&adapter, &device);

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });
        let num_indices = INDICES.len() as u32;

        Ok(Self {
            device,
            adapter,
            queue,
            vertex_buffer,
            index_buffer,
            num_indices,
        })
    }

    pub fn start_frame(&self) -> CommandEncoder {
        self.device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            })
    }

    pub fn end_frame(&self, render_target: RenderTarget, encoder: CommandEncoder) {
        self.queue.submit(std::iter::once(encoder.finish()));
        render_target.present();
    }

    pub fn clear_screen(&mut self, render_target: &RenderTarget, encoder: &mut CommandEncoder) {
        let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &render_target.view(),
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.3,
                        g: 0.9,
                        b: 0.1,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
    }

    pub fn render_triangle(&mut self, render_target: &RenderTarget, encoder: &mut CommandEncoder, render_pipeline: &RenderPipeline) {
        let mut _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &render_target.view(),
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        _render_pass.set_pipeline(render_pipeline);
        _render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        _render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        _render_pass.draw_indexed(0..self.num_indices, 0, 0..1);
    }
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}
