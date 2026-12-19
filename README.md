# kmp-draco

**分属性数组 ↔ Draco 比特流（编解码）。**

Kotlin Multiplatform 的 **Draco bitstream** 原语：业务侧同一套 Kotlin API，底层是 Rust [`draco-core`](https://crates.io/crates/draco-core)。  
**不是** glTF / GLB 加载器，**不**产出 GPU buffer。

你可以用它：

- 把 `KHR_draco_mesh_compression` 的 bufferView 字节（或裸 `.drc`）**解**成 POSITION / NORMAL / UV / COLOR + indices
- 把分属性数组 **编**回 `.drc`（mesh / point cloud / keyframe animation）
- 在自己的网格管线里按 `uniqueId` 对齐 extension 属性映射

| | |
|---|---|
| Maven | `io.github.sofarnobug:kmp-draco:**0.4.0**`（0.2 / 0.3 Central 已发；0.4 见 [CHANGELOG](CHANGELOG.md) 渠道表） |
| Native | Android `.so`（AAR）· iOS xcframework（Trunk 只读 → git tag）· ohpm / npm **0.4.0**（ABI **3**） |
| 语言 | Kotlin Multiplatform 脸 + Rust / `draco-core` |
| License | Apache-2.0（对齐 `draco-core`） |

> **路人读本页。** 完整接入 / API 全表 → [docs/guide.md](docs/guide.md)。构建 / 发版 / 渠道 → [开发者文档](CONTRIBUTING.md) · [CHANGELOG](CHANGELOG.md)。

---

## 为什么是独立仓？

Draco 是**压缩几何格式**：输入是一段比特流，输出是 CPU 侧属性数组。把它和场景图解析、GPU Present 捆在同一库里会糊边界。  
本仓只做一件事——**bitstream ↔ 分属性缓冲**；形态是独立仓 + Kotlin 脸 + Rust 内核。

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

## 本库交到哪一步？

| 场景 | 状态 | 说明 |
|---|---|---|
| Mesh / PC / animation **decode + encode** | **0.4.0** | `Draco.mesh` / `pointCloud` / `animation`（ADR 0004） |
| `DecodeOptions` / `EncodeOptions` / metadata | **0.4.0** | 共用 options；默认 float decode；encode 仅 float `values` |
| `KHR_draco` uniqueId 属性查找 | **已有** | `attributeByUniqueId` |
| Android / iOS / Ohos / H5 | **ABI 3 native** | 0.4 Kotlin **不可**配 ABI 2 旧产物 |
| 渠道（Central / ohpm / npm / git tag） | 见 CHANGELOG | CocoaPods Trunk 只读 |
| 交错 VBO / 解析 glTF | **非目标** | ADR 0001 / 0004 |

---

## 最小接入

```kotlin
dependencies {
    implementation("io.github.sofarnobug:kmp-draco:0.4.0")
    // Central 未到前：mavenLocal() 或 includeBuild("../kmp-draco")
}
```

```kotlin
val mesh = Draco.mesh.decode(dracoBytes)
val pos = mesh.positions
val cloud = Draco.pointCloud.decode(pcBytes)
val again = Draco.mesh.encode(mesh)
val anim = Draco.animation.decode(animBytes)
```

**0.3 → 0.4 迁移（BREAKING）**：删除顶层 `Draco.decode` / `decodePointCloud` 与 `DracoDecodeException`；改为 `Draco.mesh|pointCloud|animation` + `DracoException`。细节 → [docs/guide.md](docs/guide.md#从-03-迁移到-04)。

**各端还须带 native**（步骤与避坑 → [docs/guide.md](docs/guide.md)）：

| 端 | 怎么带 |
|---|---|
| Android | AAR 已含 `jniLibs/arm64-v8a` |
| iOS | git tag `0.4.0` + xcframework（CocoaPods Trunk 只读） |
| Ohos | `ohpm install @jlj/kmp-draco-native@0.4.0` |
| H5 | `npm i @sofarnobug/kmp-draco-native@0.4.0`（或拷贝 js + wasm + glue） |

旁路开发：Gradle `includeBuild` 本仓；Ohos 用 [`ohosInclude/`](ohosInclude/)。**勿**在未迁移旧 API 的宿主上默认 `includeBuild` 0.4 分支。

---

## 常见问题（路人）

**Q. 能直接丢整个 `.glb` 吗？**  
A. 不能。先取出 Draco bufferView 字节，再 `Draco.mesh.decode`。

**Q. 多套 UV 用哪个 API？**  
A. `attributeByUniqueId`；不要依赖 `texCoords`（只取首个 `TEX_COORD`）。

**Q. encode 能吃 skip-transform 的 `rawValues` 吗？**  
A. 当前不能；encode 只走 float `values`。见 guide。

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
