//! Mesh / point-cloud / keyframe-animation encode (ADR 0004). ABI 3.

use draco_core::{
    DataType, DecoderBuffer, EncoderBuffer, EncoderOptions, GeometryAttributeType, KeyframeAnimation,
    KeyframeAnimationDecoder, KeyframeAnimationEncoder, Mesh, MeshEncoder, PointAttribute,
    PointCloud, PointCloudEncoder, PointIndex,
};

use crate::decode::{
    DecodedAttr, DecodedMeshNative, DecodedPointCloudNative, DecodeError, MetadataEntry,
};

#[derive(Debug, Clone, Default)]
pub struct EncodeOptionsNative {
    pub compression_level: i32,
    pub encoding_speed: i32,
    pub decoding_speed: i32,
    pub quantization_bits: i32,
    pub prediction_scheme: i32,
    pub prediction_search: Option<bool>,
    pub spatial_point_order: Option<bool>,
    pub attribute_quantization: Vec<(i32, i32)>,
}

#[derive(Debug)]
pub struct EncodeError(pub String);

impl std::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for EncodeError {}

impl From<DecodeError> for EncodeError {
    fn from(e: DecodeError) -> Self {
        EncodeError(e.0)
    }
}

#[derive(Debug, Clone)]
pub struct DecodedAnimationNative {
    pub num_frames: i32,
    pub timestamps: Vec<f32>,
    pub tracks: Vec<DecodedAttr>,
    pub metadata: Vec<MetadataEntry>,
}

/// Flat pack:
/// `[compressionLevel, encodingSpeed, decodingSpeed, quantizationBits,
///  predictionScheme, predictionSearch, spatialPointOrder, attrQuantCount,
///  attrIndex0, bits0, …]`
pub fn encode_options_from_flat(opts: &[i32]) -> Result<EncodeOptionsNative, EncodeError> {
    if opts.len() < 8 {
        return Err(EncodeError(format!(
            "encode options flat too short: {}",
            opts.len()
        )));
    }
    let attr_count = opts[7];
    if attr_count < 0 {
        return Err(EncodeError("negative attrQuantCount".into()));
    }
    let need = 8 + (attr_count as usize) * 2;
    if opts.len() < need {
        return Err(EncodeError(format!(
            "encode options flat truncated: have {} need {}",
            opts.len(),
            need
        )));
    }
    let mut attribute_quantization = Vec::with_capacity(attr_count as usize);
    let mut i = 8;
    for _ in 0..attr_count {
        attribute_quantization.push((opts[i], opts[i + 1]));
        i += 2;
    }
    Ok(EncodeOptionsNative {
        compression_level: opts[0],
        encoding_speed: opts[1],
        decoding_speed: opts[2],
        quantization_bits: opts[3],
        prediction_scheme: opts[4],
        prediction_search: match opts[5] {
            -1 => None,
            0 => Some(false),
            _ => Some(true),
        },
        spatial_point_order: match opts[6] {
            -1 => None,
            0 => Some(false),
            _ => Some(true),
        },
        attribute_quantization,
    })
}

fn to_encoder_options(opts: &EncodeOptionsNative) -> EncoderOptions {
    let mut out = EncoderOptions::new();
    if opts.compression_level >= 0 {
        out.set_compression_level(opts.compression_level);
    }
    if opts.encoding_speed >= 0 {
        out.set_global_int("encoding_speed", opts.encoding_speed);
    }
    if opts.decoding_speed >= 0 {
        out.set_global_int("decoding_speed", opts.decoding_speed);
    }
    if opts.quantization_bits >= 0 {
        out.set_global_int("quantization_bits", opts.quantization_bits);
    }
    if opts.prediction_scheme >= 0 {
        out.set_prediction_scheme(opts.prediction_scheme);
    }
    if let Some(v) = opts.prediction_search {
        out.set_prediction_search(v);
    }
    if let Some(v) = opts.spatial_point_order {
        out.set_spatial_point_order(v);
    }
    for &(att_id, bits) in &opts.attribute_quantization {
        if att_id >= 0 && bits >= 0 {
            out.set_attribute_quantization(att_id, bits);
        }
    }
    out
}

fn geometry_attr_type(code: i32) -> GeometryAttributeType {
    match code {
        0 => GeometryAttributeType::Position,
        1 => GeometryAttributeType::Normal,
        2 => GeometryAttributeType::Color,
        3 => GeometryAttributeType::TexCoord,
        4 => GeometryAttributeType::Generic,
        _ => GeometryAttributeType::Generic,
    }
}

fn data_type_from_code(code: i32) -> DataType {
    match code {
        1 => DataType::Int8,
        2 => DataType::Uint8,
        3 => DataType::Int16,
        4 => DataType::Uint16,
        5 => DataType::Int32,
        6 => DataType::Uint32,
        7 => DataType::Int64,
        8 => DataType::Uint64,
        9 => DataType::Float32,
        10 => DataType::Float64,
        11 => DataType::Bool,
        _ => DataType::Float32,
    }
}

fn build_float_attr(a: &DecodedAttr, num_points: usize) -> Result<PointAttribute, EncodeError> {
    let comps = a.num_components;
    if comps <= 0 {
        return Err(EncodeError("attribute num_components must be > 0".into()));
    }
    let comps_u = comps as usize;
    let expected = num_points.saturating_mul(comps_u);
    if a.values.len() < expected {
        return Err(EncodeError(format!(
            "attribute unique_id={} values too short: {} < {}",
            a.unique_id,
            a.values.len(),
            expected
        )));
    }
    let mut attr = PointAttribute::new();
    attr.init(
        geometry_attr_type(a.attr_type),
        comps as u8,
        DataType::Float32,
        false,
        num_points,
    );
    attr.buffer_mut()
        .update_f32s_le(0, &a.values[..expected]);
    attr.set_identity_mapping();
    attr.set_unique_id(a.unique_id);
    Ok(attr)
}

fn build_mesh(mesh: &DecodedMeshNative) -> Result<Mesh, EncodeError> {
    if mesh.num_points <= 0 {
        return Err(EncodeError("mesh num_points must be > 0".into()));
    }
    if mesh.indices.len() % 3 != 0 {
        return Err(EncodeError(format!(
            "mesh indices length {} not divisible by 3",
            mesh.indices.len()
        )));
    }
    if mesh.attributes.is_empty() {
        return Err(EncodeError("mesh has no attributes".into()));
    }
    let mut out = Mesh::new();
    let n = mesh.num_points as usize;
    for a in &mesh.attributes {
        out.add_attribute(build_float_attr(a, n)?);
    }
    for tri in mesh.indices.chunks_exact(3) {
        out.add_face([
            PointIndex(tri[0] as u32),
            PointIndex(tri[1] as u32),
            PointIndex(tri[2] as u32),
        ]);
    }
    Ok(out)
}

fn build_point_cloud(pc: &DecodedPointCloudNative) -> Result<PointCloud, EncodeError> {
    if pc.num_points <= 0 {
        return Err(EncodeError("point cloud num_points must be > 0".into()));
    }
    if pc.attributes.is_empty() {
        return Err(EncodeError("point cloud has no attributes".into()));
    }
    let mut out = PointCloud::new();
    out.set_num_points(pc.num_points as usize);
    let n = pc.num_points as usize;
    for a in &pc.attributes {
        out.add_attribute(build_float_attr(a, n)?);
    }
    Ok(out)
}

pub fn encode_mesh(
    mesh: &DecodedMeshNative,
    opts: &EncodeOptionsNative,
) -> Result<Vec<u8>, EncodeError> {
    let built = build_mesh(mesh)?;
    let options = to_encoder_options(opts);
    let mut encoder = MeshEncoder::new();
    encoder.set_mesh(built);
    let mut out = EncoderBuffer::new();
    encoder
        .encode(&options, &mut out)
        .map_err(|e| EncodeError(format!("mesh encode: {e}")))?;
    Ok(out.data().to_vec())
}

pub fn encode_point_cloud(
    pc: &DecodedPointCloudNative,
    opts: &EncodeOptionsNative,
) -> Result<Vec<u8>, EncodeError> {
    let built = build_point_cloud(pc)?;
    let options = to_encoder_options(opts);
    let mut encoder = PointCloudEncoder::new();
    encoder.set_point_cloud(built);
    let mut out = EncoderBuffer::new();
    encoder
        .encode(&options, &mut out)
        .map_err(|e| EncodeError(format!("point cloud encode: {e}")))?;
    Ok(out.data().to_vec())
}

fn attr_from_point_attribute(attr: &PointAttribute, num_frames: usize) -> DecodedAttr {
    let comps = attr.num_components() as i32;
    let values = if comps > 0 {
        attr.read_f32s(num_frames, comps as usize)
    } else {
        Vec::new()
    };
    DecodedAttr {
        unique_id: attr.unique_id(),
        attr_type: match attr.attribute_type() {
            GeometryAttributeType::Position => 0,
            GeometryAttributeType::Normal => 1,
            GeometryAttributeType::Color => 2,
            GeometryAttributeType::TexCoord => 3,
            GeometryAttributeType::Generic => 4,
            GeometryAttributeType::Invalid => -1,
        },
        num_components: comps,
        data_type: match attr.data_type() {
            DataType::Invalid => 0,
            DataType::Int8 => 1,
            DataType::Uint8 => 2,
            DataType::Int16 => 3,
            DataType::Uint16 => 4,
            DataType::Int32 => 5,
            DataType::Uint32 => 6,
            DataType::Int64 => 7,
            DataType::Uint64 => 8,
            DataType::Float32 => 9,
            DataType::Float64 => 10,
            DataType::Bool => 11,
        },
        values,
        raw_values: Vec::new(),
        transform: None,
        metadata: Vec::new(),
    }
}

pub fn decode_animation(bytes: &[u8]) -> Result<DecodedAnimationNative, EncodeError> {
    if bytes.is_empty() {
        return Err(EncodeError("empty Draco buffer".into()));
    }
    let mut buf = DecoderBuffer::new(bytes);
    let mut animation = KeyframeAnimation::new();
    let mut decoder = KeyframeAnimationDecoder::new();
    decoder
        .decode(&mut buf, &mut animation)
        .map_err(|e| EncodeError(format!("animation decode: {e}")))?;
    let num_frames = animation.num_frames();
    if num_frames <= 0 {
        return Err(EncodeError("animation has no frames".into()));
    }
    let n = num_frames as usize;
    let timestamps = match animation.timestamps() {
        Some(ts) => ts.read_f32s(n, 1),
        None => return Err(EncodeError("animation missing timestamps".into())),
    };
    let mut tracks = Vec::new();
    let pc = animation.point_cloud();
    for att_id in 0..pc.num_attributes() {
        let attr = pc.attribute(att_id);
        if attr.unique_id() == 0 {
            continue;
        }
        tracks.push(attr_from_point_attribute(attr, n));
    }
    Ok(DecodedAnimationNative {
        num_frames,
        timestamps,
        tracks,
        metadata: Vec::new(),
    })
}

pub fn encode_animation(
    anim: &DecodedAnimationNative,
    opts: &EncodeOptionsNative,
) -> Result<Vec<u8>, EncodeError> {
    if anim.num_frames <= 0 {
        return Err(EncodeError("animation num_frames must be > 0".into()));
    }
    if anim.timestamps.len() != anim.num_frames as usize {
        return Err(EncodeError(format!(
            "timestamps length {} != num_frames {}",
            anim.timestamps.len(),
            anim.num_frames
        )));
    }
    let mut animation = KeyframeAnimation::new();
    if !animation.set_timestamps(&anim.timestamps) {
        return Err(EncodeError("set_timestamps failed".into()));
    }
    for track in &anim.tracks {
        let comps = track.num_components;
        if comps <= 0 {
            return Err(EncodeError("track num_components must be > 0".into()));
        }
        let expected = (anim.num_frames as usize) * (comps as usize);
        if track.values.len() < expected {
            return Err(EncodeError(format!(
                "track unique_id={} values too short",
                track.unique_id
            )));
        }
        let dt = data_type_from_code(track.data_type);
        // Keyframe API expects typed slice length; float32 is the common path.
        if dt != DataType::Float32 && dt != DataType::Invalid {
            // Still encode as f32 values for roundtrip simplicity.
        }
        let id = animation.add_keyframes(DataType::Float32, comps as u32, &track.values[..expected]);
        if id < 0 {
            return Err(EncodeError(format!(
                "add_keyframes failed for unique_id={}",
                track.unique_id
            )));
        }
    }
    let options = to_encoder_options(opts);
    let mut encoder = KeyframeAnimationEncoder::new();
    let mut out = EncoderBuffer::new();
    encoder
        .encode_keyframe_animation(&animation, &options, &mut out)
        .map_err(|e| EncodeError(format!("animation encode: {e}")))?;
    Ok(out.data().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_mesh() -> DecodedMeshNative {
        DecodedMeshNative {
            num_points: 3,
            indices: vec![0, 1, 2],
            attributes: vec![DecodedAttr {
                unique_id: 0,
                attr_type: 0,
                num_components: 3,
                data_type: 9,
                values: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
                raw_values: vec![],
                transform: None,
                metadata: vec![],
            }],
            metadata: vec![],
        }
    }

    #[test]
    fn mesh_roundtrip() {
        let mesh = tiny_mesh();
        let bytes = encode_mesh(&mesh, &EncodeOptionsNative::default()).expect("encode");
        assert!(!bytes.is_empty());
        let decoded = crate::decode::decode_mesh(&bytes).expect("decode");
        assert_eq!(decoded.num_points, 3);
        assert_eq!(decoded.indices, vec![0, 1, 2]);
    }

    #[test]
    fn pc_roundtrip() {
        let pc = DecodedPointCloudNative {
            num_points: 3,
            attributes: tiny_mesh().attributes,
            metadata: vec![],
        };
        let bytes = encode_point_cloud(&pc, &EncodeOptionsNative::default()).expect("encode");
        let decoded = crate::decode::decode_point_cloud(&bytes).expect("decode");
        assert_eq!(decoded.num_points, 3);
    }

    #[test]
    fn animation_roundtrip() {
        let anim = DecodedAnimationNative {
            num_frames: 3,
            timestamps: vec![0.0, 0.5, 1.0],
            tracks: vec![DecodedAttr {
                unique_id: 1,
                attr_type: 4,
                num_components: 3,
                data_type: 9,
                values: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
                raw_values: vec![],
                transform: None,
                metadata: vec![],
            }],
            metadata: vec![],
        };
        let bytes = encode_animation(&anim, &EncodeOptionsNative::default()).expect("encode");
        let decoded = decode_animation(&bytes).expect("decode");
        assert_eq!(decoded.num_frames, 3);
        assert_eq!(decoded.timestamps.len(), 3);
        assert_eq!(decoded.tracks.len(), 1);
    }
}
