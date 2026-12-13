package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: Android JNI → libkmp_draco_native.so。
 */
internal actual object DracoPlatform {
    actual fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
        AndroidDracoPlatform.decode(bytes, options)

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
        AndroidDracoPlatform.decodePointCloud(bytes, options)
}

internal object AndroidDracoPlatform {
    init {
        System.loadLibrary("kmp_draco_native")
    }

    fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh {
        if (bytes.isEmpty()) {
            throw DracoDecodeException("empty Draco buffer")
        }
        return nativeDecode(bytes, options.skipAttrMask())
            ?: throw DracoDecodeException("nativeDecode returned null")
    }

    fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud {
        if (bytes.isEmpty()) {
            throw DracoDecodeException("empty Draco buffer")
        }
        return nativeDecodePointCloud(bytes, options.skipAttrMask())
            ?: throw DracoDecodeException("nativeDecodePointCloud returned null")
    }

    @JvmStatic
    private external fun nativeDecode(bytes: ByteArray, skipAttrMask: Int): DecodedMesh?

    @JvmStatic
    private external fun nativeDecodePointCloud(bytes: ByteArray, skipAttrMask: Int): DecodedPointCloud?
}
