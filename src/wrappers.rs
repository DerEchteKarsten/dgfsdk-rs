//! Safe(ish) high-level wrappers built on a tiny C shim around the C++ API.
//!
//! These wrappers avoid exposing C++ types like `std::vector` or SDK classes directly.
//! They copy data into owned Rust `Vec`s and return `Result<...>`.

#[allow(non_camel_case_types)]
#[repr(C)]
struct dgfbaker_output_c {
    dgf_blocks: *mut u8,
    dgf_blocks_len: usize,
    block_omm_indices: *mut i32,
    block_omm_indices_len: usize,
    vertex_table: *mut u32,
    vertex_table_len: usize,
    cluster_table: *mut u32,
    cluster_table_len: usize,
}

#[allow(non_camel_case_types)]
#[repr(C)]
struct dgfbaker_decoded_c {
    vertices: *mut f32,
    vertices_len: usize,
    indices: *mut u32,
    indices_len: usize,
    quant_factors: *mut i8,
    quant_factors_len: usize,
    prim_ids: *mut u32,
    prim_ids_len: usize,
}

extern "C" {
    fn dgfbaker_bake_default(
        vertices: *const f32, num_vertices: usize,
        indices: *const u32, num_tris: usize,
        out: *mut dgfbaker_output_c
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_decode_blocks(
        dgf_blocks: *const u8, dgf_blocks_len: usize,
        block_omm_indices: *const i32, block_omm_indices_len: usize,
        out: *mut dgfbaker_decoded_c
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_validate_default(
        vertices: *const f32, num_vertices: usize,
        indices: *const u32, num_tris: usize,
        dgf_blocks: *const u8, dgf_blocks_len: usize,
        block_omm_indices: *const i32, block_omm_indices_len: usize,
        is_valid: *mut ::std::os::raw::c_int
    ) -> ::std::os::raw::c_int;

    fn dgfbaker_output_free(out: *mut dgfbaker_output_c);
    fn dgfbaker_decoded_free(out: *mut dgfbaker_decoded_c);
}

#[derive(Debug)]
pub struct BakeOutput {
    pub dgf_blocks: Vec<u8>,
    pub block_omm_indices: Vec<i32>,
    pub vertex_table: Vec<u32>,
    pub cluster_table: Vec<u32>,
}

#[derive(Debug)]
pub struct DecodedMesh {
    pub vertices: Vec<f32>,     // 3 floats per vertex
    pub indices: Vec<u32>,      // 3 indices per triangle
    pub quant_factors: Vec<i8>, // per-vertex factor
    pub prim_ids: Vec<u32>,     // per-triangle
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
        block_omm_indices: std::ptr::null_mut(),
        block_omm_indices_len: 0,
        vertex_table: std::ptr::null_mut(),
        vertex_table_len: 0,
        cluster_table: std::ptr::null_mut(),
        cluster_table_len: 0,
    };

    let code = unsafe {
        dgfbaker_bake_default(vertices.as_ptr(), num_vertices, indices.as_ptr(), num_tris, &mut c_out)
    };
    if code != 0 {
        return Err(Error::Ffi(code));
    }

    unsafe {
        let out = BakeOutput {
            dgf_blocks: Vec::from_raw_parts(c_out.dgf_blocks, c_out.dgf_blocks_len, c_out.dgf_blocks_len),
            block_omm_indices: if c_out.block_omm_indices == std::ptr::null_mut() {vec![]} else {Vec::from_raw_parts(c_out.block_omm_indices, c_out.block_omm_indices_len, c_out.block_omm_indices_len)},
            vertex_table: if c_out.vertex_table == std::ptr::null_mut() {vec![]} else {Vec::from_raw_parts(c_out.vertex_table, c_out.vertex_table_len, c_out.vertex_table_len)},
            cluster_table: if c_out.cluster_table == std::ptr::null_mut() {vec![]} else {Vec::from_raw_parts(c_out.cluster_table, c_out.cluster_table_len, c_out.cluster_table_len)},
        };
        // Ownership transferred to Rust; don't free via C.
        Ok(out)
    }
}

pub fn decode_blocks(dgf_blocks: &[u8], block_omm_indices: Option<&[i32]>) -> Result<DecodedMesh> {
    if dgf_blocks.is_empty() {
        return Err(Error::NullInput);
    }
    let (omm_ptr, omm_len) = match block_omm_indices {
        Some(v) if !v.is_empty() => (v.as_ptr(), v.len()),
        _ => (std::ptr::null(), 0),
    };

    let mut c_out = dgfbaker_decoded_c {
        vertices: std::ptr::null_mut(),
        vertices_len: 0,
        indices: std::ptr::null_mut(),
        indices_len: 0,
        quant_factors: std::ptr::null_mut(),
        quant_factors_len: 0,
        prim_ids: std::ptr::null_mut(),
        prim_ids_len: 0,
    };

    let code = unsafe {
        dgfbaker_decode_blocks(dgf_blocks.as_ptr(), dgf_blocks.len(), omm_ptr, omm_len, &mut c_out)
    };
    if code != 0 {
        return Err(Error::Ffi(code));
    }

    unsafe {
        let out = DecodedMesh {
            vertices: Vec::from_raw_parts(c_out.vertices, c_out.vertices_len, c_out.vertices_len),
            indices: Vec::from_raw_parts(c_out.indices, c_out.indices_len, c_out.indices_len),
            quant_factors: Vec::from_raw_parts(c_out.quant_factors, c_out.quant_factors_len, c_out.quant_factors_len),
            prim_ids: Vec::from_raw_parts(c_out.prim_ids, c_out.prim_ids_len, c_out.prim_ids_len),
        };
        Ok(out)
    }
}

pub fn validate_default(vertices: &[f32], indices: &[u32], dgf_blocks: &[u8], block_omm_indices: Option<&[i32]>) -> Result<bool> {
    if vertices.is_empty() || indices.is_empty() || dgf_blocks.is_empty() {
        return Err(Error::NullInput);
    }
    let num_vertices = vertices.len() / 3;
    let num_tris = indices.len() / 3;
    let (omm_ptr, omm_len) = match block_omm_indices {
        Some(v) if !v.is_empty() => (v.as_ptr(), v.len()),
        _ => (std::ptr::null(), 0),
    };
    let mut valid: i32 = 0;
    let code = unsafe {
        dgfbaker_validate_default(
            vertices.as_ptr(), num_vertices,
            indices.as_ptr(), num_tris,
            dgf_blocks.as_ptr(), dgf_blocks.len(),
            omm_ptr, omm_len,
            &mut valid as *mut i32
        )
    };
    if code != 0 {
        return Err(Error::Ffi(code));
    }
    Ok(valid != 0)
}
