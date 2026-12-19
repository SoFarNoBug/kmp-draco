package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: 公开入口：按几何命名空间编解码（ADR 0004）。
 */
object Draco {
    /** Triangle mesh bitstream ↔ [DecodedMesh]. */
    object mesh {
        fun decode(bytes: ByteArray): DecodedMesh =
            DracoPlatform.decodeMesh(bytes, DecodeOptions.DEFAULT)

        fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
            DracoPlatform.decodeMesh(bytes, options)

        fun encode(mesh: DecodedMesh, options: EncodeOptions = EncodeOptions.DEFAULT): ByteArray =
            DracoPlatform.encodeMesh(mesh, options)
    }

    /** Point cloud bitstream ↔ [DecodedPointCloud]. */
    object pointCloud {
        fun decode(bytes: ByteArray): DecodedPointCloud =
            DracoPlatform.decodePointCloud(bytes, DecodeOptions.DEFAULT)

        fun decode(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
            DracoPlatform.decodePointCloud(bytes, options)

        fun encode(
            cloud: DecodedPointCloud,
            options: EncodeOptions = EncodeOptions.DEFAULT,
        ): ByteArray = DracoPlatform.encodePointCloud(cloud, options)
    }

    /** Keyframe animation bitstream ↔ [DecodedAnimation]. */
    object animation {
        fun decode(bytes: ByteArray): DecodedAnimation =
            DracoPlatform.decodeAnimation(bytes, DecodeOptions.DEFAULT)

        fun decode(bytes: ByteArray, options: DecodeOptions): DecodedAnimation =
            DracoPlatform.decodeAnimation(bytes, options)

        fun encode(
            animation: DecodedAnimation,
            options: EncodeOptions = EncodeOptions.DEFAULT,
        ): ByteArray = DracoPlatform.encodeAnimation(animation, options)
    }
}
