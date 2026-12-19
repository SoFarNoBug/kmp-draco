package com.jlj.kmp.draco

import org.khronos.webgl.Float32Array
import org.khronos.webgl.Int32Array
import org.khronos.webgl.Uint8Array

/**
 * @CreateDate: 2026/11/19
 * @Author: jlj
 * @Description: H5 → window.__kmpDraco（先加载 dist/wasm 胶水 + wasm）。ADR 0004。
 */
internal actual object DracoPlatform {
    actual fun decodeMesh(bytes: ByteArray, options: DecodeOptions): DecodedMesh {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            val raw = decodeMeshJs(toUint8Array(bytes), options.skipAttrMask())
            mapMesh(raw)
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm decodeMesh failed")
        }
    }

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            val raw = decodePcJs(toUint8Array(bytes), options.skipAttrMask())
            mapPointCloud(raw)
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm decodePointCloud failed")
        }
    }

    actual fun decodeAnimation(bytes: ByteArray, options: DecodeOptions): DecodedAnimation {
        if (bytes.isEmpty()) {
            throw DracoException("empty Draco buffer")
        }
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            val raw = decodeAnimJs(toUint8Array(bytes), options.skipAttrMask())
            mapAnimation(raw)
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm decodeAnimation failed")
        }
    }

    actual fun encodeMesh(mesh: DecodedMesh, options: EncodeOptions): ByteArray {
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            fromUint8Array(encodeMeshJs(meshToJs(mesh), options.toNativeFlat()))
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm encodeMesh failed")
        }
    }

    actual fun encodePointCloud(cloud: DecodedPointCloud, options: EncodeOptions): ByteArray {
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            fromUint8Array(encodePcJs(pcToJs(cloud), options.toNativeFlat()))
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm encodePointCloud failed")
        }
    }

    actual fun encodeAnimation(animation: DecodedAnimation, options: EncodeOptions): ByteArray {
        if (!isWasmReady()) {
            throw DracoException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            fromUint8Array(encodeAnimJs(animToJs(animation), options.toNativeFlat()))
        } catch (t: Throwable) {
            throw DracoException(t.message ?: "wasm encodeAnimation failed")
        }
    }
}

private fun isWasmReady(): Boolean =
    js(
        "typeof window !== 'undefined' && !!window.__kmpDraco && typeof window.__kmpDraco.decodeMesh === 'function'",
    ) as Boolean

private fun toUint8Array(bytes: ByteArray): Uint8Array {
    val u8 = Uint8Array(bytes.size)
    val dyn = u8.asDynamic()
    for (i in bytes.indices) {
        dyn[i] = bytes[i].toInt() and 0xFF
    }
    return u8
}

private fun fromUint8Array(u8: Uint8Array): ByteArray {
    val n = u8.length
    val out = ByteArray(n)
    val dyn = u8.asDynamic()
    for (i in 0 until n) {
        out[i] = (dyn[i] as Number).toByte()
    }
    return out
}

private fun toFloat32Array(values: FloatArray): Float32Array {
    val arr = Float32Array(values.size)
    val dyn = arr.asDynamic()
    for (i in values.indices) dyn[i] = values[i]
    return arr
}

private fun toInt32Array(values: IntArray): Int32Array {
    val arr = Int32Array(values.size)
    val dyn = arr.asDynamic()
    for (i in values.indices) dyn[i] = values[i]
    return arr
}

private fun attrToJs(a: DecodedAttribute): dynamic {
    val o = js("{}")
    o.uniqueId = a.uniqueId
    o.attrType = a.attrType
    o.numComponents = a.numComponents
    o.dataType = a.dataType
    o.values = toFloat32Array(a.values)
    return o
}

private fun meshToJs(mesh: DecodedMesh): dynamic {
    val o = js("{}")
    o.numPoints = mesh.numPoints
    o.indices = toInt32Array(mesh.indices)
    val attrs = js("[]")
    for (a in mesh.attributes) attrs.push(attrToJs(a))
    o.attributes = attrs
    return o
}

private fun pcToJs(cloud: DecodedPointCloud): dynamic {
    val o = js("{}")
    o.numPoints = cloud.numPoints
    val attrs = js("[]")
    for (a in cloud.attributes) attrs.push(attrToJs(a))
    o.attributes = attrs
    return o
}

private fun animToJs(anim: DecodedAnimation): dynamic {
    val o = js("{}")
    o.numFrames = anim.numFrames
    o.timestamps = toFloat32Array(anim.timestamps)
    val tracks = js("[]")
    for (a in anim.tracks) tracks.push(attrToJs(a))
    o.tracks = tracks
    return o
}

private fun decodeMeshJs(u8: Uint8Array, skipAttrMask: Int): dynamic {
    val decode = js("window.__kmpDraco.decodeMesh").unsafeCast<(Uint8Array, Int) -> dynamic>()
    return decode(u8, skipAttrMask)
}

private fun decodePcJs(u8: Uint8Array, skipAttrMask: Int): dynamic {
    val decode = js("window.__kmpDraco.decodePointCloud").unsafeCast<(Uint8Array, Int) -> dynamic>()
    return decode(u8, skipAttrMask)
}

private fun decodeAnimJs(u8: Uint8Array, skipAttrMask: Int): dynamic {
    val decode = js("window.__kmpDraco.decodeAnimation").unsafeCast<(Uint8Array, Int) -> dynamic>()
    return decode(u8, skipAttrMask)
}

private fun encodeMeshJs(mesh: dynamic, opts: IntArray): Uint8Array {
    val encode = js("window.__kmpDraco.encodeMesh").unsafeCast<(dynamic, Int32Array) -> Uint8Array>()
    return encode(mesh, toInt32Array(opts))
}

private fun encodePcJs(cloud: dynamic, opts: IntArray): Uint8Array {
    val encode = js("window.__kmpDraco.encodePointCloud").unsafeCast<(dynamic, Int32Array) -> Uint8Array>()
    return encode(cloud, toInt32Array(opts))
}

private fun encodeAnimJs(anim: dynamic, opts: IntArray): Uint8Array {
    val encode = js("window.__kmpDraco.encodeAnimation").unsafeCast<(dynamic, Int32Array) -> Uint8Array>()
    return encode(anim, toInt32Array(opts))
}

private fun mapMeta(raw: dynamic): Array<DracoMetadataEntry> {
    if (raw == null) return emptyArray()
    val len = (raw.length as? Number)?.toInt() ?: return emptyArray()
    return Array(len) { i ->
        val pair = raw[i]
        val key = (pair[0] as? Any)?.toString() ?: ""
        val value = (pair[1] as? Any)?.toString() ?: ""
        DracoMetadataEntry(key, value)
    }
}

private fun mapAttr(a: dynamic): DecodedAttribute {
    val valuesJs = a.values
    val vLen = (valuesJs.length as Number).toInt()
    val values = FloatArray(vLen) { vi -> (valuesJs[vi] as Number).toFloat() }
    val rawJs = a.rawValues
    val raw = if (rawJs == null) {
        intArrayOf()
    } else {
        val rLen = (rawJs.length as Number).toInt()
        IntArray(rLen) { ri -> (rawJs[ri] as Number).toInt() }
    }
    val tt = (a.transformType as? Number)?.toInt() ?: -1
    val bits = (a.quantizationBits as? Number)?.toInt() ?: 0
    val minsJs = a.minValues
    val mins = if (minsJs == null) {
        floatArrayOf()
    } else {
        val mLen = (minsJs.length as Number).toInt()
        FloatArray(mLen) { mi -> (minsJs[mi] as Number).toFloat() }
    }
    val range = (a.range as? Number)?.toFloat() ?: 0f
    return DecodedAttribute.fromNative(
        uniqueId = (a.uniqueId as Number).toInt(),
        attrType = (a.attrType as Number).toInt(),
        numComponents = (a.numComponents as Number).toInt(),
        values = values,
        dataType = (a.dataType as? Number)?.toInt() ?: DecodedAttribute.DataType.FLOAT32,
        rawValues = raw,
        transformType = tt,
        quantizationBits = bits,
        minValues = mins,
        range = range,
        metadata = mapMeta(a.metadata),
    )
}

private fun mapMesh(raw: dynamic): DecodedMesh {
    val numPoints = (raw.numPoints as Number).toInt()
    val idxArr = raw.indices
    val indexLen = (idxArr.length as Number).toInt()
    val indices = IntArray(indexLen) { i -> (idxArr[i] as Number).toInt() }
    val attrArr = raw.attributes
    val attrLen = (attrArr.length as Number).toInt()
    val attributes = Array(attrLen) { ai -> mapAttr(attrArr[ai]) }
    return DecodedMesh(
        numPoints = numPoints,
        indices = indices,
        attributes = attributes,
        metadata = mapMeta(raw.metadata),
    )
}

private fun mapPointCloud(raw: dynamic): DecodedPointCloud {
    val numPoints = (raw.numPoints as Number).toInt()
    val attrArr = raw.attributes
    val attrLen = (attrArr.length as Number).toInt()
    val attributes = Array(attrLen) { ai -> mapAttr(attrArr[ai]) }
    return DecodedPointCloud(
        numPoints = numPoints,
        attributes = attributes,
        metadata = mapMeta(raw.metadata),
    )
}

private fun mapAnimation(raw: dynamic): DecodedAnimation {
    val numFrames = (raw.numFrames as Number).toInt()
    val tsArr = raw.timestamps
    val tsLen = (tsArr.length as Number).toInt()
    val timestamps = FloatArray(tsLen) { i -> (tsArr[i] as Number).toFloat() }
    val trackArr = raw.tracks
    val trackLen = (trackArr.length as Number).toInt()
    val tracks = Array(trackLen) { ti -> mapAttr(trackArr[ti]) }
    return DecodedAnimation(
        numFrames = numFrames,
        timestamps = timestamps,
        tracks = tracks,
        metadata = mapMeta(raw.metadata),
    )
}
