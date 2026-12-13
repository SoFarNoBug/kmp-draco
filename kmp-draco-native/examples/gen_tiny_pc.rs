//! One-shot: write testdata/tiny_pc.drc (3 points, POSITION only).
//! cargo run --example gen_tiny_pc --features gen-fixtures

use draco_core::{
    DataType, EncoderBuffer, EncoderOptions, GeometryAttributeType, PointAttribute, PointCloud,
    PointCloudEncoder,
};
use std::path::PathBuf;

fn main() {
    let mut pc = PointCloud::new();
    pc.set_num_points(3);
    let mut pos = PointAttribute::new();
    pos.init(
        GeometryAttributeType::Position,
        3,
        DataType::Float32,
        false,
        3,
    );
    let coords: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let bytes: Vec<u8> = coords.iter().flat_map(|v| v.to_le_bytes()).collect();
    pos.buffer_mut().write(0, &bytes);
    pos.set_unique_id(0);
    pc.add_attribute(pos);

    let mut encoder = PointCloudEncoder::new();
    encoder.set_point_cloud(pc);
    let options = EncoderOptions::new();
    let mut out = EncoderBuffer::new();
    encoder
        .encode(&options, &mut out)
        .expect("encode point cloud");

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/tiny_pc.drc");
    std::fs::write(&path, out.data()).expect("write fixture");
    println!("wrote {} ({} bytes)", path.display(), out.data().len());
}
