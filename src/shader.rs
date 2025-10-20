use std::ffi::{CStr, CString};
use std::ptr;

use std::fs;
use std::path::Path;

/// A struct to safely manage an OpenGL shader program.
pub struct VertexFragmentProgram {
    id: u32,
}

impl VertexFragmentProgram {
    pub fn from_files<P: AsRef<Path>>(vertex_path: P, fragment_path: P) -> Result<Self, String> {
        // Read the file contents into strings.
        let vertex_source = fs::read_to_string(vertex_path)
            .map_err(|e| format!("Failed to read vertex shader file: {}", e))?;
        let fragment_source = fs::read_to_string(fragment_path)
            .map_err(|e| format!("Failed to read fragment shader file: {}", e))?;

        // Call the original constructor with the source code we just read.
        Self::new(&vertex_source, &fragment_source)
    }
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
            let mut buffer: Vec<u8> = vec![0; len as usize];
            unsafe {
                gl::GetProgramInfoLog(id, len, ptr::null_mut(), buffer.as_mut_ptr() as *mut i8);
            }

            let error_message = unsafe { CStr::from_ptr(buffer.as_ptr() as *const i8) }
                .to_string_lossy()
                .into_owned();
            return Err(error_message);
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
    pub fn set_vec2(&self, name: &str, v1: f32, v2: f32) {
        let c_name = CString::new(name).unwrap();
        unsafe {
            let location = gl::GetUniformLocation(self.id, c_name.as_ptr());
            gl::Uniform2f(location, v1, v2);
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
        let mut buffer: Vec<u8> = vec![0; len as usize];

        unsafe {
            gl::GetShaderInfoLog(id, len, ptr::null_mut(), buffer.as_mut_ptr() as *mut i8);
        }

        let error_message = unsafe { CStr::from_ptr(buffer.as_ptr() as *const i8) }
            .to_string_lossy()
            .into_owned();
        return Err(error_message);
    }

    Ok(id)
}
