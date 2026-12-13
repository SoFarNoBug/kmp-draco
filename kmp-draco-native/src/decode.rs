//! Mesh / point-cloud decode → flat attribute arrays (unique_id keyed). ADR 0003.

use std::str;

use draco_core::attribute_transform::AttributeTransformType;
use draco_core::{
    DataType, DecoderBuffer, FaceIndex, GeometryAttributeType, GeometryMetadata, Mesh, MeshDecoder,
    Metadata, PointAttribute, PointCloud, PointCloudDecoder,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryKind {
    Mesh,
    PointCloud,
}

#[derive(Debug, Clone, Default)]
pub struct DecodeOptions {
    /// AttrType codes (0=POSITION …) to pass to `set_skip_attribute_transform`.
    pub skip_transform_attr_types: Vec<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct MetadataEntry {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct AttrTransformNative {
    pub transform_type: i32,
    pub quantization_bits: i32,
    pub min_values: Vec<f32>,
    pub range: f32,
}

#[derive(Debug, Clone)]
pub struct DecodedAttr {
    pub unique_id: u32,
    pub attr_type: i32,
    pub num_components: i32,
    pub data_type: i32,
    pub values: Vec<f32>,
    pub raw_values: Vec<i32>,
    pub transform: Option<AttrTransformNative>,
    pub metadata: Vec<MetadataEntry>,
}

#[derive(Debug, Clone)]
pub struct DecodedMeshNative {
    pub num_points: i32,
    pub indices: Vec<i32>,
    pub attributes: Vec<DecodedAttr>,
    pub metadata: Vec<MetadataEntry>,
}

#[derive(Debug, Clone)]
pub struct DecodedPointCloudNative {
    pub num_points: i32,
    pub attributes: Vec<DecodedAttr>,
    pub metadata: Vec<MetadataEntry>,
}

#[derive(Debug)]
pub struct DecodeError(pub String);

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for DecodeError {}

fn attr_type_code(t: GeometryAttributeType) -> i32 {
    match t {
        GeometryAttributeType::Position => 0,
        GeometryAttributeType::Normal => 1,
        GeometryAttributeType::Color => 2,
        GeometryAttributeType::TexCoord => 3,
        GeometryAttributeType::Generic => 4,
        GeometryAttributeType::Invalid => -1,
    }
}

fn geometry_attr_type(code: i32) -> Option<GeometryAttributeType> {
    match code {
        0 => Some(GeometryAttributeType::Position),
        1 => Some(GeometryAttributeType::Normal),
        2 => Some(GeometryAttributeType::Color),
        3 => Some(GeometryAttributeType::TexCoord),
        4 => Some(GeometryAttributeType::Generic),
        _ => None,
    }
}

fn data_type_code(t: DataType) -> i32 {
    match t {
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
    }
}

/// Peek Draco header geometry type (byte[7]): 0 = point cloud, 1 = triangular mesh.
pub fn peek_geometry_kind(bytes: &[u8]) -> Result<GeometryKind, DecodeError> {
    if bytes.len() < 8 {
        return Err(DecodeError("Draco buffer too short for header".into()));
    }
    if &bytes[0..5] != b"DRACO" {
        return Err(DecodeError("invalid Draco magic".into()));
    }
    match bytes[7] {
        0 => Ok(GeometryKind::PointCloud),
        1 => Ok(GeometryKind::Mesh),
        other => Err(DecodeError(format!("invalid geometry type byte: {other}"))),
    }
}

fn bytes_to_display(v: &[u8]) -> String {
    if let Ok(s) = str::from_utf8(v) {
        if s.chars()
            .all(|c| !c.is_control() || c == '\n' || c == '\t' || c == '\r')
        {
            return s.to_string();
        }
    }
    v.iter().map(|b| format!("{b:02x}")).collect()
}

fn flatten_metadata(meta: &Metadata) -> Vec<MetadataEntry> {
    meta.entries()
        .iter()
        .map(|(k, v)| MetadataEntry {
            key: k.clone(),
            value: bytes_to_display(v),
        })
        .collect()
}

fn geometry_metadata_entries(gm: Option<&GeometryMetadata>) -> Vec<MetadataEntry> {
    gm.map(|g| flatten_metadata(g.metadata()))
        .unwrap_or_default()
}

fn attr_metadata_for(pc: &PointCloud, unique_id: u32) -> Vec<MetadataEntry> {
    pc.attribute_metadata_by_unique_id(unique_id)
        .map(|am| flatten_metadata(am.metadata()))
        .unwrap_or_default()
}

fn extract_transform(attr: &PointAttribute) -> Option<AttrTransformNative> {
    let data = attr.attribute_transform_data()?;
    let tt = data.transform_type();
    let transform_type = match tt {
        AttributeTransformType::InvalidTransform => -1,
        AttributeTransformType::NoTransform => 0,
        AttributeTransformType::QuantizationTransform => 1,
        AttributeTransformType::OctahedronTransform => 2,
    };
    if tt == AttributeTransformType::QuantizationTransform {
        let bits = data.get_parameter_value::<i32>(0).unwrap_or(0);
        let comps = attr.num_components() as usize;
        let mut min_values = Vec::with_capacity(comps);
        let mut offset = 4usize;
        for _ in 0..comps {
            min_values.push(data.get_parameter_value::<f32>(offset).unwrap_or(0.0));
            offset += 4;
        }
        let range = data.get_parameter_value::<f32>(offset).unwrap_or(0.0);
        Some(AttrTransformNative {
            transform_type,
            quantization_bits: bits,
            min_values,
            range,
        })
    } else {
        Some(AttrTransformNative {
            transform_type,
            quantization_bits: 0,
            min_values: Vec::new(),
            range: 0.0,
        })
    }
}

fn i32_from_i64(v: i64) -> Result<i32, DecodeError> {
    i32::try_from(v)
        .map_err(|_| DecodeError(format!("skip transform: raw value {v} does not fit in i32")))
}

fn i32_from_u64(v: u64) -> Result<i32, DecodeError> {
    i32::try_from(v)
        .map_err(|_| DecodeError(format!("skip transform: raw value {v} does not fit in i32")))
}

fn read_raw_i32s(attr: &PointAttribute, num_points: usize) -> Result<Vec<i32>, DecodeError> {
    let comps = attr.num_components() as usize;
    if comps == 0 || num_points == 0 {
        return Ok(Vec::new());
    }
    let dt = attr.data_type();
    let read_fail = || {
        DecodeError(format!(
            "skip transform: failed to read integer values (data_type={})",
            data_type_code(dt)
        ))
    };
    let not_int = || {
        DecodeError(format!(
            "skip transform: attribute is not integer (data_type={})",
            data_type_code(dt)
        ))
    };
    match dt {
        DataType::Int8 => Ok(attr
            .read_values::<i8>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32::from)
            .collect()),
        DataType::Uint8 => Ok(attr
            .read_values::<u8>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32::from)
            .collect()),
        DataType::Int16 => Ok(attr
            .read_values::<i16>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32::from)
            .collect()),
        DataType::Uint16 => Ok(attr
            .read_values::<u16>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32::from)
            .collect()),
        DataType::Int32 => attr.read_values::<i32>(num_points).map_err(|_| read_fail()),
        DataType::Uint32 => attr
            .read_values::<u32>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(|v| i32_from_u64(u64::from(v)))
            .collect(),
        DataType::Int64 => attr
            .read_values::<i64>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32_from_i64)
            .collect(),
        DataType::Uint64 => attr
            .read_values::<u64>(num_points)
            .map_err(|_| read_fail())?
            .into_iter()
            .map(i32_from_u64)
            .collect(),
        DataType::Bool | DataType::Float32 | DataType::Float64 | DataType::Invalid => {
            Err(not_int())
        }
    }
}

fn should_skip(options: &DecodeOptions, attr_type: GeometryAttributeType) -> bool {
    let code = attr_type_code(attr_type);
    options.skip_transform_attr_types.contains(&code)
}

fn apply_skip_options_mesh(decoder: &mut MeshDecoder, options: &DecodeOptions) {
    for code in &options.skip_transform_attr_types {
        if let Some(t) = geometry_attr_type(*code) {
            decoder.set_skip_attribute_transform(t);
        }
    }
}

fn apply_skip_options_pc(decoder: &mut PointCloudDecoder, options: &DecodeOptions) {
    for code in &options.skip_transform_attr_types {
        if let Some(t) = geometry_attr_type(*code) {
            decoder.set_skip_attribute_transform(t);
        }
    }
}

fn extract_attributes(
    pc: &PointCloud,
    options: &DecodeOptions,
) -> Result<Vec<DecodedAttr>, DecodeError> {
    let num_points = pc.num_points();
    let mut attributes = Vec::with_capacity(pc.num_attributes() as usize);
    for att_id in 0..pc.num_attributes() {
        let attr = pc.attribute(att_id);
        let comps = attr.num_components() as usize;
        if comps == 0 {
            continue;
        }
        let attr_type = attr.attribute_type();
        let skip = should_skip(options, attr_type);
        let (values, raw_values, transform) = if skip {
            (
                Vec::new(),
                read_raw_i32s(attr, num_points)?,
                extract_transform(attr),
            )
        } else {
            (attr.read_f32s(num_points, comps), Vec::new(), None)
        };
        let unique_id = attr.unique_id();
        attributes.push(DecodedAttr {
            unique_id,
            attr_type: attr_type_code(attr_type),
            num_components: comps as i32,
            data_type: data_type_code(attr.data_type()),
            values,
            raw_values,
            transform,
            metadata: attr_metadata_for(pc, unique_id),
        });
    }
    Ok(attributes)
}

fn require_position(pc: &PointCloud) -> Result<(), DecodeError> {
    let pos_id = pc.named_attribute_id(GeometryAttributeType::Position);
    if pos_id < 0 {
        return Err(DecodeError(
            "decoded geometry has no POSITION attribute".into(),
        ));
    }
    Ok(())
}

/// Decode a Draco triangle-mesh bitstream.
pub fn decode_mesh(bytes: &[u8]) -> Result<DecodedMeshNative, DecodeError> {
    decode_mesh_with_options(bytes, &DecodeOptions::default())
}

pub fn decode_mesh_with_options(
    bytes: &[u8],
    options: &DecodeOptions,
) -> Result<DecodedMeshNative, DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError("empty Draco buffer".into()));
    }
    match peek_geometry_kind(bytes)? {
        GeometryKind::Mesh => {}
        GeometryKind::PointCloud => {
            return Err(DecodeError(
                "point cloud bitstream: use decodePointCloud".into(),
            ));
        }
    }

    let mut buffer = DecoderBuffer::new(bytes);
    let mut mesh = Mesh::new();
    let mut decoder = MeshDecoder::new();
    apply_skip_options_mesh(&mut decoder, options);
    decoder
        .decode(&mut buffer, &mut mesh)
        .map_err(|e| DecodeError(format!("MeshDecoder failed: {e}")))?;

    let num_points = mesh.num_points();
    if num_points == 0 {
        return Err(DecodeError("decoded mesh has 0 points".into()));
    }
    require_position(&mesh)?;

    let num_faces = mesh.num_faces();
    let mut indices = Vec::with_capacity(num_faces * 3);
    for fi in 0..num_faces {
        let face = mesh.face(FaceIndex(fi as u32));
        for corner in face {
            indices.push(corner.0 as i32);
        }
    }

    let metadata = geometry_metadata_entries(mesh.metadata());
    let attributes = extract_attributes(&mesh, options)?;

    Ok(DecodedMeshNative {
        num_points: num_points as i32,
        indices,
        attributes,
        metadata,
    })
}

/// Decode a Draco point-cloud bitstream.
pub fn decode_point_cloud(bytes: &[u8]) -> Result<DecodedPointCloudNative, DecodeError> {
    decode_point_cloud_with_options(bytes, &DecodeOptions::default())
}

pub fn decode_point_cloud_with_options(
    bytes: &[u8],
    options: &DecodeOptions,
) -> Result<DecodedPointCloudNative, DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError("empty Draco buffer".into()));
    }
    match peek_geometry_kind(bytes)? {
        GeometryKind::PointCloud => {}
        GeometryKind::Mesh => {
            return Err(DecodeError(
                "mesh bitstream: use decode (not decodePointCloud)".into(),
            ));
        }
    }

    let mut buffer = DecoderBuffer::new(bytes);
    let mut pc = PointCloud::new();
    let mut decoder = PointCloudDecoder::new();
    apply_skip_options_pc(&mut decoder, options);
    decoder
        .decode(&mut buffer, &mut pc)
        .map_err(|e| DecodeError(format!("PointCloudDecoder failed: {e}")))?;

    let num_points = pc.num_points();
    if num_points == 0 {
        return Err(DecodeError("decoded point cloud has 0 points".into()));
    }
    require_position(&pc)?;

    let metadata = geometry_metadata_entries(pc.metadata());
    let attributes = extract_attributes(&pc, options)?;

    Ok(DecodedPointCloudNative {
        num_points: num_points as i32,
        attributes,
        metadata,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tokyo() -> Vec<u8> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/tokyo_prim0.drc");
        std::fs::read(&path).expect("tokyo fixture")
    }

    #[test]
    fn tokyo_prim0_has_position() {
        let mesh = decode_mesh(&tokyo()).expect("decode");
        assert!(mesh.num_points > 0);
        assert!(!mesh.indices.is_empty());
        let pos = mesh
            .attributes
            .iter()
            .find(|a| a.unique_id == 2 || a.attr_type == 0)
            .expect("POSITION attr");
        assert_eq!(pos.num_components, 3);
        assert_eq!(pos.values.len(), mesh.num_points as usize * 3);
        assert!(pos.raw_values.is_empty());
    }

    #[test]
    fn empty_fails() {
        assert!(decode_mesh(&[]).is_err());
        assert!(decode_point_cloud(&[]).is_err());
    }

    #[test]
    fn mesh_api_rejects_point_cloud_header() {
        // Minimal fake PC header: DRACO + ver + type0
        let mut bytes = Vec::from(&b"DRACO"[..]);
        bytes.push(2); // major
        bytes.push(2); // minor
        bytes.push(0); // point cloud
        bytes.push(0); // method
        bytes.extend_from_slice(&0u16.to_le_bytes()); // flags
        let err = decode_mesh(&bytes).unwrap_err();
        assert!(err.0.contains("point cloud"), "{}", err.0);
    }

    #[test]
    fn peek_tokyo_is_mesh() {
        assert_eq!(peek_geometry_kind(&tokyo()).unwrap(), GeometryKind::Mesh);
    }

    fn tiny_pc() -> Vec<u8> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/tiny_pc.drc");
        std::fs::read(&path).expect("tiny_pc fixture")
    }

    #[test]
    fn tiny_pc_decodes() {
        let cloud = decode_point_cloud(&tiny_pc()).expect("decode pc");
        assert_eq!(cloud.num_points, 3);
        let pos = cloud
            .attributes
            .iter()
            .find(|a| a.attr_type == 0)
            .expect("POSITION");
        assert_eq!(pos.values.len(), 9);
    }

    #[test]
    fn pc_api_rejects_mesh() {
        let err = decode_point_cloud(&tokyo()).unwrap_err();
        assert!(err.0.contains("mesh"), "{}", err.0);
    }

    #[test]
    fn mesh_api_rejects_tiny_pc() {
        let err = decode_mesh(&tiny_pc()).unwrap_err();
        assert!(err.0.contains("point cloud"), "{}", err.0);
    }

    #[test]
    fn tokyo_skip_position_has_raw_integers() {
        let opts = DecodeOptions {
            skip_transform_attr_types: vec![0],
        };
        let mesh = decode_mesh_with_options(&tokyo(), &opts).expect("skip decode");
        let pos = mesh
            .attributes
            .iter()
            .find(|a| a.attr_type == 0)
            .expect("POSITION");
        assert!(pos.values.is_empty(), "skip path must not fill floats");
        assert_eq!(pos.raw_values.len(), mesh.num_points as usize * 3);
        assert!(pos.transform.is_some());
    }

    #[test]
    fn tiny_pc_skip_position_fails_loud_if_not_integer() {
        let opts = DecodeOptions {
            skip_transform_attr_types: vec![0],
        };
        match decode_point_cloud_with_options(&tiny_pc(), &opts) {
            Ok(cloud) => {
                let pos = cloud
                    .attributes
                    .iter()
                    .find(|a| a.attr_type == 0)
                    .expect("POSITION");
                assert!(pos.values.is_empty());
                assert_eq!(pos.raw_values.len(), cloud.num_points as usize * 3);
            }
            Err(e) => assert!(
                e.0.contains("skip transform"),
                "skip failure must name skip path: {}",
                e.0
            ),
        }
    }
}
