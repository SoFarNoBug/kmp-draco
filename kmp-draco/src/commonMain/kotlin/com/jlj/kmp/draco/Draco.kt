package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: 公开入口：Draco 比特流 → mesh / point cloud（ADR 0001 / 0003）。
 */
object Draco {
    /**
     * 同步解码 **triangle mesh**。失败抛 [DracoDecodeException]。调度由调用方负责。
     */
    fun decode(bytes: ByteArray): DecodedMesh =
        DracoPlatform.decode(bytes, DecodeOptions.DEFAULT)

    fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
        DracoPlatform.decode(bytes, options)

    /**
     * 同步解码 **point cloud**（无 indices）。种类喂反抛 [DracoDecodeException]。
     */
    fun decodePointCloud(bytes: ByteArray): DecodedPointCloud =
        DracoPlatform.decodePointCloud(bytes, DecodeOptions.DEFAULT)

    fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
        DracoPlatform.decodePointCloud(bytes, options)
}
