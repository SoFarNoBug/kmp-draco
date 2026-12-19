package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/18
 * @Author: jlj
 * @Description: 共用 encode 选项（对齐 draco-core EncoderOptions 常用旋钮）。ADR 0004。
 */
class EncodeOptions(
    /** CLI-style compression level 0..10；映射为 encoding/decoding_speed = 10 - level。-1 = 用内核默认速度。 */
    val compressionLevel: Int = -1,
    /** 显式 encoding_speed（0..10）；≥0 时覆盖 [compressionLevel] 的编码侧。 */
    val encodingSpeed: Int = -1,
    /** 显式 decoding_speed（0..10）；≥0 时覆盖 [compressionLevel] 的解码侧。 */
    val decodingSpeed: Int = -1,
    /** 全局默认 quantization_bits；-1 = 不设。 */
    val quantizationBits: Int = -1,
    /**
     * 按属性下标覆盖量化 bits：`Pair(attrIndex, bits)`。
     * attrIndex 对齐 [DecodedMesh.attributes] / 点云属性顺序。
     */
    val attributeQuantization: Array<Pair<Int, Int>> = emptyArray(),
    /** prediction_scheme；-1 = 不设。 */
    val predictionScheme: Int = -1,
    /** 是否启用 prediction_search；null = 不设。 */
    val predictionSearch: Boolean? = null,
    /** 是否启用 spatial_point_order（点云）；null = 不设。 */
    val spatialPointOrder: Boolean? = null,
) {
    companion object {
        val DEFAULT: EncodeOptions = EncodeOptions()
    }

    /**
     * Flat int pack for JNI / C:
     * `[compressionLevel, encodingSpeed, decodingSpeed, quantizationBits,
     *  predictionScheme, predictionSearch, spatialPointOrder, attrQuantCount,
     *  attrIndex0, bits0, …]`
     * Bools: -1 unset, 0 false, 1 true.
     */
    internal fun toNativeFlat(): IntArray {
        val head = intArrayOf(
            compressionLevel,
            encodingSpeed,
            decodingSpeed,
            quantizationBits,
            predictionScheme,
            when (predictionSearch) {
                null -> -1
                true -> 1
                false -> 0
            },
            when (spatialPointOrder) {
                null -> -1
                true -> 1
                false -> 0
            },
            attributeQuantization.size,
        )
        if (attributeQuantization.isEmpty()) return head
        val out = IntArray(head.size + attributeQuantization.size * 2)
        head.copyInto(out)
        var i = head.size
        for ((idx, bits) in attributeQuantization) {
            out[i++] = idx
            out[i++] = bits
        }
        return out
    }
}
