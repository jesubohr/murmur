#include "pthread.h"
#include "kirinki.h"
#include <cassert>
#include <cstdio>
#include <cstring>
#include <initializer_list>

struct ThreadCheck {
    pthread_mutex_t lock;
    pthread_cond_t condition;
    bool ready = false;
};

static void* wake_waiter(void* argument) {
    auto check = static_cast<ThreadCheck*>(argument);
    pthread_mutex_lock(&check->lock);
    check->ready = true;
    pthread_cond_signal(&check->condition);
    pthread_mutex_unlock(&check->lock);
    return nullptr;
}

int main() {
    static_assert(sizeof(kirinki_config_t) == 40);
    static_assert(sizeof(kirinki_global_options_t) == 40);
    static_assert(sizeof(kirinki_result_t) == 104);
    assert(std::strcmp(kirinki_version(), "1.0.0") == 0);
    assert(kirinki_language_from_code("es") == KIRINKI_LANG_ES);

    ThreadCheck check;
    pthread_mutex_init(&check.lock, nullptr);
    pthread_cond_init(&check.condition, nullptr);
    pthread_mutex_lock(&check.lock);
    pthread_t worker;
    assert(pthread_create(&worker, nullptr, wake_waiter, &check) == 0);
    while (!check.ready) pthread_cond_wait(&check.condition, &check.lock);
    pthread_mutex_unlock(&check.lock);
    assert(pthread_join(worker, nullptr) == 0);
    pthread_cond_destroy(&check.condition);
    pthread_mutex_destroy(&check.lock);

    // A malformed file must reach format validation through both Windows loaders.
    FILE* file = _wfopen(L"model-\u00f1.kbin", L"wb");
    assert(file);
    const char bytes[128] = {};
    assert(std::fwrite(bytes, 1, sizeof(bytes), file) == sizeof(bytes));
    std::fclose(file);
    for (uint32_t mapped : {0u, 1u}) {
        auto config = kirinki_config_default();
        config.use_mmap = mapped;
        kirinki_global_t* handle = nullptr;
        assert(kirinki_global_open("model-\xc3\xb1.kbin", &config, &handle) == KIRINKI_ERR_INVALID_FORMAT);
        assert(handle == nullptr);
    }
    assert(_wremove(L"model-\u00f1.kbin") == 0);
    std::puts("Kirinki Windows thread, UTF-8 path, mmap, heap, and ABI checks passed");
}
