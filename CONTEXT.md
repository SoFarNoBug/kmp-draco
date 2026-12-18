# CONTEXT · kmp-draco

与 Holm / Kuikly / glTF **无关**的跨端 Draco **比特流**解码原语：Kotlin 脸 + Rust（`draco-core`）内核；只把压缩几何解成属性数组。

## Language

**kmp-draco**：
独立原语库产品名与 Maven artifact（`io.github.sofarnobug:kmp-draco`）；职责仅 Draco bitstream → 分属性缓冲。
_Avoid_：holm-draco；glTF/GLB 解析器；Filament；通用网格 SDK

**Bitstream / Draco bufferView 载荷**：
`KHR_draco_mesh_compression`、裸 mesh `.drc`、或 **point cloud** `.drc` 里那一段压缩字节；本库的唯一输入形态。
_Avoid_：整个 `.gltf` / `.glb` 文件；JSON 场景图

**DecodedMesh**：
一次成功 **triangle mesh** decode 的结果：分属性数组 + indices + 可选 metadata；非交错 VBO、非不透明 native handle。
_Avoid_：Interleaved buffer；GPU buffer；glTF Accessor

**DecodedPointCloud**：
一次成功 **point cloud** decode 的结果：分属性数组 + 可选 metadata；**无** indices。
_Avoid_：把点云塞进 `DecodedMesh`（空 indices）；Gaussian 专用 SDK

**DecodeOptions**：
单次 decode 的选项：按属性语义勾选是否跳过反量化（交出整数缓冲 + transform 参数）。默认全不 skip → 属性仍为 float。
_Avoid_：全局静态开关污染其它调用方

**Decoder 双路径**：
公开入口分 `decode`（仅 mesh）与 `decodePointCloud`（仅点云）；bitstream geometry type 不符则失败。
_Avoid_：自动联合返回类型；用空 indices 伪装点云

**DracoDecodeException**：
解码失败时的显式失败信号。
_Avoid_：返回 null / 空网格并只打 log

**C ABI / wasm bridge**：
iOS·Ohos 用手写 C ABI（abi_version ≥ 2）；H5 用 wasm-bindgen；Android 保留 JNI。
_Avoid_：强制 Android 改走 C；把 Present/Session 塞进本库

## SoT

| 主题 | 路径 |
| --- | --- |
| 身份（M0） | [`docs/adr/0001-independent-rust-bitstream-android.md`](docs/adr/0001-independent-rust-bitstream-android.md) |
| 三端 decode（M1） | [`docs/adr/0002-ios-ohos-wasm-decode.md`](docs/adr/0002-ios-ohos-wasm-decode.md) |
| Decoder 半边 / 点云（0.3） | [`docs/adr/0003-decoder-parity-point-cloud-options.md`](docs/adr/0003-decoder-parity-point-cloud-options.md) |
| 路人 / 接入 | [`README.md`](README.md) · [`docs/guide.md`](docs/guide.md) |
| 维护 / 发版 | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`CHANGELOG.md`](CHANGELOG.md) |
| AI 路由 | [`AGENTS.md`](AGENTS.md) |
| 消费方（Holm） | [KuiklyHolm ADR 0017](../KuiklyHolm/docs/adr/0017-kmp-draco-under-holm-gltf.md) |

## 当前状态

- **0.3.0**（tag `0.3.0`）：点云入口 + `DecodeOptions` + metadata + `draco-core` 2.6；C ABI 2；npm 已发、ohpm 审核中；Central 待推；CocoaPods Trunk 只读
- **已发 0.2.0**（2026-11-20）：M0+M1 mesh decode + 远端分发（Central / Pod / ohpm / npm）
- 渠道 SoT → [CHANGELOG.md](CHANGELOG.md)；发版步骤 → [CONTRIBUTING.md](CONTRIBUTING.md)
