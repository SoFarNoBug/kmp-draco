# kmp-draco-native（Rust）

Crate：`kmp_draco_native`（`cdylib` + `rlib` + `staticlib`）  
内核：[`draco-core` 2.6](https://crates.io/crates/draco-core) **encoder + decoder**（对齐 default features）。

## 职责

- mesh / point cloud / keyframe animation：**decode + encode**
- 内核路径：`decode.rs` · `encode.rs` → `draco-core`
- Android：`android_jni.rs`
- iOS / Ohos：`c_api.rs` + [`include/kmp_draco_native.h`](include/kmp_draco_native.h)（**ABI 3**）
- H5：`wasm_exports.rs`（wasm-bindgen）
- Encode 路径：属性写入当前仅 float `values`
- **不**懂 glTF；**不**产出 GPU 资源

总览图 → 根 [README · 代码架构](../README.md#代码架构)。

## 构建

```bash
./build-android.sh   # → ../kmp-draco/src/androidMain/jniLibs/arm64-v8a/
./build-ios.sh       # → dist/ios/KmpDracoNative.xcframework
./build-ohos.sh      # → dist/ohos/arm64-v8a/libkmp_draco_native.so（+ ohpm/src/main）
./build-wasm.sh      # → dist/wasm/（js + wasm + glue；+ npm/）
```

点云夹具（可选重生成）：

```bash
cargo run --example gen_tiny_pc --features gen-fixtures
```

## 测试

```bash
cargo test   # tokyo + tiny_pc + encode roundtrip + C ABI
```

夹具：[`testdata/tokyo_prim0.drc`](testdata/tokyo_prim0.drc) · [`testdata/tiny_pc.drc`](testdata/tiny_pc.drc)。

## 远端包

| 渠 | 坐标 | 说明 |
|---|---|---|
| CocoaPods | `KmpDracoNative` | Pod `:git` + `:tag => '0.4.0'`（仓内 xcframework；非 Trunk） |
| ohpm | `@jlj/kmp-draco-native@0.4.0` | **已提交审核** |
| npm | `@sofarnobug/kmp-draco-native@0.4.0` | **已发** |

版本与渠道总表 → 仓根 [CHANGELOG.md](../CHANGELOG.md)；发版步骤 → [CONTRIBUTING.md](../CONTRIBUTING.md)。

## 非目标

- Google C++ 内核（ADR 0001）
- 解析 glTF / 公开 Mesh 句柄 API
- 把 Present / Session 塞进本 crate
