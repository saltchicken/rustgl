use std::ffi::CString;
use std::ptr;

/// A struct to safely manage an OpenGL shader program.
pub struct VertexFragmentProgram {
    id: u32,
}

impl VertexFragmentProgram {
    /// Creates a new shader program from vertex and fragment shader source code.
    pub fn new(vertex_source: &str, fragment_source: &str) -> Result<Self, String> {
        let vertex_shader = compile_shader(vertex_source, gl::VERTEX_SHADER)?;
        let fragment_shader = compile_shader(fragment_source, gl::FRAGMENT_SHADER)?;

        let id = unsafe { gl::CreateProgram() };
        unsafe {
            gl::AttachShader(id, vertex_shader);
            gl::AttachShader(id, fragment_shader);
            gl::LinkProgram(id);
        }

        // Check for linking errors
        let mut success = gl::FALSE as i32;
        unsafe {
            gl::GetProgramiv(id, gl::LINK_STATUS, &mut success);
        }

        if success != gl::TRUE as i32 {
            let mut len = 0;
            unsafe { gl::GetProgramiv(id, gl::INFO_LOG_LENGTH, &mut len) };
            let error = create_whitespace_cstring_with_len(len as usize);
            unsafe {
                gl::GetProgramInfoLog(id, len, ptr::null_mut(), error.as_ptr() as *mut i8);
            }
            return Err(error.to_string_lossy().into_owned());
        }

        // The individual shaders are no longer needed after linking
        unsafe {
            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);
        }

        Ok(VertexFragmentProgram { id })
    }

    /// Activates the shader program for rendering.
    pub fn use_program(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }
}

/// The Drop trait automatically cleans up the OpenGL program when the ShaderProgram struct goes out of scope.
impl Drop for VertexFragmentProgram {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.id);
        }
    }
}

/// A helper function to compile a single shader.
fn compile_shader(source: &str, kind: gl::types::GLenum) -> Result<u32, String> {
    let id = unsafe { gl::CreateShader(kind) };
    let c_str_source = CString::new(source.as_bytes()).unwrap();
    unsafe {
        gl::ShaderSource(id, 1, &c_str_source.as_ptr(), ptr::null());
        gl::CompileShader(id);
    }

    // Check for compilation errors
    let mut success = gl::FALSE as i32;
    unsafe {
        gl::GetShaderiv(id, gl::COMPILE_STATUS, &mut success);
    }

    if success != gl::TRUE as i32 {
        let mut len = 0;
        unsafe { gl::GetShaderiv(id, gl::INFO_LOG_LENGTH, &mut len) };
        let error = create_whitespace_cstring_with_len(len as usize);
        unsafe {
            gl::GetShaderInfoLog(id, len, ptr::null_mut(), error.as_ptr() as *mut i8);
        }
        return Err(error.to_string_lossy().into_owned());
    }

    Ok(id)
}

/// Helper function to create a CString for reading OpenGL info logs.
fn create_whitespace_cstring_with_len(len: usize) -> CString {
    let mut buffer: Vec<u8> = Vec::with_capacity(len + 1);
    buffer.extend([b' '].iter().cycle().take(len));
    unsafe { CString::from_vec_unchecked(buffer) }
}
