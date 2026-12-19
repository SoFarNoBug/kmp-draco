# kmp-draco

**一句话**：把 Draco 压缩过的几何数据，在手机 / 网页上**解成（或压回）顶点坐标、法线、UV 这类数组**。

你手里如果是「一坨 `.drc` / glTF 里 KHR_draco 抽出来的字节」，想变成 Kotlin 里能用的 `FloatArray`（再自己画、自己上传 GPU）——用本库。  
**不是**「丢一个 `.glb` 就能出画面」的 3D 引擎或 glTF 加载器。

## 典型场景（适用）

| 场景 | 你怎么用 |
|---|---|
| App / 小游戏要显示 **Draco 压缩网格** | 先自己从 glTF/GLB 取出 Draco bufferView，再 `Draco.mesh.decode` → 得到 positions / indices / UV… |
| 点云、关键帧动画也是 Draco 包的 | `Draco.pointCloud` / `Draco.animation` 编解码 |
| 服务端或工具链要 **再压一版 `.drc`** | `Draco.mesh.encode`（或 PC / animation）把数组压回字节 |
| KMP 四端同一套 API | Android / iOS / 鸿蒙 / H5，业务只写 Kotlin |

## 不适合（请换别的库）

| 需求 | 本库做不到 |
|---|---|
| 直接打开整包 `.glb` / `.gltf` | 要自己解析容器，或找 glTF 加载器 |
| 一键渲染 / 上 GPU / Three.js 场景 | 只交 CPU 侧数组，Present 自己接 |
| 当通用网格编辑 / CAD SDK | 只管 Draco 比特流 ↔ 分属性数组 |

## 30 秒上手

```kotlin
implementation("io.github.sofarnobug:kmp-draco:0.4.0")

val mesh = Draco.mesh.decode(dracoBytes)   // 压缩字节 → 数组
val pos = mesh.positions
val again = Draco.mesh.encode(mesh)      // 数组 → 压缩字节（可选）
```

各端还要带上对应 native（AAR 已含 Android so；iOS / Ohos / H5 见下方）。完整步骤 → [docs/guide.md](docs/guide.md)。

| | |
|---|---|
| Maven | `io.github.sofarnobug:kmp-draco:**0.4.0**`（Central 已发） |
| Native | Android AAR · iOS Pod（GitHub tag）· npm / ohpm **0.4.0**（ABI **3**） |
| 实现 | Kotlin Multiplatform + Rust [`draco-core`](https://crates.io/crates/draco-core) |
| License | Apache-2.0 |

> 接入 / API → [guide](docs/guide.md)。构建发版 → [CONTRIBUTING](CONTRIBUTING.md) · [CHANGELOG](CHANGELOG.md)。

---

## 为什么是独立仓？

Draco 只是**压缩格式**：进是字节，出是 CPU 数组。和「解析整包 glTF」「画到屏幕」拆开，边界才清楚。  
本仓只做 **bitstream ↔ 分属性缓冲**；形态是独立仓 + Kotlin 脸 + Rust 内核。

```text
你的 KMP / App
    │  Kotlin API（com.jlj.kmp.draco）
    ▼
kmp-draco
    │  Android JNI · iOS/Ohos C ABI · H5 wasm-bindgen
    ▼
kmp_draco_native（Rust + draco-core encoder/decoder）
    ├─ Android ──► libkmp_draco_native.so（arm64-v8a）
    ├─ iOS ──────► KmpDracoNative.xcframework
    ├─ Ohos ─────► libkmp_draco_native.so（arm64-v8a）
    └─ H5 ───────► kmp_draco_native.js + _bg.wasm
```

---

## 代码架构

```mermaid
flowchart TB
  subgraph app [调用方]
    App[KMP / App]
  end

  subgraph kotlinFace ["kmp-draco · Kotlin 脸"]
    Draco["Draco.mesh / pointCloud / animation"]
    Types["Decoded* · EncodeOptions · DracoException"]
    Expect["DracoPlatform expect"]
    Draco --> Types
    Draco --> Expect
  end

  subgraph actuals [平台 actual]
    And["androidMain · JNI"]
    Ios["iosMain + nativeMain · cinterop"]
    Ohos["ohosArm64Main · cinterop"]
    Js["jsMain · window.__kmpDraco"]
  end

  subgraph rust ["kmp-draco-native · Rust"]
    Bridge["android_jni / c_api / wasm_exports"]
    Dec["decode.rs"]
    Enc["encode.rs"]
    Core["draco-core 2.6"]
    Bridge --> Dec
    Bridge --> Enc
    Dec --> Core
    Enc --> Core
  end

  App --> Draco
  Expect --> And
  Expect --> Ios
  Expect --> Ohos
  Expect --> Js
  And --> Bridge
  Ios --> Bridge
  Ohos --> Bridge
  Js --> Bridge
```

| 层 | 主要落点 |
|---|---|
| 公开 API | `Draco.kt` · `DecodedMesh` / `PointCloud` / `Animation` · `EncodeOptions` · `DracoException` |
| 平台分流 | `DracoPlatform` expect → `androidMain` / `iosMain`+`nativeMain` / `ohosArm64Main` / `jsMain` |
| Native 编解码 | `decode.rs` · `encode.rs`（encode 当前仅 float `values`） |
| 桥 | `android_jni.rs` · `c_api.rs` + `kmp_draco_native.h`（ABI 3）· `wasm_exports.rs` |

更细的源码集表 → [`kmp-draco/README.md`](kmp-draco/README.md)；Rust 职责 → [`kmp-draco-native/README.md`](kmp-draco-native/README.md)；仓库目录 → [CONTRIBUTING.md](CONTRIBUTING.md#仓库布局)。

---

## 本库交到哪一步？

| 场景 | 状态 | 说明 |
|---|---|---|
| Mesh / PC / animation **decode + encode** | **0.4.0** | `Draco.mesh` / `pointCloud` / `animation`（ADR 0004） |
| `DecodeOptions` / `EncodeOptions` / metadata | **0.4.0** | 共用 options；默认 float decode；encode 仅 float `values` |
| `KHR_draco` uniqueId 属性查找 | **已有** | `attributeByUniqueId` |
| Android / iOS / Ohos / H5 | **ABI 3 native** | 0.4 Kotlin **不可**配 ABI 2 旧产物 |
| 渠道（Central / ohpm / npm / iOS git tag） | **0.4.0：Central / npm 已发 · ohpm 审核中 · iOS 用 Pod `:git`+`:tag`** | 见 [CHANGELOG](CHANGELOG.md) |
| 交错 VBO / 解析 glTF | **非目标** | ADR 0001 / 0004 |

---

## 各端怎么带 native

示例代码见上方「30 秒上手」。**只加 Maven、不带 native → 跑不起来。**

| 端 | 怎么带 |
|---|---|
| Android | AAR 已含 `jniLibs/arm64-v8a`（只加 Maven 即可） |
| iOS | **两件都要**：① Maven `kmp-draco:0.4.0` ② Pod 指本仓 tag（见下） |
| Ohos | `ohpm install @jlj/kmp-draco-native@0.4.0` |
| H5 | `npm i @sofarnobug/kmp-draco-native@0.4.0`（或拷贝 js + wasm + glue） |

**iOS（0.4.0）** — Podfile：

```ruby
pod 'KmpDracoNative', :git => 'https://github.com/SoFarNoBug/kmp-draco.git', :tag => '0.4.0'
```

然后 `pod install`，用 **`*.xcworkspace`** 打开工程。Kotlin 脸走 Maven；native 由这条 Pod 链上仓内 `KmpDracoNative.xcframework`。详情与避坑 → [guide · iOS](docs/guide.md#ios)。

旁路：`includeBuild` 本仓；Ohos 用 [`ohosInclude/`](ohosInclude/)。未迁 0.4 API 的宿主勿默认 `includeBuild` 本分支。

**0.3 → 0.4（BREAKING）**：删顶层 `Draco.decode` / `decodePointCloud` 与 `DracoDecodeException` → `Draco.mesh|pointCloud|animation` + `DracoException`。→ [迁移表](docs/guide.md#从-03-迁移到-04)。

---

## 常见问题（路人）

**Q. 能直接丢整个 `.glb` 吗？**  
A. 不能。先取出 Draco bufferView 字节，再 `Draco.mesh.decode`。

**Q. 多套 UV 用哪个 API？**  
A. `attributeByUniqueId`；不要依赖 `texCoords`（只取首个 `TEX_COORD`）。

**Q. encode 能吃 skip-transform 的 `rawValues` 吗？**  
A. 当前不能；encode 只走 float `values`。见 guide。

**Q. iOS 只加 Maven 够吗？**  
A. 不够。还要 Pod：`KmpDracoNative` 指本仓 tag `0.4.0`（见上方「各端怎么带 native」）。

**Q. 详细接入、API 表、避坑去哪看？**  
A. → [docs/guide.md](docs/guide.md)。编 Rust / 发版 → [开发者文档](CONTRIBUTING.md)。

---

## 仓库指路

| 文档 | 给谁 |
|---|---|
| [docs/guide.md](docs/guide.md) | 接入工程 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 维护本仓 |
| [CHANGELOG.md](CHANGELOG.md) | 版本与渠道 |
| [CONTEXT.md](CONTEXT.md) | 领域语言 |
| [docs/adr/](docs/adr/) | 决策记录 |
| [`kmp-draco/`](kmp-draco/) | Kotlin 模块说明 |
| [`kmp-draco-native/`](kmp-draco-native/) | Rust 内核说明 |

## License

Apache-2.0.
