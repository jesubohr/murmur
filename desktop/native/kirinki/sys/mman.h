#pragma once

#include <windows.h>
#include <io.h>
#include <cerrno>
#include <cstdint>

constexpr int PROT_READ = 1;
constexpr int MAP_SHARED = 1;
#define MAP_FAILED reinterpret_cast<void*>(-1)

inline void* mmap(void*, size_t length, int, int, int fd, int64_t offset) {
    const HANDLE file = reinterpret_cast<HANDLE>(_get_osfhandle(fd));
    const HANDLE mapping = CreateFileMappingW(file, nullptr, PAGE_READONLY, 0, 0, nullptr);
    if (!mapping) { errno = EIO; return MAP_FAILED; }
    const auto position = static_cast<uint64_t>(offset);
    void* view = MapViewOfFile(mapping, FILE_MAP_READ, position >> 32, position & 0xffffffff, length);
    CloseHandle(mapping);
    if (!view) { errno = EIO; return MAP_FAILED; }
    return view;
}
inline int munmap(void* address, size_t) { return UnmapViewOfFile(address) ? 0 : -1; }
