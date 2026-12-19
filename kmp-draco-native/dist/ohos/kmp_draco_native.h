/* kmp_draco_native — C ABI for iOS / Ohos (Android keeps JNI). Opaque mesh/PC/anim + getters. ABI 3. */
#ifndef KMP_DRACO_NATIVE_H
#define KMP_DRACO_NATIVE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct KmpDracoMesh KmpDracoMesh;
typedef struct KmpDracoPointCloud KmpDracoPointCloud;
typedef struct KmpDracoAnimation KmpDracoAnimation;

/** ABI version (bump on breaking C layout/semantics). */
uint32_t kmp_draco_abi_version(void);

/**
 * Decode Draco triangle-mesh bitstream (default float attributes).
 * On failure returns NULL; call kmp_draco_last_error for message.
 */
KmpDracoMesh *kmp_draco_decode(const uint8_t *bytes, size_t len);

/**
 * Decode mesh with skip-transform bitmask: bit N set → skip AttrType N
 * (POSITION=0 … GENERIC=4).
 */
KmpDracoMesh *kmp_draco_decode_with_options(const uint8_t *bytes, size_t len, uint32_t skip_attr_mask);

/** Decode point-cloud bitstream (default float). */
KmpDracoPointCloud *kmp_draco_decode_point_cloud(const uint8_t *bytes, size_t len);

KmpDracoPointCloud *kmp_draco_decode_point_cloud_with_options(
    const uint8_t *bytes, size_t len, uint32_t skip_attr_mask);

/** Decode keyframe animation bitstream. */
KmpDracoAnimation *kmp_draco_decode_animation(const uint8_t *bytes, size_t len);

/** Thread-local last error; writes NUL-terminated string; returns bytes written (excl NUL). */
uint32_t kmp_draco_last_error(char *out_buf, uint32_t out_len);

void kmp_draco_mesh_free(KmpDracoMesh *mesh);
void kmp_draco_pc_free(KmpDracoPointCloud *pc);
void kmp_draco_anim_free(KmpDracoAnimation *anim);
void kmp_draco_bytes_free(uint8_t *bytes, size_t len);

/* Getters that return pointers into mesh/pc/anim are valid until the matching free(). */

int32_t kmp_draco_mesh_num_points(const KmpDracoMesh *mesh);
uint32_t kmp_draco_mesh_index_count(const KmpDracoMesh *mesh);
const int32_t *kmp_draco_mesh_indices(const KmpDracoMesh *mesh);
uint32_t kmp_draco_mesh_attr_count(const KmpDracoMesh *mesh);
uint32_t kmp_draco_mesh_meta_count(const KmpDracoMesh *mesh);

int32_t kmp_draco_pc_num_points(const KmpDracoPointCloud *pc);
uint32_t kmp_draco_pc_attr_count(const KmpDracoPointCloud *pc);
uint32_t kmp_draco_pc_meta_count(const KmpDracoPointCloud *pc);

int32_t kmp_draco_attr_unique_id(const KmpDracoMesh *mesh, uint32_t index);
int32_t kmp_draco_attr_type(const KmpDracoMesh *mesh, uint32_t index);
int32_t kmp_draco_attr_num_components(const KmpDracoMesh *mesh, uint32_t index);
int32_t kmp_draco_attr_data_type(const KmpDracoMesh *mesh, uint32_t index);
uint32_t kmp_draco_attr_value_count(const KmpDracoMesh *mesh, uint32_t index);
const float *kmp_draco_attr_values(const KmpDracoMesh *mesh, uint32_t index);
uint32_t kmp_draco_attr_raw_count(const KmpDracoMesh *mesh, uint32_t index);
const int32_t *kmp_draco_attr_raw_values(const KmpDracoMesh *mesh, uint32_t index);
int32_t kmp_draco_attr_transform_type(const KmpDracoMesh *mesh, uint32_t index);
int32_t kmp_draco_attr_quantization_bits(const KmpDracoMesh *mesh, uint32_t index);
float kmp_draco_attr_quantization_range(const KmpDracoMesh *mesh, uint32_t index);
uint32_t kmp_draco_attr_quantization_min_count(const KmpDracoMesh *mesh, uint32_t index);
const float *kmp_draco_attr_quantization_mins(const KmpDracoMesh *mesh, uint32_t index);

int32_t kmp_draco_pc_attr_unique_id(const KmpDracoPointCloud *pc, uint32_t index);
int32_t kmp_draco_pc_attr_type(const KmpDracoPointCloud *pc, uint32_t index);
int32_t kmp_draco_pc_attr_num_components(const KmpDracoPointCloud *pc, uint32_t index);
int32_t kmp_draco_pc_attr_data_type(const KmpDracoPointCloud *pc, uint32_t index);
uint32_t kmp_draco_pc_attr_value_count(const KmpDracoPointCloud *pc, uint32_t index);
const float *kmp_draco_pc_attr_values(const KmpDracoPointCloud *pc, uint32_t index);
uint32_t kmp_draco_pc_attr_raw_count(const KmpDracoPointCloud *pc, uint32_t index);
const int32_t *kmp_draco_pc_attr_raw_values(const KmpDracoPointCloud *pc, uint32_t index);

/** Metadata entry key/value (NUL-terminated). Returns 0 if index OOB. */
uint32_t kmp_draco_mesh_meta_key(const KmpDracoMesh *mesh, uint32_t index, char *out, uint32_t out_len);
uint32_t kmp_draco_mesh_meta_value(const KmpDracoMesh *mesh, uint32_t index, char *out, uint32_t out_len);
uint32_t kmp_draco_pc_meta_key(const KmpDracoPointCloud *pc, uint32_t index, char *out, uint32_t out_len);
uint32_t kmp_draco_pc_meta_value(const KmpDracoPointCloud *pc, uint32_t index, char *out, uint32_t out_len);

int32_t kmp_draco_anim_num_frames(const KmpDracoAnimation *anim);
uint32_t kmp_draco_anim_timestamp_count(const KmpDracoAnimation *anim);
const float *kmp_draco_anim_timestamps(const KmpDracoAnimation *anim);
uint32_t kmp_draco_anim_track_count(const KmpDracoAnimation *anim);
int32_t kmp_draco_anim_track_unique_id(const KmpDracoAnimation *anim, uint32_t index);
int32_t kmp_draco_anim_track_type(const KmpDracoAnimation *anim, uint32_t index);
int32_t kmp_draco_anim_track_num_components(const KmpDracoAnimation *anim, uint32_t index);
int32_t kmp_draco_anim_track_data_type(const KmpDracoAnimation *anim, uint32_t index);
uint32_t kmp_draco_anim_track_value_count(const KmpDracoAnimation *anim, uint32_t index);
const float *kmp_draco_anim_track_values(const KmpDracoAnimation *anim, uint32_t index);

/**
 * Encode helpers. Attribute arrays are parallel; `values` is concatenation of
 * each attribute's floats in order. Options flat pack matches Kotlin EncodeOptions.toNativeFlat().
 * On success returns owned bytes (free with kmp_draco_bytes_free); on failure NULL.
 */
uint8_t *kmp_draco_encode_mesh(
    int32_t num_points,
    const int32_t *indices, uint32_t index_count,
    uint32_t attr_count,
    const int32_t *unique_ids,
    const int32_t *attr_types,
    const int32_t *num_components,
    const int32_t *data_types,
    const uint32_t *value_counts,
    const float *values,
    const int32_t *opts, uint32_t opts_len,
    size_t *out_len);

uint8_t *kmp_draco_encode_point_cloud(
    int32_t num_points,
    uint32_t attr_count,
    const int32_t *unique_ids,
    const int32_t *attr_types,
    const int32_t *num_components,
    const int32_t *data_types,
    const uint32_t *value_counts,
    const float *values,
    const int32_t *opts, uint32_t opts_len,
    size_t *out_len);

uint8_t *kmp_draco_encode_animation(
    int32_t num_frames,
    const float *timestamps, uint32_t timestamp_count,
    uint32_t track_count,
    const int32_t *unique_ids,
    const int32_t *attr_types,
    const int32_t *num_components,
    const int32_t *data_types,
    const uint32_t *value_counts,
    const float *values,
    const int32_t *opts, uint32_t opts_len,
    size_t *out_len);

#ifdef __cplusplus
}
#endif

#endif /* KMP_DRACO_NATIVE_H */
