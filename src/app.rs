use std::sync::Arc;
use vello::peniko;
use vello::util::{RenderContext, RenderSurface};
use vello::{Renderer, RendererOptions, Scene};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::Window;

use crate::window::{create_render_surface, create_window, present_texture};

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

impl App {
    pub fn run(&mut self) {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = create_window(event_loop, 800.0, 600.0);
        window.request_redraw();

        let surface = create_render_surface(&mut self.context, window.clone());
        let device_handle = &self.context.devices[surface.dev_id];
        let renderer = Renderer::new(&device_handle.device, RendererOptions::default()).unwrap();

        self.window = Some(window);
        self.surface = Some(surface);
        self.renderer = Some(renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let window = self.window.as_ref().unwrap().clone();
                let surface = self.surface.as_mut().unwrap();
                let renderer = self.renderer.as_mut().unwrap();
                let device_handle = &self.context.devices[surface.dev_id];

                let params = vello::RenderParams {
                    base_color: peniko::Color::from_rgb8(255, 0, 0),
                    width: surface.config.width,
                    height: surface.config.height,
                    antialiasing_method: vello::AaConfig::Area,
                };

                renderer
                    .render_to_texture(
                        &device_handle.device,
                        &device_handle.queue,
                        &self.scene,
                        &surface.target_view,
                        &params,
                    )
                    .unwrap();

                present_texture(&mut self.context, surface, &window);
            }
            _ => (),
        }
    }
}
