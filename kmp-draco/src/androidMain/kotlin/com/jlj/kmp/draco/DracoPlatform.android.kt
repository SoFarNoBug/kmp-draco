package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: Android JNI → libkmp_draco_native.so。ADR 0004。
 */
internal actual object DracoPlatform {
    actual fun decodeMesh(bytes: ByteArray, options: DecodeOptions): DecodedMesh =
        AndroidDracoPlatform.decodeMesh(bytes, options)

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud =
        AndroidDracoPlatform.decodePointCloud(bytes, options)

    actual fun decodeAnimation(bytes: ByteArray, options: DecodeOptions): DecodedAnimation =
        AndroidDracoPlatform.decodeAnimation(bytes, options)

    actual fun encodeMesh(mesh: DecodedMesh, options: EncodeOptions): ByteArray =
        AndroidDracoPlatform.encodeMesh(mesh, options)

    actual fun encodePointCloud(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray =
        AndroidDracoPlatform.encodePointCloud(cloud, options)

    actual fun encodeAnimation(animation: DecodedAnimation, options: EncodeOptions): ByteArray =
        AndroidDracoPlatform.encodeAnimation(animation, options)
}

internal object AndroidDracoPlatform {
    init {
        System.loadLibrary("kmp_draco_native")
    }

    fun decodeMesh(bytes: ByteArray, options: DecodeOptions): DecodedMesh {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        return nativeDecodeMesh(bytes, options.skipAttrMask())
            ?: throw DracoException("nativeDecodeMesh returned null")
    }

    fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        return nativeDecodePointCloud(bytes, options.skipAttrMask())
            ?: throw DracoException("nativeDecodePointCloud returned null")
    }

    fun decodeAnimation(bytes: ByteArray, options: DecodeOptions): DecodedAnimation {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        return nativeDecodeAnimation(bytes, options.skipAttrMask())
            ?: throw DracoException("nativeDecodeAnimation returned null")
    }

    fun encodeMesh(mesh: DecodedMesh, options: EncodeOptions): ByteArray {
        return nativeEncodeMesh(mesh, options.toNativeFlat())
            ?: throw DracoException("nativeEncodeMesh returned null")
    }

    fun encodePointCloud(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray {
        return nativeEncodePointCloud(cloud, options.toNativeFlat())
            ?: throw DracoException("nativeEncodePointCloud returned null")
    }

    fun encodeAnimation(animation: DecodedAnimation, options: EncodeOptions): ByteArray {
        return nativeEncodeAnimation(animation, options.toNativeFlat())
            ?: throw DracoException("nativeEncodeAnimation returned null")
    }

    @JvmStatic
    private external fun nativeDecodeMesh(bytes: ByteArray, skipAttrMask: Int): DecodedMesh?

    @JvmStatic
    private external fun nativeDecodePointCloud(bytes: ByteArray, skipAttrMask: Int): DecodedPointCloud?

    @JvmStatic
    private external fun nativeDecodeAnimation(bytes: ByteArray, skipAttrMask: Int): DecodedAnimation?

    @JvmStatic
    private external fun nativeEncodeMesh(mesh: DecodedMesh, opts: IntArray): ByteArray?

    @JvmStatic
    private external fun nativeEncodePointCloud(cloud: DecodedPointCloud, opts: IntArray): ByteArray?

    @JvmStatic
    private external fun nativeEncodeAnimation(animation: DecodedAnimation, opts: IntArray): ByteArray?
}
