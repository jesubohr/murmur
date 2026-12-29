#pragma once
#include "lut_gemm.h"
#include "kirinki.h"
#include <d3d11.h>
#include <d3dcompiler.h>
#include <wrl/client.h>
#include <unordered_map>
#include <vector>

using Microsoft::WRL::ComPtr;
struct KirinkiGpu {
    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    ComPtr<ID3D11ComputeShader> shader;
    ComPtr<ID3D11Buffer> input, output, staging, dims;
    ComPtr<ID3D11ShaderResourceView> inputView;
    ComPtr<ID3D11UnorderedAccessView> outputView;
    std::unordered_map<const void*, ComPtr<ID3D11ShaderResourceView>> weights;
    bool failed = false;
    unsigned calls = 0;

    static void check(HRESULT hr) { if (FAILED(hr)) throw hr; }
    ComPtr<ID3D11Buffer> buffer(UINT bytes, UINT flags, const void* data = nullptr) {
        D3D11_BUFFER_DESC desc{};
        desc.ByteWidth = bytes;
        desc.BindFlags = flags;
        desc.Usage = flags ? D3D11_USAGE_DEFAULT : D3D11_USAGE_STAGING;
        if (!flags) desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ;
        if (flags & (D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_UNORDERED_ACCESS)) {
            desc.MiscFlags = D3D11_RESOURCE_MISC_BUFFER_STRUCTURED;
            desc.StructureByteStride = 4;
        }
        D3D11_SUBRESOURCE_DATA init{data};
        ComPtr<ID3D11Buffer> result;
        check(device->CreateBuffer(&desc, data ? &init : nullptr, &result));
        return result;
    }
    KirinkiGpu() {
        D3D_FEATURE_LEVEL level = D3D_FEATURE_LEVEL_11_0;
        check(D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, &level, 1,
            D3D11_SDK_VERSION, &device, nullptr, &context));
        static const char source[] = R"(
            StructuredBuffer<float> x : register(t0);
            StructuredBuffer<float> w : register(t1);
            RWStructuredBuffer<float> y : register(u0);
            cbuffer Dims { uint K, N, M, unused; }
            groupshared float4 partial[64];
            [numthreads(64,1,1)]
            void main(uint3 group : SV_GroupID, uint i : SV_GroupIndex) {
                uint n = group.x, m = group.y * 4;
                float4 sum = 0;
                for (uint k = i; k < K; k += 64) {
                    float a = w[n*K+k];
                    [unroll] for (uint j=0; j<4; ++j)
                        if (m+j<M) sum[j] += a*x[(m+j)*K+k];
                }
                partial[i] = sum;
                GroupMemoryBarrierWithGroupSync();
                [unroll] for (uint step=32; step>0; step>>=1) {
                    if(i<step) partial[i] += partial[i+step];
                    GroupMemoryBarrierWithGroupSync();
                }
                if(i==0) [unroll] for(uint j=0; j<4; ++j)
                    if(m+j<M) y[(m+j)*N+n] = partial[0][j];
            }
        )";
        ComPtr<ID3DBlob> code;
        check(D3DCompile(source, sizeof(source)-1, nullptr, nullptr, nullptr, "main", "cs_5_0", 0, 0, &code, nullptr));
        check(device->CreateComputeShader(code->GetBufferPointer(), code->GetBufferSize(), nullptr, &shader));
        dims = buffer(16, D3D11_BIND_CONSTANT_BUFFER);
        context->CSSetConstantBuffers(0, 1, dims.GetAddressOf());
        context->CSSetShader(shader.Get(), nullptr, 0);
    }
    UINT inputBytes = 0, outputBytes = 0;
    bool run(const float* x, const kirinki::TensorView& w, float* y, UINT m) noexcept {
        const UINT n = w.rows(), k = w.cols();
        if (failed || n < 128 || n > 65535 || k < 128 || m > 256) return false;
        try {
            auto& view = weights[w.desc];
            if (!view) {
                std::vector<float> data(size_t(n)*k);
                for (UINT r=0; r<n; ++r) kirinki::dequantize_row_f32(w, r, data.data()+r*k, 0);
                auto matrix = buffer(n*k*4, D3D11_BIND_SHADER_RESOURCE, data.data());
                check(device->CreateShaderResourceView(matrix.Get(), nullptr, &view));
            }
            if (m*k*4 > inputBytes) {
                input = buffer(inputBytes = m*k*4, D3D11_BIND_SHADER_RESOURCE);
                check(device->CreateShaderResourceView(input.Get(), nullptr, inputView.ReleaseAndGetAddressOf()));
            }
            if (m*n*4 > outputBytes) {
                output = buffer(outputBytes = m*n*4, D3D11_BIND_UNORDERED_ACCESS);
                staging = buffer(outputBytes, 0);
                check(device->CreateUnorderedAccessView(output.Get(), nullptr, outputView.ReleaseAndGetAddressOf()));
                context->CSSetUnorderedAccessViews(0, 1, outputView.GetAddressOf(), nullptr);
            }
            UINT shape[] = {k,n,m,0};
            context->UpdateSubresource(dims.Get(),0,nullptr,shape,0,0);
            D3D11_BOX box{0,0,0,m*k*4,1,1};
            context->UpdateSubresource(input.Get(),0,&box,x,0,0);
            ID3D11ShaderResourceView* views[] = {inputView.Get(),view.Get()};
            context->CSSetShaderResources(0,2,views);
            context->Dispatch(n,(m+3)/4,1);
            box.right = m*n*4;
            context->CopySubresourceRegion(staging.Get(),0,0,0,0,output.Get(),0,&box);
            D3D11_MAPPED_SUBRESOURCE mapped{};
            check(context->Map(staging.Get(),0,D3D11_MAP_READ,0,&mapped));
            memcpy(y,mapped.pData,m*n*4);
            context->Unmap(staging.Get(),0);
            ++calls;
            return true;
        } catch (...) { failed = true; return false; }
    }
};

static thread_local KirinkiGpu* murmur_gpu = nullptr;
extern "C" {
__declspec(dllexport) KirinkiGpu* murmur_gpu_create() {
    try { return new KirinkiGpu; } catch (...) { return nullptr; }
}
__declspec(dllexport) void murmur_gpu_destroy(KirinkiGpu* gpu) { delete gpu; }
__declspec(dllexport) int murmur_gpu_run(KirinkiGpu* gpu, kirinki_global_t* model,
    const float* x, size_t size, const kirinki_global_options_t* opts, kirinki_result_t* result) {
    murmur_gpu = gpu;
    auto status = kirinki_global_transcribe_f32(model,x,size,opts,result);
    murmur_gpu = nullptr;
    return status ? status : (gpu->failed || !gpu->calls ? -1 : 0);
}
}
