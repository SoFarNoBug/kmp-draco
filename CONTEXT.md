# CONTEXT · kmp-draco

与 Holm / Kuikly / glTF **无关**的跨端 Draco **比特流**原语：Kotlin 脸 + Rust（`draco-core`）内核；在 **分属性数组** 与 **`.drc` 字节**之间做编解码（对齐 `draco-core` 默认可编可解能力，不做容器格式）。

## Language

**kmp-draco**：
独立原语库产品名与 Maven artifact（`io.github.sofarnobug:kmp-draco`）；职责是 Draco bitstream ↔ 分属性缓冲（mesh / 点云 / 关键帧动画）。
_Avoid_：holm-draco；glTF/GLB 解析器；Filament；通用网格 SDK；Google C++ Draco 内核

**Bitstream / Draco bufferView 载荷**：
`KHR_draco_mesh_compression`、裸 mesh / point cloud / keyframe animation `.drc` 里那一段压缩字节；本库编解码的唯一字节形态。
_Avoid_：整个 `.gltf` / `.glb` 文件；JSON 场景图；`draco-io` 容器

**DecodedMesh**：
一次成功 **triangle mesh** decode 的结果：分属性数组 + indices + 可选 metadata；亦是 mesh encode 的输入形状。
_Avoid_：Interleaved buffer；GPU buffer；glTF Accessor；公开 `draco-core` Mesh 句柄

**DecodedPointCloud**：
一次成功 **point cloud** decode 的结果：分属性数组 + 可选 metadata；**无** indices；亦是点云 encode 的输入形状。
_Avoid_：把点云塞进 `DecodedMesh`（空 indices）；Gaussian 专用 SDK

**DecodedAnimation**：
一次成功 **keyframe animation** decode 的结果：帧数、时间戳数组、若干动画轨（每轨为属性数组）+ 可选 metadata；亦是动画 encode 的输入形状。
_Avoid_：把动画伪装成普通 `DecodedPointCloud` 让调用方猜语义

**DecodeOptions**：
单次 decode 的选项：按属性语义勾选是否跳过反量化（交出整数缓冲 + transform 参数）。默认全不 skip → 属性仍为 float。
_Avoid_：全局静态开关污染其它调用方

**EncodeOptions**：
单次 encode 的共用选项：对齐 `draco-core` `EncoderOptions` 常用旋钮（压缩等级/速度、按属性量化、预测、空间排序等）；mesh / 点云 / 动画共用一份类型，用不到的字段忽略。
**当前实现**：写入 bitstream 只取属性的 float `values`（`DataType::Float32`）；`rawValues` / 非 float `dataType` 不进 encode。
_Avoid_：三套互不相干的 options 类型；把字符串 key 袋直接暴露成唯一公开 API；假定 skip-transform 整数路径可无损往返 encode

**几何命名空间入口**：
公开 API 按几何分：`Draco.mesh` / `Draco.pointCloud` / `Draco.animation`，下各有 `decode` / `encode`；bitstream 种类不符则失败。
_Avoid_：顶层 `Draco.decode` / `decodePointCloud`（0.4 已删）；自动联合返回类型；用空 indices 伪装点云

**DracoException**：
编解码失败时的显式失败信号（统一异常）。
_Avoid_：`DracoDecodeException`（0.4 已删）；返回 null / 空几何并只打 log

**C ABI / wasm bridge**：
iOS·Ohos 用手写 C ABI（0.4 起 `kmp_draco_abi_version() == 3`）；H5 用 wasm-bindgen；Android 保留 JNI。
_Avoid_：强制 Android 改走 C；把 Present/Session 塞进本库；ABI 2 的旧 native 配 0.4 Kotlin 脸

## SoT

| 主题 | 路径 |
| --- | --- |
| 身份（M0） | [`docs/adr/0001-independent-rust-bitstream-android.md`](docs/adr/0001-independent-rust-bitstream-android.md)（encode 禁令已被 0004 取代） |
| 三端 bridge（M1） | [`docs/adr/0002-ios-ohos-wasm-decode.md`](docs/adr/0002-ios-ohos-wasm-decode.md) |
| Decoder 半边 / 点云（0.3） | [`docs/adr/0003-decoder-parity-point-cloud-options.md`](docs/adr/0003-decoder-parity-point-cloud-options.md)（入口形态 → 0004） |
| 编解码对齐 · 入口重整（0.4） | [`docs/adr/0004-draco-core-encode-align-api-namespaces.md`](docs/adr/0004-draco-core-encode-align-api-namespaces.md) |
| 路人 / 接入 | [`README.md`](README.md) · [`docs/guide.md`](docs/guide.md) |
| 维护 / 发版 | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`CHANGELOG.md`](CHANGELOG.md) |
| AI 路由 | [`AGENTS.md`](AGENTS.md) |
| 消费方（Holm） | [KuiklyHolm ADR 0017](../KuiklyHolm/docs/adr/0017-kmp-draco-under-holm-gltf.md)（跟 0.4 API **另单**） |

## 当前状态

- **0.4.0（实现完成 · 待渠道上架）**：公开 encode + 动画 + `Draco.mesh|pointCloud|animation`；`EncodeOptions` / `DecodedAnimation` / `DracoException`；C/JNI/wasm **ABI 3**；四端 native 已重编；Android instrumented encode↔decode 已过。渠道状态 → [CHANGELOG.md](CHANGELOG.md)。消费方（含 Holm）**另单**迁移，不绑本仓发版。
- **已发 0.3.0**（tag `0.3.0`）：点云 decode + `DecodeOptions` + metadata；C ABI 2；Central / npm 已发；ohpm 已提交；CocoaPods Trunk 只读
- **已发 0.2.0**（2026-11-20）：M0+M1 mesh decode + 远端分发
- 发版步骤 → [CONTRIBUTING.md](CONTRIBUTING.md)
