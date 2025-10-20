extern crate gl;
extern crate glfw;
// ‼️ Import the new shader module. This connects src/shader.rs to your main file.
mod shader;

use glfw::{Action, Context, Key};
use std::os::raw::c_void;
use std::ptr;

use shader::VertexFragmentProgram;

// ‼️ The shader sources remain here for now. A good next step would be to load them from files!
const VERTEX_SHADER_SOURCE: &str = r#"
    #version 330 core
    layout (location = 0) in vec3 aPos;
    void main() {
        gl_Position = vec4(aPos.x, aPos.y, aPos.z, 1.0);
    }
"#;
const FRAGMENT_SHADER_SOURCE: &str = r#"
    #version 330 core
    out vec4 FragColor;
    void main() {
        FragColor = vec4(1.0, 0.5, 0.2, 1.0); // An orange color
    }
"#;

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));
    glfw.window_hint(glfw::WindowHint::OpenGlForwardCompat(true));

    let (mut window, events) = glfw
        .create_window(800, 600, "Hello, Refactored!", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window.");

    window.make_current();
    window.set_key_polling(true);

    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map(|f| f as *const _)
            .unwrap_or(std::ptr::null())
    });

    // ‼️ Create the shader program using our new, clean interface.
    // The complex compilation and linking logic is now neatly encapsulated.
    let shader_program =
        VertexFragmentProgram::new(VERTEX_SHADER_SOURCE, FRAGMENT_SHADER_SOURCE).unwrap();

    // The vertex data and buffer setup remain the same for now.
    // This part could be your next refactoring target!
    let vertices: [f32; 9] = [
        -0.5, -0.5, 0.0, // Vertex 1 (bottom-left)
        0.5, -0.5, 0.0, // Vertex 2 (bottom-right)
        0.0, 0.5, 0.0, // Vertex 3 (top-center)
    ];
    let mut vao: u32 = 0;
    let mut vbo: u32 = 0;
    unsafe {
        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);
        gl::BindVertexArray(vao);
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * std::mem::size_of::<f32>()) as isize,
            vertices.as_ptr() as *const c_void,
            gl::STATIC_DRAW,
        );
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (3 * std::mem::size_of::<f32>()) as i32,
            ptr::null(),
        );
        gl::EnableVertexAttribArray(0);
        gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        gl::BindVertexArray(0);
    }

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

            // ‼️ Use our shader program with a simple method call.
            shader_program.use_program();
            gl::BindVertexArray(vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        }

        window.swap_buffers();
    }

    // ‼️ Notice we no longer need to call gl::DeleteProgram!
    // The `Drop` implementation in `shader.rs` handles this automatically
    // when `shader_program` goes out of scope at the end of `main`.
    unsafe {
        gl::DeleteVertexArrays(1, &vao);
        gl::DeleteBuffers(1, &vbo);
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
