//! kmp_draco_native · Draco bitstream → per-attribute buffers (ADR 0001 / 0002 / 0003).

mod decode;

pub use decode::{
    decode_mesh, decode_mesh_with_options, decode_point_cloud, decode_point_cloud_with_options,
    peek_geometry_kind, AttrTransformNative, DecodeError, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative, GeometryKind, MetadataEntry,
};

#[cfg(target_os = "android")]
mod android_jni;

#[cfg(not(target_arch = "wasm32"))]
mod c_api;

#[cfg(target_arch = "wasm32")]
mod wasm_exports;
