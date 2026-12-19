//! kmp_draco_native · Draco bitstream encode/decode (ADR 0001–0004).

mod decode;
mod encode;

pub use decode::{
    decode_mesh, decode_mesh_with_options, decode_point_cloud, decode_point_cloud_with_options,
    peek_geometry_kind, AttrTransformNative, DecodeError, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative, GeometryKind, MetadataEntry,
};
pub use encode::{
    decode_animation, encode_animation, encode_mesh, encode_options_from_flat, encode_point_cloud,
    DecodedAnimationNative, EncodeError, EncodeOptionsNative,
};

#[cfg(target_os = "android")]
mod android_jni;

#[cfg(not(target_arch = "wasm32"))]
mod c_api;

#[cfg(target_arch = "wasm32")]
mod wasm_exports;
