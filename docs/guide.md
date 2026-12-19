# kmp-draco · 接入指南

给**已决定接入**的工程同学。产品定位与最小示例见根 [README.md](../README.md)。构建 / 发版 → [开发者文档](../CONTRIBUTING.md)。

## 前置

1. **Kotlin Multiplatform**（或单端）宿主。
2. 按端打入 **native**（见下表）。只加 Maven、不链/不放 native → 链接失败或 `UnsatisfiedLinkError` / wasm not loaded。
3. 本库**只做比特流编解码**；场景图解析、上传 GPU 由调用方负责。
4. **0.4 起 C/JNI/wasm ABI = 3**：旧 ABI 2 的 `.so` / xcframework / wasm **不能**配 0.4 Kotlin 脸。

## 从 0.3 迁移到 0.4

| 0.3 | 0.4 |
|---|---|
| `Draco.decode(bytes)` | `Draco.mesh.decode(bytes)` |
| `Draco.decodePointCloud(bytes)` | `Draco.pointCloud.decode(bytes)` |
| `DracoDecodeException` | `DracoException` |
| ABI 2 native | **必须**换 ABI 3 native（四端重编产物） |
| — | 新增 `Draco.mesh|pointCloud|animation.encode`、`Draco.animation`、`EncodeOptions`、`DecodedAnimation` |

消费方（含 Holm `holm-gltf`）自行改调用；本仓发版**不**要求 Holm 同波合入。未迁移宿主勿 `includeBuild` 本仓 0.4 分支。

## 各端依赖清单

| 端 | Kotlin | Native | 接完标准 |
|---|---|---|---|
| **Android** | `kmp-draco` **0.4.0** | AAR 内 `jniLibs/arm64-v8a/*.so`（~1.4 MiB，含 encoder） | `Draco.mesh.decode` / `encode` OK |
| **iOS** | 同上（iosArm64 / iosSimulatorArm64） | Pod `KmpDracoNative` → GitHub tag `0.4.0`（仓内 xcframework） | 链上后编解码 OK；开 **xcworkspace** |
| **Ohos** | `ohosInclude` composite → ohosArm64 | ohpm `@jlj/kmp-draco-native@0.4.0` | load 后编解码 OK |
| **H5** | js IR | npm `@sofarnobug/kmp-draco-native@0.4.0` | `__kmpDraco.decodeMesh` / `encodeMesh` OK |

渠道总表 → 根 [CHANGELOG.md](../CHANGELOG.md)。

```kotlin
repositories { mavenCentral() /* 或 mavenLocal() */ }
dependencies {
    implementation("io.github.sofarnobug:kmp-draco:0.4.0")
}
```

### iOS

iOS 要 **两件依赖**（缺一不可）：

1. **Kotlin 脸**（与其它端相同）：`io.github.sofarnobug:kmp-draco:0.4.0`（Maven Central）
2. **Native**：CocoaPods 指本仓 git tag（不要用 `pod search` / Trunk 上的旧版）

```ruby
pod 'KmpDracoNative', :git => 'https://github.com/SoFarNoBug/kmp-draco.git', :tag => '0.4.0'
```

```bash
pod install
```

用 **`*.xcworkspace`** 打开工程（不要只开 `.xcodeproj`）。  
这条 Pod 会带上仓内 `kmp-draco-native/dist/ios/KmpDracoNative.xcframework`；Kotlin framework 链接时必须能解析到它的 C 符号，否则链接失败。

> 说明：CocoaPods 官方 Trunk 已不再收新版；**正确做法就是上面的 `:git` + `:tag`**，不是「搜 Pod 名安装」。SPM 尚未提供。

### 鸿蒙

```bash
ohpm install @jlj/kmp-draco-native@0.4.0
```

产物在包内 `src/main/`（`.so` + 头文件）。旁路开发可拷仓内 [`dist/ohos/arm64-v8a`](../kmp-draco-native/dist/ohos/arm64-v8a/)。

### H5

```bash
npm i @sofarnobug/kmp-draco-native@0.4.0
```

将 `kmp_draco_native.js` + `_bg.wasm` + `kmp_draco_glue.js` 放到可加载路径（见下方加载顺序）。

### 旁路本仓（可选）

- Gradle `includeBuild("../kmp-draco")`（路径按你的布局；宿主须已迁到 0.4 API）
- Ohos：`includeBuild("…/kmp-draco/ohosInclude")`（KBA）

### 包体积（native · 0.4 含 encoder）

| 产物 | 约 |
|---|---|
| Android arm64 `.so` | ~1.4 MiB |
| Ohos arm64 `.so` | ~1.3 MiB |
| H5 `_bg.wasm` | ~620 KiB |
| iOS xcframework（device+sim） | 数十 MB 级（含双切片 staticlib） |

---

## 概念

```text
ByteArray（.drc bitstream）
    │  Draco.mesh / pointCloud / animation
    │  .decode / .encode（同步；调度由调用方负责）
    ▼
DecodedMesh / DecodedPointCloud / DecodedAnimation
```

包名：`com.jlj.kmp.draco`。

桥：

| 端 | 桥 |
|---|---|
| Android | JNI |
| iOS / Ohos | C ABI 3（`kmp_draco_native.h`） |
| H5 | wasm-bindgen + `window.__kmpDraco` |

---

## API

### `object Draco`

| 成员 | 说明 |
|---|---|
| `Draco.mesh.decode(bytes)` / `decode(bytes, DecodeOptions)` | 仅 triangle mesh |
| `Draco.mesh.encode(mesh, EncodeOptions = DEFAULT)` | → `.drc` 字节 |
| `Draco.pointCloud.decode` / `encode` | 仅 point cloud；无 indices |
| `Draco.animation.decode` / `encode` | keyframe animation → `DecodedAnimation` |

种类喂反（mesh API 收到点云字节，或反向）→ 抛错。见 ADR 0003 / 0004。

### `DecodeOptions` / `EncodeOptions`

- `DecodeOptions`：按 `AttrType` 勾选 skip transform。默认全不 skip → float。
- `EncodeOptions`：压缩等级/速度、全局与按属性量化、预测、空间排序等；三类 encode 共用。
- **Encode 当前仅 float `values` 路径**：写入 bitstream 时按 `DataType::Float32` 取 `DecodedAttribute.values`；`rawValues` / 非 float `dataType` **不**进 encode。整数 skip-transform 属性若要往返，须先以 float 路径 decode，或自行还原到 `values` 再 encode。

### `DecodedMesh` / `DecodedPointCloud` / `DecodedAnimation`

| 成员 | Mesh | PointCloud | Animation |
|---|---|---|---|
| `numPoints` / `numFrames` | numPoints | numPoints | numFrames |
| `indices` | 有 | **无** | **无** |
| `timestamps` / `tracks` | — | — | 有 |
| `attributes` | 有 | 有 | tracks |
| `metadata` | 可选 | 可选 | 可选 |
| `attributeByUniqueId` / `named` / `positions`… | 有 | 有 | — |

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

### `DracoException`

空缓冲、种类不符、无 POSITION、H5 wasm 未加载、encode 失败等显式失败。

### 示例

```kotlin
val mesh = Draco.mesh.decode(dracoBytes)
val pos = mesh.positions
val nrm = mesh.attributeByUniqueId(1)

val cloud = Draco.pointCloud.decode(pcBytes)
val opts = DecodeOptions(skipTransformAttrTypes = intArrayOf(DecodedMesh.AttrType.POSITION))
val rawMesh = Draco.mesh.decode(dracoBytes, opts)

val encoded = Draco.mesh.encode(mesh, EncodeOptions(compressionLevel = 7))
val anim = Draco.animation.decode(animBytes)
val animBytes2 = Draco.animation.encode(anim)
```

### H5 加载顺序

1. `<script src="kmp_draco_native.js">`
2. `<script src="kmp_draco_glue.js">`
3. `await wasm_bindgen(wasmUrlOrBytes)`
4. Kotlin `Draco.mesh.decode` / `encode`，或 `__kmpDraco.decodeMesh` / `encodeMesh`（及 PC / animation 对应入口）
5. 可选：`__kmpDraco.abiVersion()` 应为 **3**

---

## 避坑

1. **x86 模拟器**：无对应 ABI。
2. **整包 GLB / glTF**：须先取 Draco bufferView。
3. **多 UV**：用 `attributeByUniqueId`，勿依赖 `texCoords`。
4. **ABI 混用**：0.4 Kotlin + 0.3 native → 未定义行为 / 符号缺失。
5. **iOS**：未链 xcframework → 链接失败。
6. **H5**：未 init wasm → `DracoException("… wasm not loaded")`。
7. **encode + rawValues**：只填 `rawValues`、空 `values` → encode 失败或语义收窄；见上方 Encode 仅 float 说明。
8. **旁路 0.4 进未迁移宿主**：`includeBuild` 本分支会与旧 `Draco.decode` 脸冲突；Holm 等消费方另单跟 API 后再抬依赖。
9. **Android JNI 工厂**：`DecodedAttribute.fromNative` 须 `@JvmStatic`（库内已修）；自写 JNI 勿漏。
