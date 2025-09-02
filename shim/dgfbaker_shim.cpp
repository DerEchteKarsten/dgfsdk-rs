#include "dgfbaker_shim.h"
#include <vector>
#include <new>
#include <memory.h>
#include <memory.h>

// Pull in the SDK headers (vendored)
#include "DGFBaker.h"
#include "DGF.h"

using namespace DGFBaker;

extern "C" {

static void vec_move_to_c_f32(const std::vector<float>& v, float** data, size_t* len) {
    float* out = nullptr;
    if (!v.empty()) {
        out = static_cast<float*>(::operator new(v.size()));
        memcpy(out, v.data(), v.size());
    }
    *data = out;
    *len = v.size();
}


static void vec_move_to_c(const std::vector<uint8_t>& v, uint8_t** data, size_t* len) {
    uint8_t* out = nullptr;
    if (!v.empty()) {
        out = static_cast<uint8_t*>(::operator new(v.size()));
        memcpy(out, v.data(), v.size());
    }
    *data = out;
    *len = v.size();
}

static void vec_move_to_c_u32(const std::vector<uint32_t>& v, uint32_t** data, size_t* len) {
    uint32_t* out = nullptr;
    if (!v.empty()) {
        out = static_cast<uint32_t*>(::operator new(v.size() * sizeof(uint32_t)));
        memcpy(out, v.data(), v.size() * sizeof(uint32_t));
    }
    *data = out;
    *len = v.size();
}

static void vec_move_to_c_i32(const std::vector<int32_t>& v, int32_t** data, size_t* len) {
    int32_t* out = nullptr;
    if (!v.empty()) {
        out = static_cast<int32_t*>(::operator new(v.size() * sizeof(int32_t)));
        memcpy(out, v.data(), v.size() * sizeof(int32_t));
    }
    *data = out;
    *len = v.size();
}

static void vec_move_to_c_i8(const std::vector<int8_t>& v, int8_t** data, size_t* len) {
    int8_t* out = nullptr;
    if (!v.empty()) {
        out = static_cast<int8_t*>(::operator new(v.size() * sizeof(int8_t)));
        memcpy(out, v.data(), v.size() * sizeof(int8_t));
    }
    *data = out;
    *len = v.size();
}

int dgfbaker_bake_default(
    const float* vertices, size_t num_vertices,
    const uint32_t* indices, size_t num_tris,
    dgfbaker_output_c* out)
{
    try {
        if (!vertices || !indices || !out) return 1;

        // Build mesh using default readers (no attributes)
        BakerMesh mesh(vertices, indices, num_vertices, num_tris);

        // Default config
        Config cfg;

        Baker baker(cfg);
        BakerOutput bo = baker.BakeDGF(mesh);

        // Move results into C buffers
        vec_move_to_c(bo.dgfBlocks, &out->dgf_blocks, &out->dgf_blocks_len);
        vec_move_to_c_i32(bo.blockOMMIndices, &out->block_omm_indices, &out->block_omm_indices_len);
        vec_move_to_c_u32(bo.vertexTable, &out->vertex_table, &out->vertex_table_len);
        vec_move_to_c_u32(bo.clusterTable, &out->cluster_table, &out->cluster_table_len);

        return 0;
    } catch (...) {
        return 2;
    }
}

int dgfbaker_decode_blocks(
    const uint8_t* dgf_blocks, size_t dgf_blocks_len,
    const int32_t* block_omm_indices, size_t block_omm_indices_len,
    dgfbaker_decoded_c* out)
{
    try {
        if (!dgf_blocks || !out) return 1;

        // DGFBaker::DecodeDGF expects BakerOutput or (blocks, size, ommIndices)
        DecodedMesh dm = DecodeDGF(dgf_blocks, dgf_blocks_len, block_omm_indices);

        vec_move_to_c_i8(dm.m_quantFactor, &out->quant_factors, &out->quant_factors_len);
        vec_move_to_c_u32(dm.m_ib, &out->indices, &out->indices_len);
        vec_move_to_c_f32(dm.m_vb, &out->vertices, &out->vertices_len);

        vec_move_to_c_u32(dm.m_triIndex, &out->prim_ids, &out->prim_ids_len);

        return 0;
    } catch (...) {
        return 2;
    }
}

int dgfbaker_validate_default(
    const float* vertices, size_t num_vertices,
    const uint32_t* indices, size_t num_tris,
    const uint8_t* dgf_blocks, size_t dgf_blocks_len,
    const int32_t* block_omm_indices, size_t block_omm_indices_len,
    int* is_valid)
{
    try {
        if (!vertices || !indices || !dgf_blocks || !is_valid) return 1;

        BakerMesh mesh(vertices, indices, num_vertices, num_tris);

        // Reconstruct a minimal BakerOutput to pass to ValidateDGF
        std::vector<uint8_t> blocks(dgf_blocks, dgf_blocks + dgf_blocks_len);
        std::vector<int32_t> omm;
        if (block_omm_indices && block_omm_indices_len) {
            omm.assign(block_omm_indices, block_omm_indices + block_omm_indices_len);
        }
        std::vector<uint32_t> vertexTable; // not needed for validation
        std::vector<uint32_t> clusterTable; // not needed for validation
        std::vector<TriangleRemapInfo> remap; // not needed for validation

        BakerOutput bo(std::move(blocks), std::move(remap), std::move(omm), std::move(vertexTable), std::move(clusterTable));
        // Validator validator();
        // *is_valid = validator.ValidateDGF(mesh, bo) ? 1 : 0; 
        printf("TODOOOOOOOO");
        return 0;
    } catch (...) {
        return 2;
    }
}

void dgfbaker_output_free(dgfbaker_output_c* out) {
    if (!out) return;
    ::operator delete(out->dgf_blocks);
    ::operator delete(out->block_omm_indices);
    ::operator delete(out->vertex_table);
    ::operator delete(out->cluster_table);
    out->dgf_blocks = nullptr; out->dgf_blocks_len = 0;
    out->block_omm_indices = nullptr; out->block_omm_indices_len = 0;
    out->vertex_table = nullptr; out->vertex_table_len = 0;
    out->cluster_table = nullptr; out->cluster_table_len = 0;
}

void dgfbaker_decoded_free(dgfbaker_decoded_c* out) {
    if (!out) return;
    ::operator delete(out->vertices);
    ::operator delete(out->indices);
    ::operator delete(out->quant_factors);
    ::operator delete(out->prim_ids);
    out->vertices = nullptr; out->vertices_len = 0;
    out->indices = nullptr; out->indices_len = 0;
    out->quant_factors = nullptr; out->quant_factors_len = 0;
    out->prim_ids = nullptr; out->prim_ids_len = 0;
}

} // extern "C"
