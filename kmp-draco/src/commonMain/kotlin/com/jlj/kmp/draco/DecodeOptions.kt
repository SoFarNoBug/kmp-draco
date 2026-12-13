package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/14
 * @Author: jlj
 * @Description: 单次 decode 选项（ADR 0003）。默认全不 skip → 属性仍为 float。
 */
class DecodeOptions(
    /**
     * 需要 `set_skip_attribute_transform` 的 [DecodedMesh.AttrType] 码列表。
     */
    val skipTransformAttrTypes: IntArray = intArrayOf(),
) {
    /** Bitmask for C ABI: bit N → AttrType N. */
    internal fun skipAttrMask(): Int {
        var mask = 0
        for (code in skipTransformAttrTypes) {
            if (code in 0..4) {
                mask = mask or (1 shl code)
            }
        }
        return mask
    }

    companion object {
        val DEFAULT: DecodeOptions = DecodeOptions()
    }
}
