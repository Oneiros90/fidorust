//! A shader program with the buffer of the things it draws.

use std::marker::PhantomData;
use std::ops::Range;

use glow::{Buffer, Context, HasContext, Program, VertexArray};

const FLOAT_BYTES: i32 = size_of::<f32>() as i32;

/// Two triangles covering the square from -1 to 1.
const QUAD: [[f32; 2]; 6] = [
    [-1.0, -1.0],
    [1.0, -1.0],
    [-1.0, 1.0],
    [-1.0, 1.0],
    [1.0, -1.0],
    [1.0, 1.0],
];

/// Where the vertices come from.
enum Geometry {
    /// Each item is a corner of a triangle.
    Triangles,
    /// Each item is a [`QUAD`], whose corners are in this buffer.
    Quads(Buffer),
}

/// `T` is made of the attributes that the vertex shader reads, in order.
pub(super) struct Batch<T> {
    program: Program,
    vertex_array: VertexArray,
    items: Buffer,
    geometry: Geometry,
    /// Number of floats of each attribute of an item.
    attributes: &'static [i32],
    item: PhantomData<T>,
}

impl<T> Batch<T> {
    pub fn triangles(
        gl: &Context,
        vertex_shader: &[&str],
        fragment_shader: &[&str],
        attributes: &'static [i32],
    ) -> Result<Self, String> {
        let program = link(gl, vertex_shader, fragment_shader)?;
        Self::new(gl, program, Geometry::Triangles, attributes)
    }

    /// The vertex shader reads the corner of the quad at location 0, before the attributes.
    pub fn quads(
        gl: &Context,
        vertex_shader: &[&str],
        fragment_shader: &[&str],
        attributes: &'static [i32],
    ) -> Result<Self, String> {
        let program = link(gl, vertex_shader, fragment_shader)?;
        let corners = unsafe { gl.create_buffer()? };
        Self::new(gl, program, Geometry::Quads(corners), attributes)
    }

    fn new(
        gl: &Context,
        program: Program,
        geometry: Geometry,
        attributes: &'static [i32],
    ) -> Result<Self, String> {
        let batch = unsafe {
            Self {
                program,
                vertex_array: gl.create_vertex_array()?,
                items: gl.create_buffer()?,
                geometry,
                attributes,
                item: PhantomData,
            }
        };
        unsafe {
            gl.bind_vertex_array(Some(batch.vertex_array));
            if let Geometry::Quads(corners) = batch.geometry {
                let quad = bytemuck::cast_slice(&QUAD);
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, quad, glow::STATIC_DRAW);
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            }
            for location in batch.locations() {
                gl.enable_vertex_attrib_array(location);
                if batch.is_instanced() {
                    gl.vertex_attrib_divisor(location, 1);
                }
            }
            gl.bind_vertex_array(None);
        }
        Ok(batch)
    }

    fn is_instanced(&self) -> bool {
        matches!(self.geometry, Geometry::Quads(_))
    }

    /// Location of the first attribute of the items.
    fn first_location(&self) -> u32 {
        u32::from(self.is_instanced())
    }

    fn locations(&self) -> Range<u32> {
        let first = self.first_location();
        first..first + self.attributes.len() as u32
    }

    pub fn set(&self, gl: &Context, uniform: &str, value: &[f32]) {
        unsafe {
            gl.use_program(Some(self.program));
            let location = gl.get_uniform_location(self.program, uniform);
            let location = location.as_ref();
            match *value {
                [x] => gl.uniform_1_f32(location, x),
                [x, y] => gl.uniform_2_f32(location, x, y),
                [x, y, z] => gl.uniform_3_f32(location, x, y, z),
                [x, y, z, w] => gl.uniform_4_f32(location, x, y, z, w),
                _ => unreachable!("uniforms are vectors"),
            }
        }
    }

    /// Draw the quad once, for a program without items.
    pub fn draw_one(&self, gl: &Context) {
        unsafe {
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vertex_array));
            gl.draw_arrays(glow::TRIANGLES, 0, QUAD.len() as i32);
        }
    }

    pub fn delete(&self, gl: &Context) {
        unsafe {
            gl.delete_program(self.program);
            gl.delete_vertex_array(self.vertex_array);
            gl.delete_buffer(self.items);
            if let Geometry::Quads(corners) = self.geometry {
                gl.delete_buffer(corners);
            }
        }
    }
}

impl<T: bytemuck::Pod> Batch<T> {
    pub fn upload(&self, gl: &Context, items: &[T]) {
        if items.is_empty() {
            return;
        }
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.items));
            let bytes = bytemuck::cast_slice(items);
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::DYNAMIC_DRAW);
        }
    }

    /// Draw some of the uploaded items.
    pub fn draw(&self, gl: &Context, items: Range<usize>) {
        if items.is_empty() {
            return;
        }
        let count = items.len() as i32;
        unsafe {
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vertex_array));
            // WebGL cannot start from an instance other than the first one: move the attributes.
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.items));
            let stride = size_of::<T>() as i32;
            let mut offset = items.start as i32 * stride;
            for (location, &size) in self.locations().zip(self.attributes) {
                gl.vertex_attrib_pointer_f32(location, size, glow::FLOAT, false, stride, offset);
                offset += size * FLOAT_BYTES;
            }
            if self.is_instanced() {
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, QUAD.len() as i32, count);
            } else {
                gl.draw_arrays(glow::TRIANGLES, 0, count);
            }
        }
    }
}

/// Each shader is the concatenation of its sources.
fn link(gl: &Context, vertex: &[&str], fragment: &[&str]) -> Result<Program, String> {
    let vertex = compile(gl, glow::VERTEX_SHADER, vertex)?;
    let fragment = compile(gl, glow::FRAGMENT_SHADER, fragment)?;
    unsafe {
        let program = gl.create_program()?;
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);
        if gl.get_program_link_status(program) {
            Ok(program)
        } else {
            Err(gl.get_program_info_log(program))
        }
    }
}

fn compile(gl: &Context, kind: u32, sources: &[&str]) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, &sources.concat());
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            Ok(shader)
        } else {
            Err(gl.get_shader_info_log(shader))
        }
    }
}
