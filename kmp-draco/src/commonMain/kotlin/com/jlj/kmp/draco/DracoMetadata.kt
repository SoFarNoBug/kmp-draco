package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/14
 * @Author: jlj
 * @Description: 扁平 metadata KV（可读 string 或 hex）。
 */
class DracoMetadataEntry(
    val key: String,
    val value: String,
)

/**
 * @CreateDate: 2026/12/14
 * @Author: jlj
 * @Description: Skip 路径下的量化 / 八面体 transform 参数。
 */
class AttributeTransform(
    /** 0=None, 1=Quantization, 2=Octahedron；-1=无. */
    val transformType: Int,
    val quantizationBits: Int = 0,
    val minValues: FloatArray = floatArrayOf(),
    val range: Float = 0f,
)
