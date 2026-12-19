package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: 平台编解码实现钩子（Android JNI；iOS/Ohos C ABI；JS wasm）。ADR 0004。
 */
internal expect object DracoPlatform {
    fun decodeMesh(bytes: ByteArray, options: DecodeOptions): DecodedMesh
    fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud
    fun decodeAnimation(bytes: ByteArray, options: DecodeOptions): DecodedAnimation

    fun encodeMesh(mesh: DecodedMesh, options: EncodeOptions): ByteArray
    fun encodePointCloud(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray
    fun encodeAnimation(animation: DecodedAnimation, options: EncodeOptions): ByteArray
}
