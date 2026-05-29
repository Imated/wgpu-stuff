use crate::rendering::SURFACE_FORMAT;
use crate::rendering::renderer::{Renderer, Vertex};
use std::collections::HashMap;
use std::{fs, io};
use thiserror::Error;
use wgpu::{
    BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BlendState, PipelineLayout,
    RenderPipeline, ShaderModule,
};

#[derive(Eq, Hash, PartialEq)]
pub struct BindGroupLayoutEntryId(pub &'static str);
#[derive(Eq, Hash, PartialEq)]
pub struct MaterialId(pub &'static str);
#[derive(Eq, Hash, PartialEq)]
pub struct ShaderPath(pub &'static str);

#[derive(Error, Debug)]
pub enum ShaderError {
    #[error("Failed to find bind group layout entry!")]
    BindGroupLayoutNonExistent,
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),
}

pub enum ShaderType {
    Opaque,
    Transparent,
}

pub struct MaterialLibrary {
    shaders: HashMap<ShaderPath, ShaderModule>,
    bind_group_layouts: HashMap<BindGroupLayoutEntryId, BindGroupLayoutEntry>,
    materials: HashMap<MaterialId, RenderPipeline>,
    pipeline_layout: Option<PipelineLayout>,
}

impl MaterialLibrary {
    pub fn new() -> Self {
        Self {
            shaders: HashMap::new(),
            bind_group_layouts: HashMap::new(),
            materials: HashMap::new(),
            pipeline_layout: None,
        }
    }

    pub fn get(&self, id: &MaterialId) -> Option<&RenderPipeline> {
        self.materials.get(id)
    }

    // Store the bind group layout entry.
    // **MUST** be called **BEFORE** any 'load' calls.
    pub fn add_bind_group_layout(
        &mut self,
        id: BindGroupLayoutEntryId,
        entry: BindGroupLayoutEntry,
    ) {
        self.bind_group_layouts.insert(id, entry);
    }

    // Loads a shader from a path and constructs a bind group layout internally from the given array of bind group layout entry id's.
    pub fn load(
        &mut self,
        renderer: &Renderer,
        material_id: MaterialId,
        path: ShaderPath,
        layout_entries: &[BindGroupLayoutEntryId],
        shader_type: ShaderType,
    ) -> Result<(), ShaderError> {
        let module = &self.load_shader_module(path, renderer)?.clone(); // wgpu types cheap to clone, they use arc internally
        let layout = self.construct_bind_group_layout(layout_entries, renderer)?.clone();
        let render_pipeline = self.create_pipeline(module, layout, shader_type, renderer)?;
        self.materials.insert(material_id, render_pipeline);
        Ok(())
    }

    fn load_shader_module(&mut self, path: ShaderPath, renderer: &Renderer) -> Result<&ShaderModule, ShaderError> {
        let contents = fs::read_to_string(&path.0)?;
        let shader =
            renderer
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(&path.0),
                source: wgpu::ShaderSource::Wgsl(contents.into()),
            });

        Ok(self.shaders.entry(path).or_insert(shader))
    }

    fn construct_bind_group_layout(
        &self,
        layout_entries: &[BindGroupLayoutEntryId],
        renderer: &Renderer,
    ) -> Result<BindGroupLayout, ShaderError> {
        let layout_entries: Vec<_> = layout_entries
            .iter()
            .map(|id| {
                self.bind_group_layouts
                    .get(id)
                    .copied()
                    .ok_or(ShaderError::BindGroupLayoutNonExistent)
            })
            .collect::<Result<Vec<_>, ShaderError>>()?;

        Ok(renderer
            .device
            .create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &layout_entries,
            }))
    }

    fn create_pipeline(
        &mut self,
        module: &ShaderModule,
        bind_group_layout: BindGroupLayout,
        shader_type: ShaderType,
        renderer: &Renderer,
    ) -> Result<RenderPipeline, ShaderError> {
        if self.pipeline_layout.is_none() {
            self.pipeline_layout = Some(renderer.device.create_pipeline_layout(
                &wgpu::PipelineLayoutDescriptor {
                    label: Some("Render Pipeline Layout"),
                    bind_group_layouts: &[Some(&bind_group_layout)],
                    immediate_size: 0,
                },
            ));
        };

        let blend_state = match shader_type {
            ShaderType::Opaque => BlendState::REPLACE,
            ShaderType::Transparent => BlendState::ALPHA_BLENDING,
        };

        Ok(renderer
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Render Pipeline"),
                layout: self.pipeline_layout.as_ref(),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some("vs_main"),
                    buffers: &[Vertex::desc()],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: SURFACE_FORMAT,
                        blend: Some(blend_state),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    polygon_mode: wgpu::PolygonMode::Fill,
                    unclipped_depth: false,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: 1,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            }))
    }
}
