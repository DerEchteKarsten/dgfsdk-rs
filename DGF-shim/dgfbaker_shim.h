#pragma once
#include <stdint.h>
#include <stddef.h>
#include "DGFBaker.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    uint8_t* dgf_blocks;
    size_t dgf_blocks_len;

    DGFBaker::TriangleRemapInfo* remap_info;
    size_t remap_info_len;

    int32_t* block_omm_indices;
    size_t block_omm_indices_len;

    uint32_t* vertex_table;
    size_t vertex_table_len;

    uint32_t* cluster_table;
    size_t cluster_table_len;
} dgfbaker_output_c;

typedef struct {
    float* vertices;
    size_t vertices_len; // count of floats (3 per vertex)

    uint32_t* indices;
    size_t indices_len; // count of u32 (3 per tri)

    int8_t* quant_factors;
    size_t quant_factors_len; // count of i8 (per vertex)

    uint32_t* prim_ids;
    size_t prim_ids_len; // count of u32 (per tri)

    TriangleAttributes* attirbutes;
    size_t attirbutes_len; 
} dgfbaker_decoded_c;

// Returns 0 on success, non-zero on failure
int dgfbaker_bake_default(
    const float* vertices, size_t num_vertices,
    const uint32_t* indices, size_t num_tris,
    dgfbaker_output_c* out);

// Decode from DGF blocks into a flat triangle mesh
int dgfbaker_decode_blocks(const dgfbaker_output_c* in, dgfbaker_decoded_c* out);

// Validate that decoding the baked DGF reproduces the input topology
int dgfbaker_validate_default(
    const dgfbaker_output_c* bo,
    float* vertices, size_t num_vertices,
    uint32_t* indices, size_t num_indicies,
    int* is_valid);
// Free heap allocations inside the C output structs
void dgfbaker_output_free(dgfbaker_output_c* out);
void dgfbaker_decoded_free(dgfbaker_decoded_c* out);

#ifdef __cplusplus
}
#endif
