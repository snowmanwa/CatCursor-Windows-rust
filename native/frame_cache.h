#pragma once
// Append-only persistent store for locally baked animation frames. Each record
// holds a cropped frame's bounds and a lossless PNG blob (premultiplied BGRA
// decoded at display size). The desktop app writes frames only in its
// user-initiated "local bake" mode; the executable itself ships no frames.
#include <windows.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdio>
#include <io.h>
#include <memory>
#include <string>
#include <unordered_map>
#include <vector>

class FrameDiskCache {
public:
    struct Frame {
        int x = 0, y = 0, w = 0, h = 0;
        std::vector<uint8_t> blob;
    };

private:
    struct File {
        std::wstring path;
        FILE* fp = nullptr;
        bool valid = false;
        std::unordered_map<uint32_t, std::pair<int64_t, std::array<int, 5>>> index;
        ~File() { if (fp) std::fclose(fp); }
    };
#pragma pack(push, 1)
    struct Header { uint32_t magic; uint32_t version; };
    struct Rec { uint32_t id; int32_t x, y, w, h; uint32_t bytes; };
#pragma pack(pop)
    static constexpr uint32_t kMagic = 0x43464343; // 'CCFC'
    static constexpr uint32_t kVersion = 2;
    static constexpr uint32_t kMaxBlob = 64u * 1024u * 1024u;
    static constexpr size_t kMaxFiles = 8;
    static constexpr unsigned long long kMaxDirBytes = 160ull * 1024 * 1024;

    std::wstring dir_;
    bool ok_ = false;
    std::unordered_map<std::wstring, std::unique_ptr<File>> files_;

    static bool ensureDir(const std::wstring& path) {
        DWORD attr = GetFileAttributesW(path.c_str());
        if (attr != INVALID_FILE_ATTRIBUTES && (attr & FILE_ATTRIBUTE_DIRECTORY)) return true;
        size_t pos = 0;
        while ((pos = path.find_first_of(L"\\/", pos + 1)) != std::wstring::npos) {
            std::wstring part = path.substr(0, pos);
            if (part.size() == 2 && part[1] == L':') continue;
            if (!part.empty()) CreateDirectoryW(part.c_str(), nullptr);
        }
        return CreateDirectoryW(path.c_str(), nullptr) != FALSE ||
               GetLastError() == ERROR_ALREADY_EXISTS;
    }
    static void removeTree(const std::wstring& dir) {
        std::wstring pat = dir + L"\\*";
        WIN32_FIND_DATAW fd{};
        HANDLE h = FindFirstFileW(pat.c_str(), &fd);
        if (h == INVALID_HANDLE_VALUE) return;
        do {
            if (fd.cFileName[0] == L'.' && (!fd.cFileName[1] || (fd.cFileName[1] == L'.' && !fd.cFileName[2]))) continue;
            std::wstring p = dir + L"\\" + fd.cFileName;
            if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
                removeTree(p);
            else {
                SetFileAttributesW(p.c_str(), FILE_ATTRIBUTE_NORMAL);
                DeleteFileW(p.c_str());
            }
        } while (FindNextFileW(h, &fd));
        FindClose(h);
        RemoveDirectoryW(dir.c_str());
    }
    static bool isKept(const std::vector<std::wstring>& keep, const wchar_t* name) {
        for (const auto& k : keep) if (_wcsicmp(k.c_str(), name) == 0) return true;
        return false;
    }
    void trimOldFiles(const std::wstring& keep) {
        struct Item { uint64_t time; unsigned long long size; std::wstring path; };
        std::vector<Item> items;
        unsigned long long total = 0;
        WIN32_FIND_DATAW fd{};
        HANDLE h = FindFirstFileW((dir_ + L"*.bin").c_str(), &fd);
        if (h == INVALID_HANDLE_VALUE) return;
        do {
            std::wstring p = dir_ + fd.cFileName;
            unsigned long long sz = (static_cast<unsigned long long>(fd.nFileSizeHigh) << 32) | fd.nFileSizeLow;
            uint64_t tm = (static_cast<uint64_t>(fd.ftLastWriteTime.dwHighDateTime) << 32) | fd.ftLastWriteTime.dwLowDateTime;
            items.push_back({tm, sz, p});
            total += sz;
        } while (FindNextFileW(h, &fd));
        FindClose(h);
        std::sort(items.begin(), items.end(), [](const Item& a, const Item& b) { return a.time < b.time; });
        size_t alive = items.size();
        for (const auto& it : items) {
            if (alive < kMaxFiles && total <= kMaxDirBytes) break;
            if (it.path.size() >= keep.size() &&
                _wcsicmp(it.path.c_str() + it.path.size() - keep.size(), keep.c_str()) == 0) continue;
            DeleteFileW(it.path.c_str());
            total = total > it.size ? total - it.size : 0;
            --alive;
        }
    }
    File* openFile(const std::wstring& name, bool allowCreate) {
        if (!ok_) return nullptr;
        auto it = files_.find(name);
        if (it != files_.end()) return it->second->valid ? it->second.get() : nullptr;
        std::wstring path = dir_ + name;
        FILE* fp = _wfopen(path.c_str(), L"r+b");
        if (!fp) fp = _wfopen(path.c_str(), L"rb");
        bool created = false;
        if (!fp && allowCreate) {
            trimOldFiles(name);
            fp = _wfopen(path.c_str(), L"wb+");
            if (fp) {
                Header h{kMagic, kVersion};
                if (std::fwrite(&h, sizeof(h), 1, fp) != 1) { std::fclose(fp); fp = nullptr; }
                created = fp != nullptr;
            }
        }
        if (!fp) {
            auto f = std::make_unique<File>();
            f->path = path;
            f->valid = false;
            files_[name] = std::move(f); // cache miss so hot paths don't retry fopen
            return nullptr;
        }
        auto f = std::make_unique<File>();
        f->path = path; f->fp = fp;
        if (created) {
            f->valid = true;
        } else {
            _fseeki64(fp, 0, SEEK_END);
            int64_t size = _ftelli64(fp);
            _fseeki64(fp, 0, SEEK_SET);
            Header h{};
            if (size < (int64_t)sizeof(Header) || std::fread(&h, sizeof(h), 1, fp) != 1 ||
                h.magic != kMagic || h.version != kVersion) {
                std::fclose(fp); f->fp = nullptr; f->valid = false;
                files_[name] = std::move(f);
                return nullptr;
            }
            int64_t pos = (int64_t)sizeof(Header);
            while (pos + (int64_t)sizeof(Rec) <= size) {
                Rec r{};
                _fseeki64(fp, pos, SEEK_SET);
                if (std::fread(&r, sizeof(r), 1, fp) != 1) break;
                if (r.w <= 0 || r.h <= 0 || r.w > 2048 || r.h > 2048 ||
                    r.bytes == 0 || r.bytes > kMaxBlob ||
                    pos + (int64_t)sizeof(Rec) + (int64_t)r.bytes > size) break;
                f->index[r.id] = {pos + (int64_t)sizeof(Rec), {r.x, r.y, r.w, r.h, int(r.bytes)}};
                pos += (int64_t)sizeof(Rec) + r.bytes;
            }
            if (pos < size) _chsize_s(_fileno(fp), (long)pos);
            f->valid = true;
        }
        File* raw = f.get();
        files_[name] = std::move(f);
        return raw;
    }
public:
    bool ok() const { return ok_; }
    const std::wstring& directory() const { return dir_; }
    // Pass subdir=L"staging" for a disposable directory cleared on init; the
    // main process publishes it into place when a full bake completes.
    bool init(const wchar_t* subdir = nullptr) {
        wchar_t local[MAX_PATH]{}, exe[MAX_PATH]{};
        if (!GetEnvironmentVariableW(L"LOCALAPPDATA", local, MAX_PATH)) return false;
        if (!GetModuleFileNameW(nullptr, exe, MAX_PATH)) return false;
        WIN32_FILE_ATTRIBUTE_DATA fad{};
        if (!GetFileAttributesExW(exe, GetFileExInfoStandard, &fad)) return false;
        uint64_t tag = (static_cast<uint64_t>(fad.ftLastWriteTime.dwHighDateTime) << 32) |
                       fad.ftLastWriteTime.dwLowDateTime;
        wchar_t tagName[32]{};
        swprintf_s(tagName, L"%016llx", static_cast<unsigned long long>(tag));
        std::wstring parent = std::wstring(local) + L"\\CatCursorRust\\frame-cache";
        if (!ensureDir(parent)) return false;
        // Drop caches from older builds so they cannot grow without bound.
        WIN32_FIND_DATAW fd{};
        HANDLE h = FindFirstFileW((parent + L"\\*").c_str(), &fd);
        if (h != INVALID_HANDLE_VALUE) {
            do {
                if (!(fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) continue;
                if (fd.cFileName[0] == L'.') continue;
                if (_wcsicmp(fd.cFileName, tagName) == 0) continue;
                removeTree(parent + L"\\" + fd.cFileName);
            } while (FindNextFileW(h, &fd));
            FindClose(h);
        }
        std::wstring root = parent + L"\\" + tagName;
        if (!ensureDir(root)) return false;
        dir_ = root + L"\\";
        if (subdir) {
            dir_ += subdir;
            dir_ += L"\\";
            removeTree(dir_);
        }
        ok_ = ensureDir(dir_);
        return ok_;
    }
    bool has(const std::wstring& name, uint32_t id) {
        File* f = openFile(name, false);
        return f && f->index.find(id) != f->index.end();
    }
    bool read(const std::wstring& name, uint32_t id, Frame& out) {
        File* f = openFile(name, false);
        if (!f) return false;
        auto it = f->index.find(id);
        if (it == f->index.end()) return false;
        int64_t off = it->second.first;
        auto dim = it->second.second;
        const uint32_t bytes = uint32_t(dim[4]);
        if (bytes == 0 || bytes > kMaxBlob) return false;
        out.blob.resize(bytes);
        _fseeki64(f->fp, off, SEEK_SET);
        if (std::fread(out.blob.data(), 1, bytes, f->fp) != bytes) return false;
        out.x = dim[0]; out.y = dim[1]; out.w = dim[2]; out.h = dim[3];
        return true;
    }
    bool write(const std::wstring& name, uint32_t id, int x, int y, int w, int h,
               const uint8_t* blob, size_t len) {
        if (w <= 0 || h <= 0 || w > 2048 || h > 2048 || !blob || len == 0 || len > kMaxBlob) return false;
        File* f = openFile(name, true);
        if (!f) return false;
        if (f->index.find(id) != f->index.end()) return true;
        Rec r{id, x, y, w, h, static_cast<uint32_t>(len)};
        _fseeki64(f->fp, 0, SEEK_END);
        int64_t pos = _ftelli64(f->fp);
        if (std::fwrite(&r, sizeof(r), 1, f->fp) != 1 ||
            std::fwrite(blob, 1, len, f->fp) != len) return false;
        std::fflush(f->fp);
        f->index[id] = {pos + (int64_t)sizeof(Rec), {x, y, w, h, int(len)}};
        return true;
    }
    void closeFiles() { files_.clear(); }
    // After new baked files are moved in, drop oldest non-protected files so
    // the cache stays within its count and byte budget.
    void prune(const std::vector<std::wstring>& keepNames) {
        if (!ok_) return;
        struct Item { uint64_t time; unsigned long long size; std::wstring path; std::wstring name; };
        std::vector<Item> items;
        unsigned long long total = 0;
        WIN32_FIND_DATAW fd{};
        HANDLE h = FindFirstFileW((dir_ + L"*.bin").c_str(), &fd);
        if (h == INVALID_HANDLE_VALUE) return;
        do {
            unsigned long long sz = (static_cast<unsigned long long>(fd.nFileSizeHigh) << 32) | fd.nFileSizeLow;
            uint64_t tm = (static_cast<uint64_t>(fd.ftLastWriteTime.dwHighDateTime) << 32) | fd.ftLastWriteTime.dwLowDateTime;
            items.push_back({tm, sz, dir_ + fd.cFileName, fd.cFileName});
            total += sz;
        } while (FindNextFileW(h, &fd));
        FindClose(h);
        std::sort(items.begin(), items.end(), [](const Item& a, const Item& b) { return a.time < b.time; });
        size_t alive = items.size();
        for (const auto& it : items) {
            if (alive <= kMaxFiles && total <= kMaxDirBytes) break;
            if (isKept(keepNames, it.name.c_str())) continue;
            DeleteFileW(it.path.c_str());
            total = total > it.size ? total - it.size : 0;
            --alive;
        }
    }
};
