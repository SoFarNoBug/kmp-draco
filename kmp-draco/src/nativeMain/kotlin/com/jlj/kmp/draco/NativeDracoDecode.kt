package com.jlj.kmp.draco

import cnames.structs.KmpDracoAnimation
import cnames.structs.KmpDracoMesh
import cnames.structs.KmpDracoPointCloud
import kmp.draco.native.cinterop.kmp_draco_anim_free
import kmp.draco.native.cinterop.kmp_draco_anim_num_frames
import kmp.draco.native.cinterop.kmp_draco_anim_timestamp_count
import kmp.draco.native.cinterop.kmp_draco_anim_timestamps
import kmp.draco.native.cinterop.kmp_draco_anim_track_count
import kmp.draco.native.cinterop.kmp_draco_anim_track_data_type
import kmp.draco.native.cinterop.kmp_draco_anim_track_num_components
import kmp.draco.native.cinterop.kmp_draco_anim_track_type
import kmp.draco.native.cinterop.kmp_draco_anim_track_unique_id
import kmp.draco.native.cinterop.kmp_draco_anim_track_value_count
import kmp.draco.native.cinterop.kmp_draco_anim_track_values
import kmp.draco.native.cinterop.kmp_draco_attr_data_type
import kmp.draco.native.cinterop.kmp_draco_attr_num_components
import kmp.draco.native.cinterop.kmp_draco_attr_quantization_bits
import kmp.draco.native.cinterop.kmp_draco_attr_quantization_min_count
import kmp.draco.native.cinterop.kmp_draco_attr_quantization_mins
import kmp.draco.native.cinterop.kmp_draco_attr_quantization_range
import kmp.draco.native.cinterop.kmp_draco_attr_raw_count
import kmp.draco.native.cinterop.kmp_draco_attr_raw_values
import kmp.draco.native.cinterop.kmp_draco_attr_transform_type
import kmp.draco.native.cinterop.kmp_draco_attr_type
import kmp.draco.native.cinterop.kmp_draco_attr_unique_id
import kmp.draco.native.cinterop.kmp_draco_attr_value_count
import kmp.draco.native.cinterop.kmp_draco_attr_values
import kmp.draco.native.cinterop.kmp_draco_decode_animation
import kmp.draco.native.cinterop.kmp_draco_decode_point_cloud_with_options
import kmp.draco.native.cinterop.kmp_draco_decode_with_options
import kmp.draco.native.cinterop.kmp_draco_last_error
import kmp.draco.native.cinterop.kmp_draco_mesh_attr_count
import kmp.draco.native.cinterop.kmp_draco_mesh_free
import kmp.draco.native.cinterop.kmp_draco_mesh_index_count
import kmp.draco.native.cinterop.kmp_draco_mesh_indices
import kmp.draco.native.cinterop.kmp_draco_mesh_meta_count
import kmp.draco.native.cinterop.kmp_draco_mesh_meta_key
import kmp.draco.native.cinterop.kmp_draco_mesh_meta_value
import kmp.draco.native.cinterop.kmp_draco_mesh_num_points
import kmp.draco.native.cinterop.kmp_draco_pc_attr_count
import kmp.draco.native.cinterop.kmp_draco_pc_attr_data_type
import kmp.draco.native.cinterop.kmp_draco_pc_attr_num_components
import kmp.draco.native.cinterop.kmp_draco_pc_attr_raw_count
import kmp.draco.native.cinterop.kmp_draco_pc_attr_raw_values
import kmp.draco.native.cinterop.kmp_draco_pc_attr_type
import kmp.draco.native.cinterop.kmp_draco_pc_attr_unique_id
import kmp.draco.native.cinterop.kmp_draco_pc_attr_value_count
import kmp.draco.native.cinterop.kmp_draco_pc_attr_values
import kmp.draco.native.cinterop.kmp_draco_pc_free
import kmp.draco.native.cinterop.kmp_draco_pc_meta_count
import kmp.draco.native.cinterop.kmp_draco_pc_meta_key
import kmp.draco.native.cinterop.kmp_draco_pc_meta_value
import kmp.draco.native.cinterop.kmp_draco_pc_num_points
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.FloatVar
import kotlinx.cinterop.IntVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.allocArray
import kotlinx.cinterop.get
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.usePinned

/**
 * @CreateDate: 2026/11/19
 * @Author: jlj
 * @Description: iOS / Ohos：C ABI 3 → DecodedMesh / DecodedPointCloud / DecodedAnimation。
 */
@OptIn(ExperimentalForeignApi::class)
internal fun decodeMeshViaCAbi(bytes: ByteArray, options: DecodeOptions): DecodedMesh {
    if (bytes.isEmpty()) {
        throw DracoException("empty Draco buffer")
    }
    val meshPtr = bytes.usePinned { pinned ->
        kmp_draco_decode_with_options(
            pinned.addressOf(0).reinterpret(),
            bytes.size.toULong(),
            options.skipAttrMask().toUInt(),
        )
    } ?: throw DracoException(readLastError())
    try {
        val numPoints = kmp_draco_mesh_num_points(meshPtr)
        val indexCount = kmp_draco_mesh_index_count(meshPtr).toInt()
        val indices = IntArray(indexCount)
        val idxPtr: CPointer<IntVar>? = kmp_draco_mesh_indices(meshPtr)
        if (indexCount > 0 && idxPtr != null) {
            for (i in 0 until indexCount) {
                indices[i] = idxPtr[i]
            }
        }
        val attrCount = kmp_draco_mesh_attr_count(meshPtr).toInt()
        val attributes = Array(attrCount) { ai -> readMeshAttr(meshPtr, ai) }
        return DecodedMesh(
            numPoints = numPoints,
            indices = indices,
            attributes = attributes,
            metadata = readMeshMeta(meshPtr),
        )
    } finally {
        kmp_draco_mesh_free(meshPtr)
    }
}

@OptIn(ExperimentalForeignApi::class)
internal fun decodePointCloudViaCAbi(bytes: ByteArray, options: DecodeOptions): DecodedPointCloud {
    if (bytes.isEmpty()) {
        throw DracoException("empty Draco buffer")
    }
    val pcPtr = bytes.usePinned { pinned ->
        kmp_draco_decode_point_cloud_with_options(
            pinned.addressOf(0).reinterpret(),
            bytes.size.toULong(),
            options.skipAttrMask().toUInt(),
        )
    } ?: throw DracoException(readLastError())
    try {
        val numPoints = kmp_draco_pc_num_points(pcPtr)
        val attrCount = kmp_draco_pc_attr_count(pcPtr).toInt()
        val attributes = Array(attrCount) { ai -> readPcAttr(pcPtr, ai) }
        return DecodedPointCloud(
            numPoints = numPoints,
            attributes = attributes,
            metadata = readPcMeta(pcPtr),
        )
    } finally {
        kmp_draco_pc_free(pcPtr)
    }
}

@OptIn(ExperimentalForeignApi::class)
internal fun decodeAnimationViaCAbi(bytes: ByteArray, options: DecodeOptions): DecodedAnimation {
    if (bytes.isEmpty()) {
        throw DracoException("empty Draco buffer")
    }
    // DecodeOptions currently unused for animation (sequential PC path).
    @Suppress("UNUSED_VARIABLE")
    val unused = options
    val animPtr = bytes.usePinned { pinned ->
        kmp_draco_decode_animation(
            pinned.addressOf(0).reinterpret(),
            bytes.size.toULong(),
        )
    } ?: throw DracoException(readLastError())
    try {
        val numFrames = kmp_draco_anim_num_frames(animPtr)
        val tsCount = kmp_draco_anim_timestamp_count(animPtr).toInt()
        val timestamps = FloatArray(tsCount)
        val tsPtr: CPointer<FloatVar>? = kmp_draco_anim_timestamps(animPtr)
        if (tsCount > 0 && tsPtr != null) {
            for (i in 0 until tsCount) timestamps[i] = tsPtr[i]
        }
        val trackCount = kmp_draco_anim_track_count(animPtr).toInt()
        val tracks = Array(trackCount) { ti ->
            val uid = kmp_draco_anim_track_unique_id(animPtr, ti.toUInt())
            val at = kmp_draco_anim_track_type(animPtr, ti.toUInt())
            val comps = kmp_draco_anim_track_num_components(animPtr, ti.toUInt())
            val dataType = kmp_draco_anim_track_data_type(animPtr, ti.toUInt())
            val valueCount = kmp_draco_anim_track_value_count(animPtr, ti.toUInt()).toInt()
            val values = FloatArray(valueCount)
            val valPtr: CPointer<FloatVar>? = kmp_draco_anim_track_values(animPtr, ti.toUInt())
            if (valueCount > 0 && valPtr != null) {
                for (i in 0 until valueCount) values[i] = valPtr[i]
            }
            DecodedAttribute.fromNative(
                uniqueId = uid,
                attrType = at,
                numComponents = comps,
                values = values,
                dataType = dataType,
                rawValues = intArrayOf(),
                transformType = -1,
                quantizationBits = 0,
                minValues = floatArrayOf(),
                range = 0f,
                metadata = emptyArray(),
            )
        }
        return DecodedAnimation(
            numFrames = numFrames,
            timestamps = timestamps,
            tracks = tracks,
        )
    } finally {
        kmp_draco_anim_free(animPtr)
    }
}

@OptIn(ExperimentalForeignApi::class)
private fun readMeshAttr(meshPtr: CPointer<KmpDracoMesh>, ai: Int): DecodedAttribute {
    val uid = kmp_draco_attr_unique_id(meshPtr, ai.toUInt())
    val at = kmp_draco_attr_type(meshPtr, ai.toUInt())
    val comps = kmp_draco_attr_num_components(meshPtr, ai.toUInt())
    val dataType = kmp_draco_attr_data_type(meshPtr, ai.toUInt())
    val valueCount = kmp_draco_attr_value_count(meshPtr, ai.toUInt()).toInt()
    val values = FloatArray(valueCount)
    val valPtr: CPointer<FloatVar>? = kmp_draco_attr_values(meshPtr, ai.toUInt())
    if (valueCount > 0 && valPtr != null) {
        for (i in 0 until valueCount) values[i] = valPtr[i]
    }
    val rawCount = kmp_draco_attr_raw_count(meshPtr, ai.toUInt()).toInt()
    val raw = IntArray(rawCount)
    val rawPtr: CPointer<IntVar>? = kmp_draco_attr_raw_values(meshPtr, ai.toUInt())
    if (rawCount > 0 && rawPtr != null) {
        for (i in 0 until rawCount) raw[i] = rawPtr[i]
    }
    val tt = kmp_draco_attr_transform_type(meshPtr, ai.toUInt())
    val bits = kmp_draco_attr_quantization_bits(meshPtr, ai.toUInt())
    val range = kmp_draco_attr_quantization_range(meshPtr, ai.toUInt())
    val minCount = kmp_draco_attr_quantization_min_count(meshPtr, ai.toUInt()).toInt()
    val mins = FloatArray(minCount)
    val minPtr: CPointer<FloatVar>? = kmp_draco_attr_quantization_mins(meshPtr, ai.toUInt())
    if (minCount > 0 && minPtr != null) {
        for (i in 0 until minCount) mins[i] = minPtr[i]
    }
    return DecodedAttribute.fromNative(
        uniqueId = uid,
        attrType = at,
        numComponents = comps,
        values = values,
        dataType = dataType,
        rawValues = raw,
        transformType = tt,
        quantizationBits = bits,
        minValues = mins,
        range = range,
        metadata = emptyArray(),
    )
}

@OptIn(ExperimentalForeignApi::class)
private fun readPcAttr(pcPtr: CPointer<KmpDracoPointCloud>, ai: Int): DecodedAttribute {
    val uid = kmp_draco_pc_attr_unique_id(pcPtr, ai.toUInt())
    val at = kmp_draco_pc_attr_type(pcPtr, ai.toUInt())
    val comps = kmp_draco_pc_attr_num_components(pcPtr, ai.toUInt())
    val dataType = kmp_draco_pc_attr_data_type(pcPtr, ai.toUInt())
    val valueCount = kmp_draco_pc_attr_value_count(pcPtr, ai.toUInt()).toInt()
    val values = FloatArray(valueCount)
    val valPtr: CPointer<FloatVar>? = kmp_draco_pc_attr_values(pcPtr, ai.toUInt())
    if (valueCount > 0 && valPtr != null) {
        for (i in 0 until valueCount) values[i] = valPtr[i]
    }
    val rawCount = kmp_draco_pc_attr_raw_count(pcPtr, ai.toUInt()).toInt()
    val raw = IntArray(rawCount)
    val rawPtr: CPointer<IntVar>? = kmp_draco_pc_attr_raw_values(pcPtr, ai.toUInt())
    if (rawCount > 0 && rawPtr != null) {
        for (i in 0 until rawCount) raw[i] = rawPtr[i]
    }
    return DecodedAttribute.fromNative(
        uniqueId = uid,
        attrType = at,
        numComponents = comps,
        values = values,
        dataType = dataType,
        rawValues = raw,
        transformType = -1,
        quantizationBits = 0,
        minValues = floatArrayOf(),
        range = 0f,
        metadata = emptyArray(),
    )
}

@OptIn(ExperimentalForeignApi::class)
private fun readMeshMeta(meshPtr: CPointer<KmpDracoMesh>): Array<DracoMetadataEntry> {
    val n = kmp_draco_mesh_meta_count(meshPtr).toInt()
    return Array(n) { i ->
        DracoMetadataEntry(
            readCString { buf, len -> kmp_draco_mesh_meta_key(meshPtr, i.toUInt(), buf, len) },
            readCString { buf, len -> kmp_draco_mesh_meta_value(meshPtr, i.toUInt(), buf, len) },
        )
    }
}

@OptIn(ExperimentalForeignApi::class)
private fun readPcMeta(pcPtr: CPointer<KmpDracoPointCloud>): Array<DracoMetadataEntry> {
    val n = kmp_draco_pc_meta_count(pcPtr).toInt()
    return Array(n) { i ->
        DracoMetadataEntry(
            readCString { buf, len -> kmp_draco_pc_meta_key(pcPtr, i.toUInt(), buf, len) },
            readCString { buf, len -> kmp_draco_pc_meta_value(pcPtr, i.toUInt(), buf, len) },
        )
    }
}

@OptIn(ExperimentalForeignApi::class)
private fun readCString(block: (CPointer<ByteVar>, UInt) -> UInt): String = memScoped {
    val buf = allocArray<ByteVar>(512)
    val n = block(buf, 512u)
    if (n == 0u) return@memScoped ""
    val bytes = ByteArray(n.toInt()) { i -> buf[i].toByte() }
    bytes.decodeToString()
}

@OptIn(ExperimentalForeignApi::class)
private fun readLastError(): String = memScoped {
    val buf = allocArray<ByteVar>(512)
    val n = kmp_draco_last_error(buf, 512u)
    if (n == 0u) return@memScoped "kmp_draco_decode failed"
    val bytes = ByteArray(n.toInt()) { i -> buf[i].toByte() }
    bytes.decodeToString()
}
