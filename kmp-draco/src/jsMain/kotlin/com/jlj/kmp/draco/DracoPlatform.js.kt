package com.jlj.kmp.draco

import org.khronos.webgl.Uint8Array

/**
 * @CreateDate: 2026/11/19
 * @Author: jlj
 * @Description: H5 → window.__kmpDraco（先加载 dist/wasm 胶水 + wasm）。
 */
internal actual object DracoPlatform {
    actual fun decode(bytes: ByteArray, options: DecodeOptions): DecodedMesh {
        if (bytes.isEmpty()) {
            throw DracoDecodeException("empty Draco buffer")
        }
        if (!isWasmReady()) {
            throw DracoDecodeException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            val raw = decodeJs(toUint8Array(bytes), options.skipAttrMask())
            mapMesh(raw)
        } catch (t: Throwable) {
            throw DracoDecodeException(t.message ?: "wasm decode failed")
        }
    }

    actual fun decodePointCloud(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud {
        if (bytes.isEmpty()) {
            throw DracoDecodeException("empty Draco buffer")
        }
        if (!isWasmReady()) {
            throw DracoDecodeException("kmp-draco wasm not loaded (window.__kmpDraco)")
        }
        return try {
            val raw = decodePcJs(toUint8Array(bytes), options.skipAttrMask())
            mapPointCloud(raw)
        } catch (t: Throwable) {
            throw DracoDecodeException(t.message ?: "wasm decodePointCloud failed")
        }
    }
}

private fun isWasmReady(): Boolean =
    js(
        "typeof window !== 'undefined' && !!window.__kmpDraco && typeof window.__kmpDraco.decode === 'function'",
    ) as Boolean

private fun toUint8Array(bytes: ByteArray): Uint8Array {
    val u8 = Uint8Array(bytes.size)
    val dyn = u8.asDynamic()
    for (i in bytes.indices) {
        dyn[i] = bytes[i].toInt() and 0xFF
    }
    return u8
}

private fun decodeJs(u8: Uint8Array, skipAttrMask: Int): dynamic {
    val decode = js("window.__kmpDraco.decode").unsafeCast<(Uint8Array, Int) -> dynamic>()
    return decode(u8, skipAttrMask)
}

private fun decodePcJs(u8: Uint8Array, skipAttrMask: Int): dynamic {
    val decode = js("window.__kmpDraco.decodePointCloud").unsafeCast<(Uint8Array, Int) -> dynamic>()
    return decode(u8, skipAttrMask)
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
