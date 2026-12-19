package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/19
 * @Author: jlj
 * @Description: iOS cinterop → libkmp_draco_native（App 须链 KmpDracoNative.xcframework）。
 */
internal actual object DracoPlatform {
    actual fun decodeMesh(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
        decodeMeshViaCAbi(bytes, options)

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
        decodePointCloudViaCAbi(bytes, options)

    actual fun decodeAnimation(bytes: ByteArray, options: DecodeOptions): DecodedAnimation =
        decodeAnimationViaCAbi(bytes, options)

    actual fun encodeMesh(mesh: DecodedMesh, options: EncodeOptions): ByteArray =
        encodeMeshViaCAbi(mesh, options)

    actual fun encodePointCloud(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray =
        encodePointCloudViaCAbi(cloud, options)

    actual fun encodeAnimation(animation: DecodedAnimation, options: EncodeOptions): ByteArray =
        encodeAnimationViaCAbi(animation, options)
}
