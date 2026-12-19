# ADR 0004: 对齐 draco-core 默认可编可解 · 几何命名空间 API · 0.4 / ABI 3

- Status: Accepted
- Date: 2026-12-18
- Supersedes: ADR 0001「公开 API 不暴露 encode」；ADR 0003 的顶层 `decode` / `decodePointCloud` 入口形态（decode 语义与结果类型仍有效）

## Context

0.3.0 已对齐 `draco-core` 的 **decoder 半边**（mesh / 点云 decode、`DecodeOptions`、metadata、ABI 2）。产品下一目标是公开面覆盖 `draco-core` **默认 feature 下的可编可解能力**（仍不做 glTF / `draco-io`）。审讯（2026-12-18）定案：公开 encode；I/O 保持分属性数组；关键帧动画进语言；入口按几何命名空间重整；旧顶层 decode 在 0.4 删除；渠道等全齐再发。

## Decision

1. **能力范围**：公开 mesh / point cloud / keyframe animation 的 **decode + encode**；内核打开与 `draco-core` default 对应的 encode 相关 feature。不做 glTF/OBJ 等容器，不做公开 Mesh 句柄 API。
2. **I/O 形态**：与 0.3 一致——**分属性数组（+ mesh indices）↔ `ByteArray`（`.drc`）**；动画用 `DecodedAnimation`（帧数、时间戳、多轨属性数组）。
3. **入口**：`Draco.mesh` / `Draco.pointCloud` / `Draco.animation` 下成对 `decode` / `encode`。0.4 **删除** `Draco.decode` / `decodePointCloud`；消费方自行迁移（Holm **另单**跟调用，不绑本波发版）。
4. **Options**：保留 `DecodeOptions`；新增共用 `EncodeOptions`（对齐 `EncoderOptions` 常用旋钮：压缩等级/速度、按属性量化、预测、空间排序等）；三类 encode 共用，用不到的字段忽略。
5. **失败**：统一 `DracoException`；删除 `DracoDecodeException` 之名。
6. **版本**：目标 **0.4.0**；C ABI **`kmp_draco_abi_version() == 3`**。分步里程碑同属 0.4 轨道；**全部齐后**才 tag / 上架 Central·npm·ohpm 等。
7. **结果类型**：`DecodedMesh` / `DecodedPointCloud` 字段语义尽量保持；大扫除主要在入口命名，不顺带改行为默认值。

## Consequences

- `CONTEXT` / guide / README 已对齐：废「公开不 encode」；新增 `DecodedAnimation` / `EncodeOptions` / 几何命名空间 / `DracoException`。
- 体积与四端原生产物因 encoder 增大；Android/iOS/Ohos/Wasm 须 ABI 3 重编（已落实于 0.4 产物）。
- **Encode 实现约束（当前）**：仅 float `values` 进 bitstream；`rawValues` 不进 encode（文档已标明；非本 ADR 否定项，属实现收窄）。
- Holm ADR 0017 消费方须跟 0.4 入口与异常改名——**另单**迁移；本仓 0.4 发版不依赖 Holm 合入。
- CocoaPods Trunk 仍只读；iOS 继续 git tag / 后续 SPM，与本 ADR 能力范围无关。
- `DecodedAttribute.fromNative` 供 JNI 调用须 `@JvmStatic`（Companion 非 static 会导致 CheckJNI abort）。

## Relates

- [ADR 0001](0001-independent-rust-bitstream-android.md) · [0002](0002-ios-ohos-wasm-decode.md) · [0003](0003-decoder-parity-point-cloud-options.md)
- 根 [CONTEXT.md](../../CONTEXT.md) · [CHANGELOG.md](../../CHANGELOG.md)
