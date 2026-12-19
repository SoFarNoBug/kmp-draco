package com.jlj.kmp.draco

import kmp.draco.native.cinterop.kmp_draco_bytes_free
import kmp.draco.native.cinterop.kmp_draco_encode_animation
import kmp.draco.native.cinterop.kmp_draco_encode_mesh
import kmp.draco.native.cinterop.kmp_draco_encode_point_cloud
import kmp.draco.native.cinterop.kmp_draco_last_error
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.FloatVar
import kotlinx.cinterop.IntVar
import kotlinx.cinterop.UIntVar
import kotlinx.cinterop.alloc
import kotlinx.cinterop.allocArray
import kotlinx.cinterop.get
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.ptr
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.set
import kotlinx.cinterop.value

/**
 * @CreateDate: 2026/12/18
 * @Author: jlj
 * @Description: iOS / Ohos：C ABI 3 encode。
 */
@OptIn(ExperimentalForeignApi::class)
internal fun encodeMeshViaCAbi(mesh: DecodedMesh, options: EncodeOptions): ByteArray = memScoped {
    val flat = packAttrs(mesh.attributes)
    val opts = options.toNativeFlat()
    val indices = allocArray<IntVar>(mesh.indices.size.coerceAtLeast(1))
    for (i in mesh.indices.indices) indices[i] = mesh.indices[i]
    val optsArr = allocArray<IntVar>(opts.size.coerceAtLeast(1))
    for (i in opts.indices) optsArr[i] = opts[i]
    val outLen = alloc<ULongVarCompat>()
    val ptr = kmp_draco_encode_mesh(
        mesh.numPoints,
        indices,
        mesh.indices.size.toUInt(),
        flat.attrCount,
        flat.uniqueIds,
        flat.attrTypes,
        flat.numComponents,
        flat.dataTypes,
        flat.valueCounts,
        flat.values,
        optsArr,
        opts.size.toUInt(),
        outLen.ptr.reinterpret(),
    ) ?: throw DracoException(readEncodeError())
    try {
        val n = outLen.value.toInt()
        val bytes = ByteArray(n)
        val raw = ptr.reinterpret<ByteVar>()
        for (i in 0 until n) bytes[i] = raw[i]
        bytes
    } finally {
        kmp_draco_bytes_free(ptr, outLen.value)
    }
}

@OptIn(ExperimentalForeignApi::class)
internal fun encodePointCloudViaCAbi(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray =
    memScoped {
        val flat = packAttrs(cloud.attributes)
        val opts = options.toNativeFlat()
        val optsArr = allocArray<IntVar>(opts.size.coerceAtLeast(1))
        for (i in opts.indices) optsArr[i] = opts[i]
        val outLen = alloc<ULongVarCompat>()
        val ptr = kmp_draco_encode_point_cloud(
            cloud.numPoints,
            flat.attrCount,
            flat.uniqueIds,
            flat.attrTypes,
            flat.numComponents,
            flat.dataTypes,
            flat.valueCounts,
            flat.values,
            optsArr,
            opts.size.toUInt(),
            outLen.ptr.reinterpret(),
        ) ?: throw DracoException(readEncodeError())
        try {
            val n = outLen.value.toInt()
            val bytes = ByteArray(n)
            val raw = ptr.reinterpret<ByteVar>()
            for (i in 0 until n) bytes[i] = raw[i]
            bytes
        } finally {
            kmp_draco_bytes_free(ptr, outLen.value)
        }
    }

@OptIn(ExperimentalForeignApi::class)
internal fun encodeAnimationViaCAbi(
    animation: DecodedAnimation,
    options: EncodeOptions,
): ByteArray = memScoped {
    val flat = packAttrs(animation.tracks)
    val opts = options.toNativeFlat()
    val ts = allocArray<FloatVar>(animation.timestamps.size.coerceAtLeast(1))
    for (i in animation.timestamps.indices) ts[i] = animation.timestamps[i]
    val optsArr = allocArray<IntVar>(opts.size.coerceAtLeast(1))
    for (i in opts.indices) optsArr[i] = opts[i]
    val outLen = alloc<ULongVarCompat>()
    val ptr = kmp_draco_encode_animation(
        animation.numFrames,
        ts,
        animation.timestamps.size.toUInt(),
        flat.attrCount,
        flat.uniqueIds,
        flat.attrTypes,
        flat.numComponents,
        flat.dataTypes,
        flat.valueCounts,
        flat.values,
        optsArr,
        opts.size.toUInt(),
        outLen.ptr.reinterpret(),
    ) ?: throw DracoException(readEncodeError())
    try {
        val n = outLen.value.toInt()
        val bytes = ByteArray(n)
        val raw = ptr.reinterpret<ByteVar>()
        for (i in 0 until n) bytes[i] = raw[i]
        bytes
    } finally {
        kmp_draco_bytes_free(ptr, outLen.value)
    }
}

@OptIn(ExperimentalForeignApi::class)
private class FlatAttrs(
    val attrCount: UInt,
    val uniqueIds: kotlinx.cinterop.CArrayPointer<IntVar>,
    val attrTypes: kotlinx.cinterop.CArrayPointer<IntVar>,
    val numComponents: kotlinx.cinterop.CArrayPointer<IntVar>,
    val dataTypes: kotlinx.cinterop.CArrayPointer<IntVar>,
    val valueCounts: kotlinx.cinterop.CArrayPointer<UIntVar>,
    val values: kotlinx.cinterop.CArrayPointer<FloatVar>,
)

@OptIn(ExperimentalForeignApi::class)
private fun kotlinx.cinterop.MemScope.packAttrs(attrs: Array<DecodedAttribute>): FlatAttrs {
    val n = attrs.size
    val uniqueIds = allocArray<IntVar>(n.coerceAtLeast(1))
    val attrTypes = allocArray<IntVar>(n.coerceAtLeast(1))
    val numComponents = allocArray<IntVar>(n.coerceAtLeast(1))
    val dataTypes = allocArray<IntVar>(n.coerceAtLeast(1))
    val valueCounts = allocArray<UIntVar>(n.coerceAtLeast(1))
    var total = 0
    for (a in attrs) total += a.values.size
    val values = allocArray<FloatVar>(total.coerceAtLeast(1))
    var offset = 0
    for (i in attrs.indices) {
        val a = attrs[i]
        uniqueIds[i] = a.uniqueId
        attrTypes[i] = a.attrType
        numComponents[i] = a.numComponents
        dataTypes[i] = a.dataType
        valueCounts[i] = a.values.size.toUInt()
        for (v in a.values) {
            values[offset++] = v
        }
    }
    return FlatAttrs(
        attrCount = n.toUInt(),
        uniqueIds = uniqueIds,
        attrTypes = attrTypes,
        numComponents = numComponents,
        dataTypes = dataTypes,
        valueCounts = valueCounts,
        values = values,
    )
}

/** size_t alias for Kotlin/Native (ULong on Apple/Ohos). */
@OptIn(ExperimentalForeignApi::class)
private typealias ULongVarCompat = kotlinx.cinterop.ULongVar

@OptIn(ExperimentalForeignApi::class)
private fun readEncodeError(): String = memScoped {
    val buf = allocArray<ByteVar>(512)
    val n = kmp_draco_last_error(buf, 512u)
    if (n == 0u) return@memScoped "kmp_draco_encode failed"
    val bytes = ByteArray(n.toInt()) { i -> buf[i].toByte() }
    bytes.decodeToString()
}
