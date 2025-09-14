//! Safe(ish) high-level wrappers built on a tiny C shim around the C++ API.
//!
//! These wrappers avoid exposing C++ types like `std::vector` or SDK classes directly.
//! They copy data into owned Rust `Vec`s and return `Result<...>`.

#[allow(non_camel_case_types)]
#[repr(C)]
struct dgfbaker_output_c {
    dgf_blocks: *mut u8,
    dgf_blocks_len: usize,
    triangle_remap: *mut TriangleRemapInfo,
    triangle_remap_len: usize,
    block_omm_indices: *mut i32,
    block_omm_indices_len: usize,
    vertex_table: *mut u32,
    vertex_table_len: usize,
    cluster_table: *mut u32,
    cluster_table_len: usize,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Debug)]
pub struct TriangleRemapInfo {
    pub InputPrimIndex: u32, // For each output triangle, which input triangle was it?
    pub IndexRotation: [u8; 3], // For each vertex of this triangle, which input vertex was it (0,1, or 2)
}

#[repr(C)]
#[derive(Debug)]
pub struct TrinagleAttributes {
    geom_id: u32,
    omm_index: i32,
}

#[allow(non_camel_case_types)]
#[repr(C)]
struct dgfbaker_decoded_c {
    vertices: *mut f32,
    vertices_len: usize,
    indices: *mut u32,
    indices_len: usize,
    attirbutes: *mut TrinagleAttributes,
    attributes_len: usize,
    quant_factors: *mut i8,
    quant_factors_len: usize,
    prim_ids: *mut u32,
    prim_ids_len: usize,
}

unsafe extern "C" {
    fn dgfbaker_bake_default(
        vertices: *const f32,
        num_vertices: usize,
        indices: *const u32,
        num_tris: usize,
        out: *mut dgfbaker_output_c,
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_decode_blocks(
        input: *const dgfbaker_output_c,
        out: *mut dgfbaker_decoded_c,
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_validate_default(
        bo: *const dgfbaker_output_c,
        vertices: *const f32,
        num_vertices: usize,
        indices: *const u32,
        num_tris: usize,
        is_valid: *mut ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_output_free(out: *mut dgfbaker_output_c);
    fn dgfbaker_decoded_free(out: *mut dgfbaker_decoded_c);
}

#[derive(Debug)]
pub struct BakeOutput {
    pub dgf_blocks: Vec<u8>,
    pub triangle_remap: Vec<TriangleRemapInfo>,
    pub block_omm_indices: Vec<i32>,
    pub vertex_table: Vec<u32>,
    pub cluster_table: Vec<u32>,
}

impl BakeOutput {
    fn to_c(&self) -> dgfbaker_output_c {
        dgfbaker_output_c {
            dgf_blocks: self.dgf_blocks.as_ptr() as *mut u8,
            dgf_blocks_len: self.dgf_blocks.len(),
            triangle_remap: if self.triangle_remap.is_empty() {
                std::ptr::null_mut()
            } else {
                self.triangle_remap.as_ptr() as *mut TriangleRemapInfo
            },
            triangle_remap_len: self.triangle_remap.len(),
            block_omm_indices: if self.block_omm_indices.is_empty() {
                std::ptr::null_mut()
            } else {
                self.block_omm_indices.as_ptr() as *mut i32
            },
            block_omm_indices_len: self.block_omm_indices.len(),
            vertex_table: if self.vertex_table.is_empty() {
                std::ptr::null_mut()
            } else {
                self.vertex_table.as_ptr() as *mut u32
            },
            vertex_table_len: self.vertex_table.len(),
            cluster_table: if self.cluster_table.is_empty() {
                std::ptr::null_mut()
            } else {
                self.cluster_table.as_ptr() as *mut u32
            },
            cluster_table_len: self.cluster_table.len(),
        }
    }
}

#[derive(Debug)]
pub struct DecodedMesh {
    pub vertices: Vec<f32>,                  // 3 floats per vertex
    pub indices: Vec<u32>,                   // 3 indices per triangle
    pub quant_factors: Vec<i8>,              // per-vertex factor
    pub prim_ids: Vec<u32>,                  // per-triangle
    pub attributes: Vec<TrinagleAttributes>, // per-triangle
}

#[derive(Debug)]
pub enum Error {
    Ffi(i32),
    NullInput,
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn bake_default(vertices: &[f32], indices: &[u32]) -> Result<BakeOutput> {
    println!("Remember this library is in debug");
    if vertices.is_empty() || indices.is_empty() || indices.len() % 3 != 0 {
        return Err(Error::NullInput);
    }
    let num_vertices = vertices.len() / 3;
    let num_tris = indices.len() / 3;

    let mut c_out = dgfbaker_output_c {
        dgf_blocks: std::ptr::null_mut(),
        dgf_blocks_len: 0,
        triangle_remap: std::ptr::null_mut(),
        triangle_remap_len: 0,
        block_omm_indices: std::ptr::null_mut(),
        block_omm_indices_len: 0,
        vertex_table: std::ptr::null_mut(),
        vertex_table_len: 0,
        cluster_table: std::ptr::null_mut(),
        cluster_table_len: 0,
    };

    let code = unsafe {
        dgfbaker_bake_default(
            vertices.as_ptr(),
            num_vertices,
            indices.as_ptr(),
            num_tris,
            &mut c_out,
        )
    };
    if code != 0 {
        return Err(Error::Ffi(code));
    }

    unsafe {
        let out = BakeOutput {
            dgf_blocks: Vec::from_raw_parts(
                c_out.dgf_blocks,
                c_out.dgf_blocks_len,
                c_out.dgf_blocks_len,
            ),
            triangle_remap: if c_out.triangle_remap == std::ptr::null_mut() {
                vec![]
            } else {
                Vec::from_raw_parts(
                    c_out.triangle_remap,
                    c_out.triangle_remap_len,
                    c_out.triangle_remap_len,
                )
            },
            block_omm_indices: if c_out.block_omm_indices == std::ptr::null_mut() {
                vec![]
            } else {
                Vec::from_raw_parts(
                    c_out.block_omm_indices,
                    c_out.block_omm_indices_len,
                    c_out.block_omm_indices_len,
                )
            },
            vertex_table: if c_out.vertex_table == std::ptr::null_mut() {
                vec![]
            } else {
                Vec::from_raw_parts(
                    c_out.vertex_table,
                    c_out.vertex_table_len,
                    c_out.vertex_table_len,
                )
            },
            cluster_table: if c_out.cluster_table == std::ptr::null_mut() {
                vec![]
            } else {
                Vec::from_raw_parts(
                    c_out.cluster_table,
                    c_out.cluster_table_len,
                    c_out.cluster_table_len,
                )
            },
        };
        // Ownership transferred to Rust; don't free via C.
        Ok(out)
    }
}

pub fn decode_blocks(input: &BakeOutput) -> Result<DecodedMesh> {
    let mut c_out = dgfbaker_decoded_c {
        vertices: std::ptr::null_mut(),
        vertices_len: 0,
        indices: std::ptr::null_mut(),
        indices_len: 0,
        quant_factors: std::ptr::null_mut(),
        quant_factors_len: 0,
        prim_ids: std::ptr::null_mut(),
        prim_ids_len: 0,
        attirbutes: std::ptr::null_mut(),
        attributes_len: 0,
    };

    let code =
        unsafe { dgfbaker_decode_blocks(&input.to_c() as *const dgfbaker_output_c, &mut c_out) };
    if code != 0 {
        return Err(Error::Ffi(code));
    }

    unsafe {
        let out = DecodedMesh {
            vertices: Vec::from_raw_parts(c_out.vertices, c_out.vertices_len, c_out.vertices_len),
            indices: Vec::from_raw_parts(c_out.indices, c_out.indices_len, c_out.indices_len),
            quant_factors: Vec::from_raw_parts(
                c_out.quant_factors,
                c_out.quant_factors_len,
                c_out.quant_factors_len,
            ),
            prim_ids: Vec::from_raw_parts(c_out.prim_ids, c_out.prim_ids_len, c_out.prim_ids_len),
            attributes: Vec::from_raw_parts(
                c_out.attirbutes,
                c_out.attributes_len,
                c_out.attributes_len,
            ),
        };
        Ok(out)
    }
}

pub fn validate_default(bo: &BakeOutput, vertices: &[f32], indices: &[u32]) -> Result<bool> {
    if vertices.is_empty() || indices.is_empty() || bo.dgf_blocks.is_empty() {
        return Err(Error::NullInput);
    }

    let mut valid: i32 = 0;
    println!("{:?}", bo.triangle_remap);
    let code = unsafe {
        dgfbaker_validate_default(
            &bo.to_c() as *const dgfbaker_output_c,
            vertices.as_ptr(),
            vertices.len(),
            indices.as_ptr(),
            indices.len(),
            &mut valid as *mut i32,
        )
    };
    if code != 0 {
        return Err(Error::Ffi(code));
    }
    Ok(valid != 0)
}
