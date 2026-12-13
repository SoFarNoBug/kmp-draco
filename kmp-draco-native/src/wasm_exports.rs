//! H5: wasm-bindgen decode surface (not the C header). ABI 2.

use js_sys::{Array, Float32Array, Int32Array, Uint8Array};
use wasm_bindgen::prelude::*;

use crate::decode::{
    decode_mesh_with_options, decode_point_cloud_with_options, DecodeOptions, DecodedAttr,
};

fn options_from_mask(skip_attr_mask: u32) -> DecodeOptions {
    let mut skip = Vec::new();
    for code in 0..5 {
        if skip_attr_mask & (1u32 << code) != 0 {
            skip.push(code as i32);
        }
    }
    DecodeOptions {
        skip_transform_attr_types: skip,
    }
}

fn copy_u8(bytes: &Uint8Array) -> Vec<u8> {
    let mut buf = vec![0u8; bytes.length() as usize];
    bytes.copy_to(&mut buf);
    buf
}

fn js_attr(a: DecodedAttr) -> JsDecodedAttribute {
    let values = Float32Array::new_with_length(a.values.len() as u32);
    for (i, v) in a.values.iter().enumerate() {
        values.set_index(i as u32, *v);
    }
    let raw = Int32Array::new_with_length(a.raw_values.len() as u32);
    for (i, v) in a.raw_values.iter().enumerate() {
        raw.set_index(i as u32, *v);
    }
    let (tt, bits, mins, range) = match a.transform {
        Some(t) => {
            let mins_arr = Float32Array::new_with_length(t.min_values.len() as u32);
            for (i, v) in t.min_values.iter().enumerate() {
                mins_arr.set_index(i as u32, *v);
            }
            (t.transform_type, t.quantization_bits, mins_arr, t.range)
        }
        None => (-1, 0, Float32Array::new_with_length(0), 0.0),
    };
    let meta = Array::new();
    for e in a.metadata {
        let pair = Array::new();
        pair.push(&JsValue::from_str(&e.key));
        pair.push(&JsValue::from_str(&e.value));
        meta.push(&pair);
    }
    JsDecodedAttribute {
        unique_id: a.unique_id as i32,
        attr_type: a.attr_type,
        num_components: a.num_components,
        data_type: a.data_type,
        values,
        raw_values: raw,
        transform_type: tt,
        quantization_bits: bits,
        min_values: mins,
        range,
        metadata: meta,
    }
}

#[wasm_bindgen]
pub struct JsDecodedAttribute {
    unique_id: i32,
    attr_type: i32,
    num_components: i32,
    data_type: i32,
    values: Float32Array,
    raw_values: Int32Array,
    transform_type: i32,
    quantization_bits: i32,
    min_values: Float32Array,
    range: f32,
    metadata: Array,
}

#[wasm_bindgen]
impl JsDecodedAttribute {
    #[wasm_bindgen(getter, js_name = uniqueId)]
    pub fn unique_id(&self) -> i32 {
        self.unique_id
    }
    #[wasm_bindgen(getter, js_name = attrType)]
    pub fn attr_type(&self) -> i32 {
        self.attr_type
    }
    #[wasm_bindgen(getter, js_name = numComponents)]
    pub fn num_components(&self) -> i32 {
        self.num_components
    }
    #[wasm_bindgen(getter, js_name = dataType)]
    pub fn data_type(&self) -> i32 {
        self.data_type
    }
    #[wasm_bindgen(getter)]
    pub fn values(&self) -> Float32Array {
        self.values.clone()
    }
    #[wasm_bindgen(getter, js_name = rawValues)]
    pub fn raw_values(&self) -> Int32Array {
        self.raw_values.clone()
    }
    #[wasm_bindgen(getter, js_name = transformType)]
    pub fn transform_type(&self) -> i32 {
        self.transform_type
    }
    #[wasm_bindgen(getter, js_name = quantizationBits)]
    pub fn quantization_bits(&self) -> i32 {
        self.quantization_bits
    }
    #[wasm_bindgen(getter, js_name = minValues)]
    pub fn min_values(&self) -> Float32Array {
        self.min_values.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn range(&self) -> f32 {
        self.range
    }
    #[wasm_bindgen(getter)]
    pub fn metadata(&self) -> Array {
        self.metadata.clone()
    }
}

#[wasm_bindgen]
pub struct JsDecodedMesh {
    num_points: i32,
    indices: Int32Array,
    attributes: Array,
    metadata: Array,
}

#[wasm_bindgen]
impl JsDecodedMesh {
    #[wasm_bindgen(getter, js_name = numPoints)]
    pub fn num_points(&self) -> i32 {
        self.num_points
    }
    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> Int32Array {
        self.indices.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn attributes(&self) -> Array {
        self.attributes.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn metadata(&self) -> Array {
        self.metadata.clone()
    }
}

#[wasm_bindgen]
pub struct JsDecodedPointCloud {
    num_points: i32,
    attributes: Array,
    metadata: Array,
}

#[wasm_bindgen]
impl JsDecodedPointCloud {
    #[wasm_bindgen(getter, js_name = numPoints)]
    pub fn num_points(&self) -> i32 {
        self.num_points
    }
    #[wasm_bindgen(getter)]
    pub fn attributes(&self) -> Array {
        self.attributes.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn metadata(&self) -> Array {
        self.metadata.clone()
    }
}

fn meta_js(entries: Vec<crate::decode::MetadataEntry>) -> Array {
    let meta = Array::new();
    for e in entries {
        let pair = Array::new();
        pair.push(&JsValue::from_str(&e.key));
        pair.push(&JsValue::from_str(&e.value));
        meta.push(&pair);
    }
    meta
}

#[wasm_bindgen(js_name = kmpDracoDecode)]
pub fn kmp_draco_decode_js(bytes: Uint8Array) -> Result<JsDecodedMesh, JsValue> {
    kmp_draco_decode_with_options_js(bytes, 0)
}

#[wasm_bindgen(js_name = kmpDracoDecodeWithOptions)]
pub fn kmp_draco_decode_with_options_js(
    bytes: Uint8Array,
    skip_attr_mask: u32,
) -> Result<JsDecodedMesh, JsValue> {
    let buf = copy_u8(&bytes);
    let mesh = decode_mesh_with_options(&buf, &options_from_mask(skip_attr_mask))
        .map_err(|e| JsValue::from_str(&e.0))?;
    let indices = Int32Array::new_with_length(mesh.indices.len() as u32);
    for (i, v) in mesh.indices.iter().enumerate() {
        indices.set_index(i as u32, *v);
    }
    let attrs = Array::new();
    for a in mesh.attributes {
        attrs.push(&JsValue::from(js_attr(a)));
    }
    Ok(JsDecodedMesh {
        num_points: mesh.num_points,
        indices,
        attributes: attrs,
        metadata: meta_js(mesh.metadata),
    })
}

#[wasm_bindgen(js_name = kmpDracoDecodePointCloud)]
pub fn kmp_draco_decode_pc_js(bytes: Uint8Array) -> Result<JsDecodedPointCloud, JsValue> {
    kmp_draco_decode_pc_with_options_js(bytes, 0)
}

#[wasm_bindgen(js_name = kmpDracoDecodePointCloudWithOptions)]
pub fn kmp_draco_decode_pc_with_options_js(
    bytes: Uint8Array,
    skip_attr_mask: u32,
) -> Result<JsDecodedPointCloud, JsValue> {
    let buf = copy_u8(&bytes);
    let pc = decode_point_cloud_with_options(&buf, &options_from_mask(skip_attr_mask))
        .map_err(|e| JsValue::from_str(&e.0))?;
    let attrs = Array::new();
    for a in pc.attributes {
        attrs.push(&JsValue::from(js_attr(a)));
    }
    Ok(JsDecodedPointCloud {
        num_points: pc.num_points,
        attributes: attrs,
        metadata: meta_js(pc.metadata),
    })
}

#[wasm_bindgen(js_name = kmpDracoAbiVersion)]
pub fn kmp_draco_abi_version_js() -> u32 {
    2
}
