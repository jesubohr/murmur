#pragma once

#include <windows.h>
#include <io.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <cerrno>
#include <cstdint>
#include <climits>
#include <vector>

constexpr int _SC_PAGESIZE = 1;
constexpr int O_RDONLY = _O_RDONLY;
constexpr int _SC_NPROCESSORS_ONLN = 2;
constexpr int _SC_NPROCESSORS_CONF = 3;
inline long sysconf(int name) {
    SYSTEM_INFO info;
    GetSystemInfo(&info);
    // Mapping offsets on Windows must use allocation granularity, not page size.
    return name == _SC_PAGESIZE ? info.dwAllocationGranularity : info.dwNumberOfProcessors;
}

inline int open(const char* path, int flags) {
    const int length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path, -1, nullptr, 0);
    if (!length) { errno = EINVAL; return -1; }
    std::vector<wchar_t> wide(length);
    MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path, -1, wide.data(), length);
    return _wopen(wide.data(), flags | _O_BINARY);
}
inline int64_t pread(int fd, void* destination, size_t count, int64_t offset) {
    if (count > INT_MAX) count = INT_MAX;
    if (_lseeki64(fd, offset, SEEK_SET) < 0) return -1;
    return _read(fd, destination, static_cast<unsigned int>(count));
}

inline int close(int fd) { return _close(fd); }
#define fstat _fstat64
#define stat _stat64
#define off_t int64_t
#define ssize_t int64_t
