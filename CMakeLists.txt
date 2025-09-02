cmake_minimum_required(VERSION 3.5)
project(DGF-SDK)

set( DGF_BAKER_DIR ${CMAKE_CURRENT_SOURCE_DIR}/DGF-cpp/DGFBaker )
set( DGF_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/DGF-cpp/DGFLib )
set( DGF_SHIM_DIR ${CMAKE_CURRENT_SOURCE_DIR}/DGF-shim )

set( DGF_BAKER_API ${DGF_BAKER_DIR}/include/DGFBaker.h )

set( DGF_BAKER_SOURCES
     ${DGF_BAKER_DIR}/source/Utils.h
     ${DGF_BAKER_DIR}/source/ClusterBuilder.h
     ${DGF_BAKER_DIR}/source/ClusterBuilder.cpp
     ${DGF_BAKER_DIR}/source/Cluster.h
     ${DGF_BAKER_DIR}/source/Quantization.h 
     ${DGF_BAKER_DIR}/source/Quantization.cpp    
     ${DGF_BAKER_DIR}/source/HPG24BlockPacker.h 
     ${DGF_BAKER_DIR}/source/HPG24BlockPacker.cpp
     ${DGF_BAKER_DIR}/source/DebugOutput.h 
     ${DGF_BAKER_DIR}/source/DebugOutput.cpp
     ${DGF_BAKER_DIR}/source/AdjacencyGraph.h 
     ${DGF_BAKER_DIR}/source/StripGeneration.h 
     ${DGF_BAKER_DIR}/source/StripGeneration.cpp     
     ${DGF_BAKER_DIR}/source/MaterialCompression.h
     ${DGF_BAKER_DIR}/source/DGFBaker.cpp
     ${DGF_BAKER_DIR}/source/SAHBlockPacker.h 
     ${DGF_BAKER_DIR}/source/SAHBlockPacker.cpp
     ${DGF_BAKER_DIR}/source/SIMD.h     
     ${DGF_LIB_DIR}/DGF.cpp
     ${DGF_LIB_DIR}/DGF.h
     ${DGF_SHIM_DIR}/dgfbaker_shim.cpp
     ${DGF_SHIM_DIR}/dgfbaker_shim.h
)

add_library( DGFBaker STATIC ${DGF_BAKER_SOURCES} ${DGF_BAKER_API} )

target_include_directories( DGFBaker 
    PUBLIC ${DGF_SHIM_DIR}
    PUBLIC ${DGF_LIB_DIR}
    PUBLIC ${DGF_BAKER_DIR}/include )

source_group( api ${DGF_BAKER_API} )
source_group( src ${DGF_BAKER_SOURCES} )
# source_group( autogen "cxx|hxx" )

set_property(TARGET DGFBaker PROPERTY CXX_STANDARD 20)

target_compile_options(DGFBaker PRIVATE -fPIC)