package com.jlj.kmp.draco

import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals

/**
 * @CreateDate: 2026/12/18
 * @Author: jlj
 * @Description: EncodeOptions flat pack（JNI / C / wasm 共用）。
 */
class EncodeOptionsTest {
    @Test
    fun toNativeFlat_defaultHead() {
        val flat = EncodeOptions.DEFAULT.toNativeFlat()
        assertEquals(8, flat.size)
        assertContentEquals(intArrayOf(-1, -1, -1, -1, -1, -1, -1, 0), flat)
    }

    @Test
    fun toNativeFlat_withAttrQuantAndBools() {
        val flat = EncodeOptions(
            compressionLevel = 7,
            encodingSpeed = 3,
            decodingSpeed = 4,
            quantizationBits = 11,
            predictionScheme = 2,
            predictionSearch = true,
            spatialPointOrder = false,
            attributeQuantization = arrayOf(0 to 14, 3 to 10),
        ).toNativeFlat()
        assertContentEquals(
            intArrayOf(7, 3, 4, 11, 2, 1, 0, 2, 0, 14, 3, 10),
            flat,
        )
    }
}
