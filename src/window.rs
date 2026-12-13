use std::sync::Arc;
use vello::util::{RenderContext, RenderSurface};
use vello::wgpu;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

pub fn create_window(
    event_loop: &ActiveEventLoop,
    width: f64,
    height: f64,
) -> Result<Arc<Window>, winit::error::OsError> {
    let attributes =
        Window::default_attributes().with_inner_size(winit::dpi::LogicalSize::new(width, height));
    let window = event_loop.create_window(attributes)?;
    Ok(Arc::new(window))
}

pub fn create_render_surface(
    context: &mut RenderContext,
    window: Arc<Window>,
) -> Result<RenderSurface<'static>, vello::Error> {
    let size = window.inner_size();
    pollster::block_on(context.create_surface(
        window,
        size.width,
        size.height,
        wgpu::PresentMode::AutoVsync,
    ))
}

pub fn resize_surface(
    context: &mut RenderContext,
    surface: &mut RenderSurface<'static>,
    width: u32,
    height: u32,
) {
    if width == 0 || height == 0 {
        return;
    }

    let device = &context.devices[surface.dev_id].device;
    let target_format = surface.target_texture.format();

    let target_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: target_format,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });

    surface.target_view = target_texture.create_view(&wgpu::TextureViewDescriptor::default());
    surface.target_texture = target_texture;
    surface.config.width = width;
    surface.config.height = height;

    context.configure_surface(surface);
}

pub fn present_texture(
    context: &mut RenderContext,
    surface: &mut RenderSurface<'static>,
    window: &Window,
) {
    let device_handle = &context.devices[surface.dev_id];
    let device = &device_handle.device;
    let queue = &device_handle.queue;

    let surface_texture = match surface.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(texture) => texture,
        _ => {
            context.configure_surface(surface);
            window.request_redraw();
            return;
        }
    };

    let screen_view = surface_texture
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    surface
        .blitter
        .copy(device, &mut encoder, &surface.target_view, &screen_view);

    queue.submit([encoder.finish()]);
    queue.present(surface_texture);
    device.poll(wgpu::PollType::Poll).unwrap();
}
