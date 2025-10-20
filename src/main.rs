extern crate gl;
extern crate glfw;

mod shader;
mod vertex_array;

use glfw::{Action, Context, Key};

use shader::VertexFragmentProgram;
use vertex_array::VertexArray;

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));
    glfw.window_hint(glfw::WindowHint::OpenGlForwardCompat(true));
    glfw.window_hint(glfw::WindowHint::Resizable(false));

    let (mut window, events) = glfw
        .create_window(800, 600, "RustGL", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window.");

    window.make_current();
    window.set_key_polling(true);

    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map(|f| f as *const _)
            .unwrap_or(std::ptr::null())
    });

    let shader_program =
        VertexFragmentProgram::from_files("shaders/shader.vert", "shaders/shader.frag").unwrap();

    // The vertex data and buffer setup remain the same for now.
    // This part could be your next refactoring target!
    let vertices: [f32; 18] = [
        // First triangle
        -1.0, -1.0, 0.0, // Bottom-left
        1.0, -1.0, 0.0, // Bottom-right
        1.0, 1.0, 0.0, // Top-right
        // Second triangle
        1.0, 1.0, 0.0, // Top-right
        -1.0, 1.0, 0.0, // Top-left
        -1.0, -1.0, 0.0, // Bottom-left
    ];

    let vertex_array = VertexArray::new(&vertices);

    shader_program.use_program();

    let (width, height) = window.get_size();
    shader_program.set_vec2("u_resolution", width as f32, height as f32);

    while !window.should_close() {
        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            handle_window_event(&mut window, event);
        }
        // Break if Escape was pressed to avoid `terminated by signal SIGSEGV (Address boundary error)
        if window.should_close() {
            break;
        }

        unsafe {
            gl::ClearColor(0.1, 0.1, 0.2, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        vertex_array.bind();
        unsafe {
            gl::DrawArrays(gl::TRIANGLES, 0, 6);
        }

        window.swap_buffers();
    }
}

fn handle_window_event(window: &mut glfw::Window, event: glfw::WindowEvent) {
    match event {
        glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
            window.set_should_close(true);
        }
        _ => {}
    }
}
