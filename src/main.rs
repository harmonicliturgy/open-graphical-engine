use winit::{
    event::{Event, WindowEvent},
    event_loop::EventLoop,
    window::WindowBuilder,
};

fn main() {
    let event_loop = EventLoop::new().unwrap();

    let window = WindowBuilder::new()
        .with_title("Open Graphical Engine")
        .with_inner_size(winint::dpi::LogicalSize::new(800, 600))
        .build(&event_loop)
        .unwrap;

    let entry = unsafe { Entry::load().unwrap };

    let app_info = vkApplicationInfo {
        api_version: vk::make_api_version(0,1,3,0),
        ..Default::default()

    }

    let extension_names = ash_window::enumerate_required_extensions(

        
    )
}

