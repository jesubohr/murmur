The runtime is built from Feanor Labs' Apache-2.0 Kirinki SDK at
`ce75215bc6523349849b7a239e8759f66dda9e6b`:
https://github.com/Feanor-Labs/kirinki/tree/ce75215bc6523349849b7a239e8759f66dda9e6b

Murmur adds Windows adapters for the SDK's POSIX file mapping, file loading,
and worker threads. The build changes the loader's heap allocation and release
to `_aligned_malloc` and `_aligned_free`. The build inserts a Direct3D 11 dispatch before the scalar linear kernel. GPU sessions cache expanded weights for the lifetime of one model.
The Windows x64 build uses Direct3D 11 for large linear operations when GPU is selected, with scalar CPU fallback and static C runtime.

`test_windows.cpp` checks the C ABI sizes, thread wake and join, UTF-8 file paths,
and the memory-mapped and heap loaders. The build runs these checks before it
stages the DLL. The build marker includes the script and adapter file hashes.

The model license and notice are copied without changes from:
https://huggingface.co/FeanorLabs/Kirinki-Global/tree/89ee3f888432076d31830bc5373405cdd62b317a

- `Kirinki-Global-LICENSE.txt`: upstream `LICENSE`, SHA256
  `9537d24aa161e7267394abf477917e3954d837b4c33448b5f193a2ca282be54f`
- `Kirinki-Global-NOTICE.txt`: upstream `NOTICE`, SHA256
  `a08b32335986756af3e75db8b4cea420413a0f448c505fc7e080498886ccfce5`

The model notices, SDK notices, and this source record ship beside `kirinki.dll`.
