# ADR 0003: Decoder 半边对齐 · 点云进语言 · DecodeOptions · ABI 2

- Status: Accepted（顶层 `decode` / `decodePointCloud` 入口形态被 [ADR 0004](0004-draco-core-encode-align-api-namespaces.md) 取代；decode 语义 / 结果类型 / Options 仍有效）
- Date: 2026-12-14

## Context

0.2.0 只承诺 triangle mesh：`Draco.decode` → `DecodedMesh`，属性一律 `read_f32s`，无 metadata。`CONTEXT` 写明 point cloud 非本库语言。要对齐 `draco-core` 的 **decoder 半边**（仍不做 encode / glTF），需把点云、可选跳过反量化、metadata 收进公开面；C/JNI/wasm 同步加字段。

审讯（2026-12-14）定案：点云正式进语言；`decode` 与 `decodePointCloud` 分入口、种类喂反 fail-loud；默认仍 float；`DecodeOptions` 按 AttrType skip transform；结果带可选 metadata；Maven `0.3.0`、C ABI `2`；本波不上渠道。

## Decision

1. **双路径解码**：`Draco.decode` 只接受 triangular mesh bitstream；`Draco.decodePointCloud` 只接受 point cloud。Header geometry type（byte[7]）不符 → `DracoDecodeException`。禁止把点云伪装成空 indices 的 mesh。
2. **`DecodedPointCloud`**：`numPoints` + 分属性 + 可选 metadata；无 indices。
3. **`DecodeOptions`**：按 `AttrType` 勾选 `set_skip_attribute_transform`；无参重载保持 0.2 float 行为。Skip 时该属性交出整数缓冲 + transform 参数（量化 bits / min / range 等），`values` 可为空。
4. **Metadata**：geometry 级 + 按 attribute uniqueId；扁平字符串 KV（可读则 string，否则 hex）；无则空。
5. **内核**：`draco-core` `2.6.x`，features：`decoder` + `point_cloud_decode` + `edgebreaker_valence_decode` + `legacy_bitstream_decode`（仍无 encoder）。
6. **ABI**：`kmp_draco_abi_version() == 2`；旧 `kmp_draco_decode` 默认 float 语义不变；新增 PC decode / options / 属性扩展 getters。
7. **本波不上架** Central / Pod / ohpm / npm；渠道另单。

## Consequences

- 须改 `CONTEXT`：废「point cloud 非本库语言」；新增 `DecodedPointCloud` / `DecodeOptions`。
- Holm `holm-gltf` 仍只调 `decode`；不受影响，除非另单接 PC。
- 原生四端须重编；未升 ABI 的旧 `.so` 与新 Kotlin 脸不兼容。

## Relates

- [ADR 0001](0001-independent-rust-bitstream-android.md) · [ADR 0002](0002-ios-ohos-wasm-decode.md)
- 根 [CONTEXT.md](../../CONTEXT.md) · [CHANGELOG.md](../../CHANGELOG.md)
