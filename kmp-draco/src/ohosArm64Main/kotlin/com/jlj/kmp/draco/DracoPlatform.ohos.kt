package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/19
 * @Author: jlj
 * @Description: Ohos cinterop → libkmp_draco_native.so（App 须放入 libs/arm64-v8a）。
 */
internal actual object DracoPlatform {
    actual fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
        decodeViaCAbi(bytes, options)

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
        decodePointCloudViaCAbi(bytes, options)
}
