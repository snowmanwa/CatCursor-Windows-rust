#pragma once
// Lossless PNG encode/decode helpers for the local frame bake cache. Frames
// are rendered as premultiplied BGRA DIBs; PNG stores straight alpha, so the
// encoder un-premultiplies and the decoder converts back to 32bpp PBGRA.
#include <wincodec.h>
#include <wrl/client.h>
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <vector>

namespace frame_png {
using Microsoft::WRL::ComPtr;

inline bool createFactory(ComPtr<IWICImagingFactory>& factory) {
    if (factory) return true;
    return SUCCEEDED(CoCreateInstance(CLSID_WICImagingFactory, nullptr,
        CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&factory))) && factory != nullptr;
}

inline bool encode(IWICImagingFactory* factory, const uint32_t* pixels, int w, int h,
                   std::vector<uint8_t>& out) {
    if (!factory || !pixels || w <= 0 || h <= 0 || w > 2048 || h > 2048) return false;
    const size_t count = size_t(w) * size_t(h);
    std::vector<uint32_t> straight(count);
    for (size_t i = 0; i < count; ++i) {
        const uint32_t p = pixels[i];
        const uint32_t a = p >> 24;
        if (a == 0 || a == 255) { straight[i] = p; continue; }
        auto un = [a](uint32_t c) -> uint32_t {
            uint32_t v = (c * 255u + a / 2u) / a;
            return v > 255u ? 255u : v;
        };
        straight[i] = (a << 24) | (un((p >> 16) & 255u) << 16) |
                      (un((p >> 8) & 255u) << 8) | un(p & 255u);
    }
    const size_t capacity = count * 4 + size_t(h) * 16 + 65536;
    std::vector<uint8_t> buffer(capacity);
    ComPtr<IWICStream> stream;
    if (FAILED(factory->CreateStream(&stream))) return false;
    if (FAILED(stream->InitializeFromMemory(buffer.data(), static_cast<DWORD>(capacity)))) return false;
    ComPtr<IWICBitmapEncoder> encoder;
    if (FAILED(factory->CreateEncoder(GUID_ContainerFormatPng, nullptr, &encoder))) return false;
    if (FAILED(encoder->Initialize(stream.Get(), WICBitmapEncoderNoCache))) return false;
    ComPtr<IWICBitmapFrameEncode> frame;
    ComPtr<IPropertyBag2> bag;
    if (FAILED(encoder->CreateNewFrame(&frame, &bag))) return false;
    if (FAILED(frame->Initialize(bag.Get()))) return false;
    if (FAILED(frame->SetSize(static_cast<UINT>(w), static_cast<UINT>(h)))) return false;
    WICPixelFormatGUID format = GUID_WICPixelFormat32bppBGRA;
    if (FAILED(frame->SetPixelFormat(&format))) return false;
    if (FAILED(frame->WritePixels(static_cast<UINT>(h), static_cast<UINT>(w) * 4,
                                  static_cast<UINT>(count * 4),
                                  reinterpret_cast<BYTE*>(straight.data())))) return false;
    if (FAILED(frame->Commit()) || FAILED(encoder->Commit())) return false;
    // IWICStream::Stat reports the whole preallocated buffer, not how many
    // bytes the encoder wrote; walk PNG chunks to the end of IEND instead.
    static const uint8_t sig[8] = {0x89, 'P', 'N', 'G', 0x0D, 0x0A, 0x1A, 0x0A};
    if (capacity < 8 || std::memcmp(buffer.data(), sig, 8) != 0) return false;
    size_t pos = 8;
    bool ended = false;
    while (pos + 12 <= capacity) {
        const uint32_t len = (uint32_t(buffer[pos]) << 24) | (uint32_t(buffer[pos + 1]) << 16) |
                             (uint32_t(buffer[pos + 2]) << 8) | uint32_t(buffer[pos + 3]);
        const bool isEnd = std::memcmp(buffer.data() + pos + 4, "IEND", 4) == 0;
        if (len > capacity - pos - 12) return false;
        pos += 12 + len;
        if (isEnd) { ended = true; break; }
    }
    if (!ended || pos == 8) return false;
    buffer.resize(pos);
    out.swap(buffer);
    return true;
}

inline bool decode(IWICImagingFactory* factory, const uint8_t* data, size_t size,
                   int w, int h, std::vector<uint8_t>& out) {
    if (!factory || !data || size == 0 || size > 0xFFFFFFFFull || w <= 0 || h <= 0) return false;
    ComPtr<IWICStream> stream;
    if (FAILED(factory->CreateStream(&stream))) return false;
    if (FAILED(stream->InitializeFromMemory(const_cast<BYTE*>(data), static_cast<DWORD>(size)))) return false;
    ComPtr<IWICBitmapDecoder> decoder;
    if (FAILED(factory->CreateDecoderFromStream(stream.Get(), nullptr,
            WICDecodeMetadataCacheOnDemand, &decoder))) return false;
    ComPtr<IWICBitmapFrameDecode> frame;
    if (FAILED(decoder->GetFrame(0, &frame))) return false;
    UINT fw = 0, fh = 0;
    if (FAILED(frame->GetSize(&fw, &fh)) || int(fw) != w || int(fh) != h) return false;
    ComPtr<IWICFormatConverter> converter;
    if (FAILED(factory->CreateFormatConverter(&converter))) return false;
    if (FAILED(converter->Initialize(frame.Get(), GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone, nullptr, 0, WICBitmapPaletteTypeCustom))) return false;
    out.resize(size_t(w) * size_t(h) * 4);
    return SUCCEEDED(converter->CopyPixels(nullptr, static_cast<UINT>(w) * 4,
                                           static_cast<UINT>(out.size()), out.data()));
}
} // namespace frame_png
