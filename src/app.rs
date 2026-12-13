use std::sync::Arc;
use taffy::{NodeId, TaffyTree};
use vello::peniko;
use vello::util::{RenderContext, RenderSurface};
use vello::{Renderer, RendererOptions, Scene};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::Window;

use crate::components::Widget;
use crate::window::{create_render_surface, create_window, present_texture, resize_surface};

pub struct App {
    window: Option<Arc<Window>>,
    context: RenderContext,
    renderer: Option<Renderer>,
    surface: Option<RenderSurface<'static>>,
    scene: Scene,
    root: Option<Box<dyn Widget>>,
    taffy: TaffyTree<()>,
    root_node: Option<NodeId>,
    width: f64,
    height: f64,
    background_color: peniko::Color,
}

impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            context: RenderContext::new(),
            renderer: None,
            surface: None,
            scene: Scene::new(),
            root: None,
            taffy: TaffyTree::new(),
            root_node: None,
            width: 800.0,
            height: 600.0,
            background_color: peniko::Color::from_rgb8(255, 255, 255),
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_root<W: Widget + 'static>(mut self, widget: W) -> Self {
        self.root = Some(Box::new(widget));
        self
    }

    pub fn with_size(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn with_background(mut self, color: peniko::Color) -> Self {
        self.background_color = color;
        self
    }

    pub fn run(&mut self) -> Result<(), winit::error::EventLoopError> {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();

        Ok(())
    }

    fn update_layout(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        let (Some(root), Some(node)) = (self.root.as_ref(), self.root_node) else {
            return;
        };

        self.taffy
            .compute_layout(
                node,
                taffy::Size {
                    width: taffy::AvailableSpace::Definite(width as f32),
                    height: taffy::AvailableSpace::Definite(height as f32),
                },
            )
            .unwrap();

        self.scene.reset();
        root.draw(&mut self.scene, &self.taffy, node).unwrap();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = create_window(event_loop, self.width, self.height).unwrap();
        let surface = create_render_surface(&mut self.context, window.clone()).unwrap();
        let device_handle = &self.context.devices[surface.dev_id];
        let renderer = Renderer::new(&device_handle.device, RendererOptions::default()).unwrap();

        let size = window.inner_size();

        self.window = Some(window.clone());
        self.surface = Some(surface);
        self.renderer = Some(renderer);

        if self.root_node.is_none() {
            if let Some(root) = self.root.as_ref() {
                let node = root.build(&mut self.taffy).unwrap();
                self.root_node = Some(node);
            }
        }

        self.update_layout(size.width, size.height);
        window.request_redraw();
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
                let (Some(window), Some(surface), Some(renderer)) = (
                    self.window.as_ref().cloned(),
                    self.surface.as_mut(),
                    self.renderer.as_mut(),
                ) else {
                    return;
                };

                let device_handle = &self.context.devices[surface.dev_id];
                let params = vello::RenderParams {
                    base_color: self.background_color,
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
            WindowEvent::Resized(new_size) if new_size.width > 0 && new_size.height > 0 => {
                if let Some(surface) = self.surface.as_mut() {
                    resize_surface(&mut self.context, surface, new_size.width, new_size.height);
                }
                self.update_layout(new_size.width, new_size.height);
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            _ => (),
        }
    }
}
