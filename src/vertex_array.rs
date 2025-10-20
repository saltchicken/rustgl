// ‼️ New module to handle Vertex Array Object (VAO) and Vertex Buffer Object (VBO) logic.
use std::os::raw::c_void;
use std::ptr;

/// A struct to safely manage an OpenGL Vertex Array Object and its associated buffers.
pub struct VertexArray {
    vao_id: u32,
    vbo_id: u32,
}

impl VertexArray {
    /// Creates a new VertexArray, VBO, and configures vertex attributes.
    pub fn new(vertices: &[f32]) -> Self {
        let mut vao: u32 = 0;
        let mut vbo: u32 = 0;

        unsafe {
            // Generate the VAO and VBO
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);

            // Bind the VAO so all subsequent VBO and attribute configurations are saved to it
            gl::BindVertexArray(vao);

            // Bind the VBO and buffer the vertex data
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );

            // Configure the vertex attribute pointer
            // This assumes a vertex layout of 3 floats per position.
            // A more advanced abstraction could make this configurable.
            gl::VertexAttribPointer(
                0,         // attribute layout location (e.g., layout(location = 0) in vertex shader)
                3,         // number of components per vertex attribute
                gl::FLOAT, // type of the components
                gl::FALSE, // whether the data should be normalized
                (3 * std::mem::size_of::<f32>()) as i32, // stride: space between consecutive vertex attributes
                ptr::null(),                             // offset of the first component
            );
            gl::EnableVertexAttribArray(0); // Enable the vertex attribute at location 0

            // Unbind the VBO and VAO to prevent accidental modification
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }

        VertexArray {
            vao_id: vao,
            vbo_id: vbo,
        }
    }

    /// Binds the Vertex Array for rendering.
    pub fn bind(&self) {
        unsafe {
            gl::BindVertexArray(self.vao_id);
        }
    }

    /// Unbinds the Vertex Array.
    #[allow(dead_code)] // ‼️ Allow dead code for now, as unbind is good practice but not strictly needed in this app's loop.
    pub fn unbind(&self) {
        unsafe {
            gl::BindVertexArray(0);
        }
    }
}

/// The Drop trait automatically cleans up the OpenGL objects when the VertexArray goes out of scope.
impl Drop for VertexArray {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao_id);
            gl::DeleteBuffers(1, &self.vbo_id);
        }
    }
}
