package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/14
 * @Author: jlj
 * @Description: 一次成功 point-cloud decode 的结果（无 indices；ADR 0003）。
 */
class DecodedPointCloud(
    val numPoints: Int,
    val attributes: Array<DecodedAttribute>,
    val metadata: Array<DracoMetadataEntry> = emptyArray(),
) {
    fun attributeByUniqueId(uniqueId: Int): DecodedAttribute? =
        attributes.firstOrNull { it.uniqueId == uniqueId }

    fun named(attrType: Int): DecodedAttribute? =
        attributes.firstOrNull { it.attrType == attrType }

    val positions: FloatArray
        get() {
            val a = named(DecodedMesh.AttrType.POSITION)
                ?: throw DracoDecodeException("DecodedPointCloud missing POSITION")
            if (a.values.isEmpty() && a.rawValues.isNotEmpty()) {
                throw DracoDecodeException("POSITION is raw/integer; use rawValues or decode without skip")
            }
            return a.values
        }

    val normals: FloatArray
        get() = named(DecodedMesh.AttrType.NORMAL)?.values ?: FloatArray(0)

    val colors: FloatArray
        get() = named(DecodedMesh.AttrType.COLOR)?.values ?: FloatArray(0)
}
