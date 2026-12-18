# kmp-draco-native（Rust）

Crate：`kmp_draco_native`（`cdylib` + `rlib` + `staticlib`）  
内核：[`draco-core` 2.6](https://crates.io/crates/draco-core) decoder + `point_cloud_decode`（无 encoder 进库）。

## 职责

- `decode_mesh` / `decode_point_cloud`（+ `DecodeOptions` skip transform）
- Android：`android_jni.rs`
- iOS / Ohos：`c_api.rs` + [`include/kmp_draco_native.h`](include/kmp_draco_native.h)（**ABI 2**）
- H5：`wasm_exports.rs`（wasm-bindgen）
- **不**懂 glTF；**不**产出 GPU 资源；**不**公开 encode

## 构建

```bash
./build-android.sh   # → ../kmp-draco/src/androidMain/jniLibs/arm64-v8a/
./build-ios.sh       # → dist/ios/KmpDracoNative.xcframework
./build-ohos.sh      # → dist/ohos/arm64-v8a/libkmp_draco_native.so
./build-wasm.sh      # → dist/wasm/（js + wasm + glue）
```

点云夹具（可选重生成）：

```bash
cargo run --example gen_tiny_pc --features gen-fixtures
```

## 测试

```bash
cargo test   # tokyo + tiny_pc + C ABI + 种类喂反
```

夹具：[`testdata/tokyo_prim0.drc`](testdata/tokyo_prim0.drc) · [`testdata/tiny_pc.drc`](testdata/tiny_pc.drc)。

## 远端包

| 渠 | 坐标 | 状态 |
|---|---|---|
| CocoaPods / ohpm / npm | native **0.2.0** | **已发** |
| 同上 **0.3.0** | ABI 2 + 点云 | **产物就绪 / 渠道待推** |

发版步骤见仓根 [CONTRIBUTING.md](../CONTRIBUTING.md)；总表见 [CHANGELOG.md](../CHANGELOG.md)。

## 非目标

- Google C++ 内核（ADR 0001）
- 公开 encode / 解析 glTF
