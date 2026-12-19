package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/18
 * @Author: jlj
 * @Description: 关键帧动画 decode/encode 的分属性结果（ADR 0004）。
 */
class DecodedAnimation(
    val numFrames: Int,
    val timestamps: FloatArray,
    /** 每轨一条属性（keyframe 数据）；语义由 attrType / uniqueId 表达。 */
    val tracks: Array<DecodedAttribute>,
    val metadata: Array<DracoMetadataEntry> = emptyArray(),
)
