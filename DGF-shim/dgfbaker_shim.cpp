#include "dgfbaker_shim.h"
#include <vector>
#include <new>
#include <memory.h>
#include <memory.h>
#include <iostream>

#include "DGFBaker.h"
#include "DGF.h"

using namespace DGFBaker;

extern "C" {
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
        cfg.generateTriangleRemap = true;

        Baker baker(cfg);
        BakerOutput bo = baker.BakeDGF(mesh);

        out->block_omm_indices = bo.blockOMMIndices.data();
        out->block_omm_indices_len = bo.blockOMMIndices.size();
        out->cluster_table = bo.clusterTable.data();
        out->cluster_table_len = bo.clusterTable.size();
        out->dgf_blocks = bo.dgfBlocks.data();
        out->dgf_blocks_len = bo.dgfBlocks.size();
        out->remap_info = bo.triangleRemap.data();
        out->remap_info_len = bo.triangleRemap.size();
        out->vertex_table = bo.vertexTable.data();
        out->vertex_table_len = bo.vertexTable.size();

        return 0;
    } catch (...) {
        return 2;
    }
}

int dgfbaker_decode_blocks(const dgfbaker_output_c* in, dgfbaker_decoded_c* out)
{
    try {
        if (!in->dgf_blocks || !out) return 1;

        BakerOutput output = BakerOutput(
            std::vector<uint8_t>(in->dgf_blocks, in->dgf_blocks + in->dgf_blocks_len),
            std::vector<TriangleRemapInfo>(in->remap_info, in->remap_info + in->remap_info_len),
            std::vector<int32_t>(in->block_omm_indices, in->block_omm_indices + in->block_omm_indices_len),
            std::vector<uint32_t>(in->vertex_table, in->vertex_table + in->vertex_table_len),
            std::vector<uint32_t>(in->cluster_table, in->cluster_table + in->cluster_table_len)
        );

        DecodedMesh dm = DGFBaker::DecodeDGF(output);

        out->quant_factors = dm.m_quantFactor.data();
        out->quant_factors_len = dm.m_quantFactor.size();
        out->indices = dm.m_ib.data();
        out->indices_len = dm.m_ib.size();
        out->vertices = dm.m_vb.data();
        out->vertices_len = dm.m_vb.size();
        out->prim_ids = dm.m_triIndex.data();
        out->prim_ids_len = dm.m_triIndex.size();
        out->attirbutes = dm.m_attribs.data();
        out->attirbutes_len = dm.m_attribs.size();
        
        return 0;
    } catch (...) {
        return 2;
    }
}

int dgfbaker_validate_default(
    const dgfbaker_output_c* bo,
    float* vertices, size_t num_vertices,
    uint32_t* indices, size_t num_indicies,
    int* is_valid)
{
    try {
        if (!bo->dgf_blocks || !is_valid) return 1;

        BakerMesh mesh(vertices, indices, num_vertices/3, num_indicies / 3);
        BakerOutput output = BakerOutput(
            std::vector<uint8_t>(bo->dgf_blocks, bo->dgf_blocks + bo->dgf_blocks_len),
            std::vector<TriangleRemapInfo>(bo->remap_info, bo->remap_info + bo->remap_info_len),
            std::vector<int32_t>(bo->block_omm_indices, bo->block_omm_indices + bo->block_omm_indices_len),
            std::vector<uint32_t>(bo->vertex_table, bo->vertex_table + bo->vertex_table_len),
            std::vector<uint32_t>(bo->cluster_table, bo->cluster_table + bo->cluster_table_len)
        );

        std::cout << bo->remap_info << std::endl;
        for(int i = 0; i < bo->remap_info_len; i++) {
            auto info = bo->remap_info[i];
            std::cout << (uint32_t)info.IndexRotation[0] << ", "<< (uint32_t)info.IndexRotation[1] << ", " << (uint32_t)info.IndexRotation[2] << "; " << info.InputPrimIndex << std::endl;
        }
        Validator validator(std::cout);
        *is_valid = validator.ValidateDGF(mesh, output) ? 1 : 0; 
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
    out->remap_info = nullptr; out->remap_info_len = 0;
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

}
