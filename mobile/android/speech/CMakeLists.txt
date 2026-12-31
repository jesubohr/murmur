cmake_minimum_required(VERSION 3.22)
project(murmur_speech)
get_filename_component(ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../tinyasr" ABSOLUTE)
if(ANDROID_ABI STREQUAL "arm64-v8a")
    set(TRIPLE aarch64-linux-android)
else()
    set(TRIPLE x86_64-linux-android)
endif()
set(LIB "${ROOT}/target/${TRIPLE}/release/libtinyasr.a")
add_custom_target(build_asr
    COMMAND cargo build --release --features c-api --target ${TRIPLE}
    WORKING_DIRECTORY "${ROOT}" BYPRODUCTS "${LIB}")
add_library(murmur_asr SHARED bridge.cpp)
add_dependencies(murmur_asr build_asr)
target_include_directories(murmur_asr PRIVATE "${ROOT}/include")
target_link_libraries(murmur_asr PRIVATE "${LIB}" log dl m)
target_link_libraries(murmur_asr PRIVATE android)


