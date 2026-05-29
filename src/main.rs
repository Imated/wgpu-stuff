pub mod rendering;
mod util;

use crate::rendering::renderer::Renderer;
use crate::rendering::window::{Window, WindowConfiguration};
use log::{error, warn};
use std::process::abort;
use wgpu::{Instance, InstanceDescriptor};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::KeyCode::Escape;
use winit::keyboard::PhysicalKey;
use winit::window::WindowId;
use crate::rendering::shader_library::{MaterialId, MaterialLibrary, ShaderError, ShaderPath, ShaderType};

pub struct State {
    window: Window,
    renderer: Renderer,
    materials: MaterialLibrary,
}

#[derive(Default)]
pub struct App {
    state: Option<State>,
}

impl App {
    pub fn render(window: &mut Window, renderer: &mut Renderer, materials: &MaterialLibrary) {
        let Some(render_target) = window.acquire_render_target(renderer) else {
            return;
        };

        let Some(default_material) = materials.get(&MaterialId("default")) else {
            return;
        };

        let mut encoder = renderer.start_frame();
        renderer.clear_screen(&render_target, &mut encoder);
        renderer.render_triangle(&render_target, &mut encoder, default_material);
        renderer.end_frame(render_target, encoder);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle().with_env());

        let mut window = unwrap_or_abort!(
            Window::new(
                &instance,
                event_loop,
                WindowConfiguration {
                    width: 800,
                    height: 600,
                    title: "ee",
                },
            ),
            "Failed to create window"
        );

        let renderer = unwrap_or_abort!(
            pollster::block_on(Renderer::new(&instance, &mut window)),
            "Failed to create renderer"
        );

        let mut materials = MaterialLibrary::new();

        match materials.load(&renderer, MaterialId("default"), ShaderPath("src/Shaders/shader.wgsl"), &[], ShaderType::Opaque) {
            Ok(_) => {}
            Err(err) => {
                match err {
                    ShaderError::BindGroupLayoutNonExistent => warn!("Failed to find bind group layout when loading shader!"),
                    ShaderError::IoError(err) => error!("IO Error when trying to load shader: {:?}", err),
                }
            }
        }

        self.state = Some(State { window, renderer, materials })
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested
            | WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(Escape),
                        ..
                    },
                ..
            } => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                state
                    .window
                    .resize(&state.renderer, size.width, size.height);
            }
            WindowEvent::RedrawRequested => {
                App::render(&mut state.window, &mut state.renderer, &state.materials);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        state.window.request_redraw();
    }
}

fn main() -> Result<(), EventLoopError> {
    pretty_env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut app = App::default();
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app)?;

    Ok(())
}
