use std::sync::Arc;

use vello::peniko;
use vello::wgpu;

use vello::util::{RenderContext, RenderSurface};
use vello::{Renderer, RendererOptions, Scene};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::Window;

mod components;
mod tokens;

pub struct App {
    pub window: Option<Arc<Window>>,
    pub context: RenderContext,
    pub renderer: Option<Renderer>,
    pub surface: Option<RenderSurface<'static>>,
    pub scene: Scene,
}

impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            context: RenderContext::new(),
            renderer: None,
            surface: None,
            scene: Scene::new(),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0));

        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        window.request_redraw();

        let size = window.inner_size();
        let surface = pollster::block_on(self.context.create_surface(
            window.clone(),
            size.width,
            size.height,
            vello::wgpu::PresentMode::AutoVsync,
        ))
        .unwrap();

        let device_handle = &self.context.devices[surface.dev_id];
        let renderer =
            Renderer::new(&device_handle.device, RendererOptions::default()).expect("todo!");

        self.window = Some(window);
        self.surface = Some(surface);
        self.renderer = Some(renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                let window = self.window.as_ref().unwrap();
                let surface = self.surface.as_mut().unwrap();
                let renderer = self.renderer.as_mut().unwrap();
                let device_handle = &self.context.devices[surface.dev_id];

                let scene = &self.scene;
                let device = &device_handle.device;
                let queue = &device_handle.queue;
                let texture = &surface.target_view;

                let params = vello::RenderParams {
                    base_color: peniko::Color::from_rgb8(255, 0, 0),
                    width: surface.config.width,
                    height: surface.config.height,
                    antialiasing_method: vello::AaConfig::Area, // reconsider choices
                };

                renderer
                    .render_to_texture(device, queue, scene, texture, &params)
                    .expect("todo!");

                let surface_texture = match surface.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(texture) => texture,
                    _ => {
                        self.context.configure_surface(surface);
                        window.request_redraw();
                        return;
                    }
                };

                let screen_view = surface_texture
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());

                let mut encoder =
                    device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

                surface
                    .blitter
                    .copy(device, &mut encoder, texture, &screen_view);

                queue.submit([encoder.finish()]);
                queue.present(surface_texture);

                device.poll(wgpu::PollType::Poll).expect("todo!");
            }
            _ => (),
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::default();
    event_loop.run_app(&mut app).expect("todo!");
}
