# Changelog

## Unreleased

## 0.4.0 — 2026-12-19

- [ADD] 公开 **encode**：`Draco.mesh` / `pointCloud` / `animation` 成对 `decode` / `encode`（ADR 0004）
- [ADD] `EncodeOptions`、`DecodedAnimation`；失败统一 `DracoException`
- [BREAK] 删除顶层 `Draco.decode` / `decodePointCloud` 与 `DracoDecodeException`；消费方自行迁移至 `Draco.mesh|pointCloud|animation`（Holm `holm-gltf` **另单**跟，本波不抬依赖）
- [ADD] 内核打开 `draco-core` default encode features；C/JNI/wasm ABI **`kmp_draco_abi_version() == 3`**
- [DOC] encode 当前仅 float `values`；0.3→0.4 迁移表见 [guide](docs/guide.md#从-03-迁移到-04)
- [TEST] native mesh / PC / animation roundtrip；`EncodeOptions.toNativeFlat`；Android instrumented encode↔decode + 种类喂反
- [FIX] `DecodedAttribute.fromNative` 加 `@JvmStatic`（JNI `call_static_method` 找不到 Companion 方法会 abort）
- 细节 → [ADR 0004](docs/adr/0004-draco-core-encode-align-api-namespaces.md) · [CONTEXT](CONTEXT.md)

### 分发渠道（0.4.0）

| 渠道 | 坐标 / 包 | 状态 |
|------|-----------|------|
| mavenLocal | `io.github.sofarnobug:kmp-draco:0.4.0` | **可用**（`./publish-maven.sh local`） |
| Maven Central | 同上 | **已发**（2026-12-19） |
| CocoaPods | `KmpDracoNative` `0.4.0` | **Trunk 只读** → git tag `0.4.0` + 仓内 xcframework |
| ohpm | `@jlj/kmp-draco-native@0.4.0` | **已提交审核** |
| npm | `@sofarnobug/kmp-draco-native@0.4.0` | **已发** |
| GitHub Release | [0.4.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.4.0) | **已建** |

## 0.3.0 — 2026-12-18

- [ADD] `Draco.decodePointCloud` → `DecodedPointCloud`（无 indices）；mesh / 点云入口分家，种类喂反抛 `DracoDecodeException`（ADR 0003）
- [ADD] `DecodeOptions`：按 `AttrType` 可选 skip 反量化 → 整数缓冲 + transform 参数；无参 `decode` 仍默认 float（同 0.2）
- [ADD] 结果可选 metadata（geometry 级 + 按 uniqueId）；`DecodedAttribute.dataType` / transform
- [ADD] 内核 `draco-core` **2.6** + `point_cloud_decode`；C ABI **`kmp_draco_abi_version() == 2`**
- [FIX] skip 读整数失败 / 非整数 / 超出 i32 一律 `Err`（不再空缓冲当成功）；C 缓冲不再假 `'static`
- [FIX] 四端 native 重编入库：Android `jniLibs`、iOS xcframework、Ohos `dist/ohos`+ohpm、wasm+npm（ABI 2）
- [DOC] `CONTEXT` 点云进语言；ADR 0003；guide / README 场景表
- [DOC] 渠道坐标抬至 0.3.0（podspec / ohpm / npm / `publish-maven.sh` 默认）

### 分发渠道

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| mavenLocal | `io.github.sofarnobug:kmp-draco:0.3.0` | **可用**（`./publish-maven.sh local`） |
| Maven Central | 同上 | **已发**（2026-12-18） |
| CocoaPods | `KmpDracoNative` `0.3.0` | **Trunk 只读**（2026-12-02 起停收新版；用 git tag `0.3.0` 链 xcframework） |
| ohpm | `@jlj/kmp-draco-native@0.3.0` | **已提交审核** |
| npm | `@sofarnobug/kmp-draco-native@0.3.0` | **已发** |
| GitHub Release | [0.3.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.3.0) | **已建** |

## 0.2.0 — 2026-11-20

- [ADD] Kotlin `commonTest`：`DecodedMesh` 查询 API（`attributeByUniqueId` / `named` / positions·可选属性访问器）；`./gradlew :kmp-draco:testDebugUnitTest`
- [FIX] jsMain `toUint8Array`：勿把 `Uint8Array` 当函数调用（`(intermediate value) is not a function`）；按无符号字节写入后再 `__kmpDraco.decode`
- [DOC] 路人 / 接入 / 维护三份文档分工；去掉跨产品旁路表述，按独立库书写
- [ADD] 远端分发包装：仓根 `KmpDracoNative.podspec` · ohpm `@jlj/kmp-draco-native` · npm `@sofarnobug/kmp-draco-native`
- Maven 坐标升至 `0.2.0`（含此前 changelog 已记、未单独抬版本号的 M1 能力）

### 分发渠道

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| mavenLocal | `io.github.sofarnobug:kmp-draco:0.2.0` | **可用**（`./publish-maven.sh local`） |
| Maven Central | 同上 | **已发**（2026-11-20） |
| CocoaPods | `KmpDracoNative` `0.2.0` | **trunk 已收**（CDN / `pod search` 可能滞后） |
| ohpm | `@jlj/kmp-draco-native@0.2.0` | **已发**（审核通过） |
| npm | `@sofarnobug/kmp-draco-native@0.2.0` | **已发** |
| GitHub Release | [0.2.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.2.0) | **已建** |

## 0.1.1 — 2026-11-19（M1 三端 decode；changelog 记事，Maven 未单独发此号）

- [ADD] iOS：`build-ios.sh` → `KmpDracoNative.xcframework`（device+sim arm64）+ `iosMain` cinterop
- [ADD] Ohos：`build-ohos.sh` → `dist/ohos/arm64-v8a/libkmp_draco_native.so` + `ohosInclude` / `ohosArm64Main`
- [ADD] H5：`build-wasm.sh` → `dist/wasm`（js + wasm + glue）+ `jsMain` → `window.__kmpDraco`
- [ADD] 共享 C ABI：`include/kmp_draco_native.h` + `c_api.rs`（Android 仍走 JNI）
- [ADD] ADR 0002
- 本波 **不上架** Pod / ohpm / npm

### 分发渠道（更新）

| 渠道 | 状态 |
|---|---|
| mavenLocal `kmp-draco` | 可用（Kotlin 脸；native 另链） |
| Maven Central | 未发 |
| iOS xcframework（仓内 `dist/ios`） | **本地可用** |
| Ohos `.so`（仓内 `dist/ohos`） | **本地可用** |
| H5 wasm（仓内 `dist/wasm`） | **本地可用**（Node smoke tokyo OK） |
| CocoaPods / ohpm / npm 上架 | **未做** |

## 0.1.0 — 2026-11-18

首发 M0：Android arm64 Draco **bitstream** 同步解码；Kotlin 脸 + Rust `draco-core` 内核。

### 能力

- `Draco.decode(ByteArray) → DecodedMesh`；失败 `DracoDecodeException`
- 分属性输出：`POSITION`（必有）/ `NORMAL` / `TEX_COORD` / `COLOR` / `GENERIC` + indices
- `attributeByUniqueId` 对齐 `KHR_draco_mesh_compression` 映射
- Native：`libkmp_draco_native.so`（arm64-v8a，release ~621 KiB）
- 测试：`kmp-draco-native/testdata/tokyo_prim0.drc`（`cargo test`）+ `connectedDebugAndroidTest`

### 分发渠道

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| mavenLocal | `io.github.sofarnobug:kmp-draco:0.1.0` | **可用**（`./publish-maven.sh local`） |
| Maven Central | 同上 | **未发**（另单） |
| iOS / ohpm / npm native | — | **无**（M0 仅 Android） |

### 边界（故意不做）

- 不解 glTF/GLB；不 encode；无 point cloud；无 x86 `.so`
