#pragma once

#include <windows.h>
#include <process.h>
#include <new>

using pthread_t = HANDLE;
using pthread_mutex_t = CRITICAL_SECTION;
using pthread_cond_t = CONDITION_VARIABLE;

inline int pthread_mutex_init(pthread_mutex_t* lock, void*) {
    InitializeCriticalSection(lock);
    return 0;
}
inline int pthread_mutex_destroy(pthread_mutex_t* lock) {
    DeleteCriticalSection(lock);
    return 0;
}
inline int pthread_mutex_lock(pthread_mutex_t* lock) { EnterCriticalSection(lock); return 0; }
inline int pthread_mutex_unlock(pthread_mutex_t* lock) { LeaveCriticalSection(lock); return 0; }
inline int pthread_cond_init(pthread_cond_t* cv, void*) { InitializeConditionVariable(cv); return 0; }
inline int pthread_cond_destroy(pthread_cond_t*) { return 0; }
inline int pthread_cond_wait(pthread_cond_t* cv, pthread_mutex_t* lock) {
    return SleepConditionVariableCS(cv, lock, INFINITE) ? 0 : -1;
}
inline int pthread_cond_broadcast(pthread_cond_t* cv) { WakeAllConditionVariable(cv); return 0; }
inline int pthread_cond_signal(pthread_cond_t* cv) { WakeConditionVariable(cv); return 0; }

struct KirinkiThreadStart { void* (*run)(void*); void* argument; };
inline unsigned __stdcall kirinki_thread_entry(void* value) {
    auto start = *static_cast<KirinkiThreadStart*>(value);
    delete static_cast<KirinkiThreadStart*>(value);
    start.run(start.argument);
    return 0;
}
inline int pthread_create(pthread_t* thread, void*, void* (*run)(void*), void* argument) {
    auto start = new (std::nothrow) KirinkiThreadStart{run, argument};
    if (!start) return -1;
    *thread = reinterpret_cast<HANDLE>(_beginthreadex(nullptr, 0, kirinki_thread_entry, start, 0, nullptr));
    if (!*thread) { delete start; return -1; }
    return 0;
}
inline int pthread_join(pthread_t thread, void**) {
    const auto result = WaitForSingleObject(thread, INFINITE);
    CloseHandle(thread);
    return result == WAIT_OBJECT_0 ? 0 : -1;
}
