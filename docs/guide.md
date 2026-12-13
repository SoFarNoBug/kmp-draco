# kmp-draco · 接入指南

给**已决定接入**的工程同学。产品定位与最小示例见根 [README.md](../README.md)。构建 / 发版 → [开发者文档](../CONTRIBUTING.md)。

## 前置

1. **Kotlin Multiplatform**（或单端）宿主。
2. 按端打入 **native**（见下表）。只加 Maven、不链/不放 native → 链接失败或 `UnsatisfiedLinkError` / wasm not loaded。
3. 本库**只解比特流**；场景图解析、上传 GPU 由调用方负责。

## 各端依赖清单

| 端 | Kotlin | Native | 接完标准 |
|---|---|---|---|
| **Android** | `kmp-draco`（Central **0.2.0**） | AAR 内 `jniLibs/arm64-v8a/*.so`（~621 KiB） | `Draco.decode` OK |
| **iOS** | 同上（iosArm64 / iosSimulatorArm64） | CocoaPods `KmpDracoNative` **0.2.0**（trunk 已收） | 链上后 decode OK；开 **xcworkspace** |
| **Ohos** | `ohosInclude` composite → ohosArm64 | ohpm `@jlj/kmp-draco-native@0.2.0`（**已发**） | load 后 decode OK |
| **H5** | js IR | npm `@sofarnobug/kmp-draco-native@0.2.0`（**已发**） | `__kmpDraco.decode` OK |

渠道总表 → 根 [CHANGELOG.md](../CHANGELOG.md)。

```kotlin
repositories { mavenCentral() }
dependencies {
    implementation("io.github.sofarnobug:kmp-draco:0.2.0")
}
```

### iOS

```ruby
pod 'KmpDracoNative', '0.2.0'
```

必须用 `*.xcworkspace`。Kotlin framework 需能链到 vendored xcframework。

### 鸿蒙

```bash
ohpm install @jlj/kmp-draco-native@0.2.0
```

产物在包内 `src/main/`（`.so` + 头文件）。旁路开发可拷仓内 [`dist/ohos/arm64-v8a`](../kmp-draco-native/dist/ohos/arm64-v8a/)。

### H5

```bash
npm i @sofarnobug/kmp-draco-native@0.2.0
```

将 `kmp_draco_native.js` + `_bg.wasm` + `kmp_draco_glue.js` 放到可加载路径（见下方加载顺序）。

### 旁路本仓（可选）

- Gradle `includeBuild("../kmp-draco")`（路径按你的布局）
- Ohos：`includeBuild("…/kmp-draco/ohosInclude")`（KBA）

### 包体积（native）

| 产物 | 约 |
|---|---|
| Android arm64 `.so` | ~621 KiB |
| Ohos arm64 `.so` | ~564 KiB |
| H5 `_bg.wasm` | ~208 KiB |
| iOS xcframework（device+sim） | 数十 MB 级（含双切片 staticlib） |

---

## 概念

```text
ByteArray（Draco bitstream）
    │  Draco.decode（同步；调度由调用方负责）
    ▼
DecodedMesh（分属性 + indices）
```

包名：`com.jlj.kmp.draco`。

桥：

| 端 | 桥 |
|---|---|
| Android | JNI |
| iOS / Ohos | C ABI（`kmp_draco_native.h`） |
| H5 | wasm-bindgen + `window.__kmpDraco` |

---

## API

### `object Draco`

| 成员 | 说明 |
|---|---|
| `fun decode(bytes: ByteArray): DecodedMesh` | 仅 triangle mesh；默认 float。失败抛 `DracoDecodeException` |
| `fun decode(bytes, options: DecodeOptions): DecodedMesh` | 同上，可按 AttrType skip 反量化 |
| `fun decodePointCloud(bytes: ByteArray): DecodedPointCloud` | 仅 point cloud；无 indices |
| `fun decodePointCloud(bytes, options): DecodedPointCloud` | 同上 + options |

种类喂反（mesh API 收到点云字节，或反向）→ 抛错。见 ADR 0003。

### `DecodeOptions`

按 `AttrType` 勾选 skip transform（调用 `set_skip_attribute_transform`）。默认全不 skip → 与 0.2 一致。

### `DecodedMesh` / `DecodedPointCloud`

| 成员 | Mesh | PointCloud |
|---|---|---|
| `numPoints` | 有 | 有 |
| `indices` | 有 | **无** |
| `attributes` | 有 | 有 |
| `metadata` | 可选 KV | 可选 KV |
| `attributeByUniqueId` / `named` / `positions`… | 有 | 有（无 indices 相关） |

### `DecodedAttribute`

| 成员 | 说明 |
|---|---|
| `uniqueId` / `attrType` / `numComponents` / `dataType` | 元数据（`dataType` 对齐 Draco DataType 码） |
| `values: FloatArray` | 默认路径浮点缓冲；skip 时可能为空 |
| `rawValues: IntArray` | skip 时整数缓冲；默认路径为空 |
| `transform` | skip 且有 transform 时：type / bits / min / range |
| `metadata` | 该 uniqueId 的可选 KV |

### `DecodedMesh.AttrType`

`POSITION=0` · `NORMAL=1` · `COLOR=2` · `TEX_COORD=3` · `GENERIC=4`

### `DracoDecodeException`

空缓冲、种类不符、无 POSITION、H5 wasm 未加载等显式失败。

### 示例

```kotlin
val mesh = Draco.decode(dracoBytes)
val pos = mesh.positions
val nrm = mesh.attributeByUniqueId(1) // 用 extension 里的 uniqueId

val cloud = Draco.decodePointCloud(pcBytes)
val opts = DecodeOptions(skipTransformAttrTypes = intArrayOf(DecodedMesh.AttrType.POSITION))
val rawMesh = Draco.decode(dracoBytes, opts)
```

### H5 加载顺序

1. `<script src="kmp_draco_native.js">`
2. `<script src="kmp_draco_glue.js">`
3. `await wasm_bindgen(wasmUrlOrBytes)`
4. Kotlin `Draco.decode` 或 `__kmpDraco.decode(u8)`

---

## 避坑

1. **x86 模拟器**：无对应 ABI。
2. **整包 GLB / glTF**：须先取 Draco bufferView。
3. **多 UV**：用 `attributeByUniqueId`，勿依赖 `texCoords`。
4. **大资产**：同步 decode；勿堵 UI 线程。
5. **iOS/Ohos**：只编 Kotlin 不链 `.a`/`.so` → 链接期失败。
6. **H5**：未 init wasm → `DracoDecodeException("… wasm not loaded")`。

---

## 仓库指路

| 路径 | 职责 |
|---|---|
| [`kmp-draco/`](../kmp-draco/) | Kotlin 模块 |
| [`kmp-draco-native/`](../kmp-draco-native/) | Rust + 四脚本 + `dist/` |
| [`ohosInclude/`](../ohosInclude/) | Ohos KBA composite |
| [ADR 0001](adr/0001-independent-rust-bitstream-android.md) / [0002](adr/0002-ios-ohos-wasm-decode.md) / [0003](adr/0003-decoder-parity-point-cloud-options.md) | 决策 |
