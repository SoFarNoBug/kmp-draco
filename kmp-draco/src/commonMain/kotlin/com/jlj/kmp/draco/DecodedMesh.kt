package com.jlj.kmp.draco

import kotlin.jvm.JvmStatic

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: 一次成功 mesh decode 的分属性结果（非交错）。
 */
class DecodedMesh(
    val numPoints: Int,
    val indices: IntArray,
    val attributes: Array<DecodedAttribute>,
    val metadata: Array<DracoMetadataEntry> = emptyArray(),
) {
    /** GeometryAttributeType codes mirrored from Draco. */
    object AttrType {
        const val POSITION: Int = 0
        const val NORMAL: Int = 1
        const val COLOR: Int = 2
        const val TEX_COORD: Int = 3
        const val GENERIC: Int = 4
    }

    fun attributeByUniqueId(uniqueId: Int): DecodedAttribute? =
        attributes.firstOrNull { it.uniqueId == uniqueId }

    fun named(attrType: Int): DecodedAttribute? =
        attributes.firstOrNull { it.attrType == attrType }

    val positions: FloatArray
        get() {
            val a = named(AttrType.POSITION)
                ?: throw DracoException("DecodedMesh missing POSITION")
            if (a.values.isEmpty() && a.rawValues.isNotEmpty()) {
                throw DracoException("POSITION is raw/integer; use rawValues or decode without skip")
            }
            return a.values
        }

    val normals: FloatArray
        get() = named(AttrType.NORMAL)?.values ?: FloatArray(0)

    /**
     * 首个 `AttrType.TEX_COORD` 的值（多套 UV 时顺序不保证）。
     * glTF/`KHR_draco` 请用 [attributeByUniqueId] 按 extension 映射取语义。
     */
    val texCoords: FloatArray
        get() = named(AttrType.TEX_COORD)?.values ?: FloatArray(0)

    val colors: FloatArray
        get() = named(AttrType.COLOR)?.values ?: FloatArray(0)
}

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: 单条 Draco 属性（uniqueId 对齐 KHR_draco attributes 映射）。
 */
class DecodedAttribute(
    val uniqueId: Int,
    val attrType: Int,
    val numComponents: Int,
    val values: FloatArray,
    val dataType: Int = DataType.FLOAT32,
    val rawValues: IntArray = intArrayOf(),
    val transform: AttributeTransform? = null,
    val metadata: Array<DracoMetadataEntry> = emptyArray(),
) {
    /** Draco DataType codes. */
    object DataType {
        const val INVALID: Int = 0
        const val INT8: Int = 1
        const val UINT8: Int = 2
        const val INT16: Int = 3
        const val UINT16: Int = 4
        const val INT32: Int = 5
        const val UINT32: Int = 6
        const val INT64: Int = 7
        const val UINT64: Int = 8
        const val FLOAT32: Int = 9
        const val FLOAT64: Int = 10
        const val BOOL: Int = 11
    }

    companion object {
        /** JNI / bridge factory（含 transform 字段打平）。须 `@JvmStatic`，否则 JNI FindClass 侧找不到。 */
        @JvmStatic
        fun fromNative(
            uniqueId: Int,
            attrType: Int,
            numComponents: Int,
            values: FloatArray,
            dataType: Int,
            rawValues: IntArray,
            transformType: Int,
            quantizationBits: Int,
            minValues: FloatArray,
            range: Float,
            metadata: Array<DracoMetadataEntry>,
        ): DecodedAttribute {
            val transform = if (transformType < 0) {
                null
            } else {
                AttributeTransform(
                    transformType = transformType,
                    quantizationBits = quantizationBits,
                    minValues = minValues,
                    range = range,
                )
            }
            return DecodedAttribute(
                uniqueId = uniqueId,
                attrType = attrType,
                numComponents = numComponents,
                values = values,
                dataType = dataType,
                rawValues = rawValues,
                transform = transform,
                metadata = metadata,
            )
        }
    }
}
