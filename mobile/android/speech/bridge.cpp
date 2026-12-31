#include <jni.h>
#include <android/asset_manager_jni.h>

#include <memory>
#include <string>
#include <vector>
#include "tinyasr.h"
#include "tinylid.h"

static std::vector<uint8_t> readAsset(AAssetManager* assets, const char* name) {
    std::unique_ptr<AAsset, decltype(&AAsset_close)> asset(
        AAssetManager_open(assets, name, AASSET_MODE_BUFFER), AAsset_close);
    if (!asset) return {};
    std::vector<uint8_t> data(AAsset_getLength(asset.get()));
    if (AAsset_read(asset.get(), data.data(), data.size()) != data.size()) return {};
    return data;
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_dev_murmur_keyboard_TinyAsr_decode(JNIEnv* env, jobject, jobject manager,
                                        jfloatArray samples, jint choice) {
    auto assets = AAssetManager_fromJava(env, manager);
    char error[512] = {};
    auto fail = [&]() -> jbyteArray {
        env->ThrowNew(env->FindClass("java/lang/IllegalStateException"),
                      error[0] ? error : "TinyASR assets unavailable");
        return nullptr;
    };
    // Kotlin serializes recognition on the speech worker.
    static std::unique_ptr<tinyasr_models, decltype(&tinyasr_free)> model(nullptr, tinyasr_free);
    if (!model) {
        auto asr = readAsset(assets, "en-es-it-pt.tzf");
        auto vad = readAsset(assets, "silero_vad.onnx");
        if (asr.empty() || vad.empty()) return fail();
        model.reset(tinyasr_load(asr.data(), asr.size(), vad.data(), vad.size(), error, sizeof error));
        if (!model) return fail();
        tinyasr_set_threads(model.get(), 2);
    }
    std::vector<float> pcm(env->GetArrayLength(samples));
    env->GetFloatArrayRegion(samples, 0, pcm.size(), pcm.data());
    char detected[32] = {};
    const char* lang = choice == 2 ? "es" : "en";
    if (choice == 0) {
        static std::unique_ptr<TinylidModel, decltype(&tinylid_free)> lid(nullptr, tinylid_free);
        if (!lid) {
            auto bytes = readAsset(assets, "tinylid.bin");
            lid.reset(tinylid_load(bytes.data(), bytes.size()));
            if (!lid) return fail();
        }
        float confidence;
        if (tinylid_detect(lid.get(), pcm.data(), pcm.size(), "en,es,it,pt",
                           detected, sizeof detected, &confidence) == 1) lang = detected;
    }
    std::unique_ptr<tinyasr_file, decltype(&tinyasr_file_free)> file(
        tinyasr_file_new(model.get(), lang, 0, error, sizeof error), tinyasr_file_free);
    if (!file) return fail();
    tinyasr_file_push(file.get(), pcm.data(), pcm.size());
    tinyasr_file_finish(file.get());
    std::string json = "[";
    while (auto chunk = tinyasr_file_next(file.get())) {
        if (json.size() > 1) json += ",";
        json += chunk;
    }
    json += "]";
    auto output = env->NewByteArray(json.size());
    if (output) env->SetByteArrayRegion(output, 0, json.size(), (const jbyte*)json.data());
    return output;
}

