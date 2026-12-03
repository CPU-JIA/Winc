#include <metal_stdlib>
using namespace metal;

struct VertexOut {
    float4 clipPosition [[position]];
};

vertex VertexOut vertex_main(const device float4* vertices [[buffer(0)]],
                             uint index [[vertex_id]]) {
    // The clip-space position is passed to the rasterizer.
    return {vertices[index]};
}

fragment half4 fragment_main() {
    return half4(0.25h, 0.5h, 1.0h, 1.0h);
}

kernel void clear_buffer(device float4* output [[buffer(0)]],
                         uint index [[thread_position_in_grid]]) {
    uint offset[] = {0, 1};
    output[offset[index % 2]] = float4(0.0f);
}
