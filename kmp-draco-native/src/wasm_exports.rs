//! H5: wasm-bindgen encode/decode surface (not the C header). ABI 3.

use js_sys::{Array, Float32Array, Int32Array, Uint8Array};
use wasm_bindgen::prelude::*;

use crate::decode::{
    decode_mesh_with_options, decode_point_cloud_with_options, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative,
};
use crate::encode::{
    decode_animation, encode_animation, encode_mesh, encode_options_from_flat, encode_point_cloud,
    DecodedAnimationNative, EncodeOptionsNative,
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

fn copy_i32(arr: &Int32Array) -> Vec<i32> {
    let mut buf = vec![0i32; arr.length() as usize];
    arr.copy_to(&mut buf);
    buf
}

fn copy_f32(arr: &Float32Array) -> Vec<f32> {
    let mut buf = vec![0f32; arr.length() as usize];
    arr.copy_to(&mut buf);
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

#[wasm_bindgen]
pub struct JsDecodedAnimation {
    num_frames: i32,
    timestamps: Float32Array,
    tracks: Array,
    metadata: Array,
}

#[wasm_bindgen]
impl JsDecodedAnimation {
    #[wasm_bindgen(getter, js_name = numFrames)]
    pub fn num_frames(&self) -> i32 {
        self.num_frames
    }
    #[wasm_bindgen(getter)]
    pub fn timestamps(&self) -> Float32Array {
        self.timestamps.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn tracks(&self) -> Array {
        self.tracks.clone()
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

fn mesh_to_js(mesh: DecodedMeshNative) -> JsDecodedMesh {
    let indices = Int32Array::new_with_length(mesh.indices.len() as u32);
    for (i, v) in mesh.indices.iter().enumerate() {
        indices.set_index(i as u32, *v);
    }
    let attrs = Array::new();
    for a in mesh.attributes {
        attrs.push(&JsValue::from(js_attr(a)));
    }
    JsDecodedMesh {
        num_points: mesh.num_points,
        indices,
        attributes: attrs,
        metadata: meta_js(mesh.metadata),
    }
}

fn pc_to_js(pc: DecodedPointCloudNative) -> JsDecodedPointCloud {
    let attrs = Array::new();
    for a in pc.attributes {
        attrs.push(&JsValue::from(js_attr(a)));
    }
    JsDecodedPointCloud {
        num_points: pc.num_points,
        attributes: attrs,
        metadata: meta_js(pc.metadata),
    }
}

fn anim_to_js(anim: DecodedAnimationNative) -> JsDecodedAnimation {
    let timestamps = Float32Array::new_with_length(anim.timestamps.len() as u32);
    for (i, v) in anim.timestamps.iter().enumerate() {
        timestamps.set_index(i as u32, *v);
    }
    let tracks = Array::new();
    for a in anim.tracks {
        tracks.push(&JsValue::from(js_attr(a)));
    }
    JsDecodedAnimation {
        num_frames: anim.num_frames,
        timestamps,
        tracks,
        metadata: meta_js(anim.metadata),
    }
}

fn attrs_from_js(attrs: &Array) -> Result<Vec<DecodedAttr>, JsValue> {
    let mut out = Vec::with_capacity(attrs.length() as usize);
    for i in 0..attrs.length() {
        let a = attrs.get(i);
        let unique_id = js_sys::Reflect::get(&a, &JsValue::from_str("uniqueId"))
            .ok()
            .and_then(|v| v.as_f64())
            .ok_or_else(|| JsValue::from_str("attr.uniqueId"))? as u32;
        let attr_type = js_sys::Reflect::get(&a, &JsValue::from_str("attrType"))
            .ok()
            .and_then(|v| v.as_f64())
            .ok_or_else(|| JsValue::from_str("attr.attrType"))? as i32;
        let num_components = js_sys::Reflect::get(&a, &JsValue::from_str("numComponents"))
            .ok()
            .and_then(|v| v.as_f64())
            .ok_or_else(|| JsValue::from_str("attr.numComponents"))? as i32;
        let data_type = js_sys::Reflect::get(&a, &JsValue::from_str("dataType"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(9.0) as i32;
        let values_val = js_sys::Reflect::get(&a, &JsValue::from_str("values"))
            .map_err(|_| JsValue::from_str("attr.values"))?;
        let values_arr = Float32Array::new(&values_val);
        out.push(DecodedAttr {
            unique_id,
            attr_type,
            num_components,
            data_type,
            values: copy_f32(&values_arr),
            raw_values: Vec::new(),
            transform: None,
            metadata: Vec::new(),
        });
    }
    Ok(out)
}

fn opts_from_js(opts: &Int32Array) -> Result<EncodeOptionsNative, JsValue> {
    let flat = copy_i32(opts);
    if flat.is_empty() {
        return Ok(EncodeOptionsNative::default());
    }
    encode_options_from_flat(&flat).map_err(|e| JsValue::from_str(&e.0))
}

fn bytes_to_u8(bytes: &[u8]) -> Uint8Array {
    let out = Uint8Array::new_with_length(bytes.len() as u32);
    out.copy_from(bytes);
    out
}

#[wasm_bindgen(js_name = kmpDracoDecodeMesh)]
pub fn kmp_draco_decode_mesh_js(bytes: Uint8Array) -> Result<JsDecodedMesh, JsValue> {
    kmp_draco_decode_mesh_with_options_js(bytes, 0)
}

#[wasm_bindgen(js_name = kmpDracoDecodeMeshWithOptions)]
pub fn kmp_draco_decode_mesh_with_options_js(
    bytes: Uint8Array,
    skip_attr_mask: u32,
) -> Result<JsDecodedMesh, JsValue> {
    let buf = copy_u8(&bytes);
    let mesh = decode_mesh_with_options(&buf, &options_from_mask(skip_attr_mask))
        .map_err(|e| JsValue::from_str(&e.0))?;
    Ok(mesh_to_js(mesh))
}

/// Backward-compatible alias for mesh decode.
#[wasm_bindgen(js_name = kmpDracoDecode)]
pub fn kmp_draco_decode_js(bytes: Uint8Array) -> Result<JsDecodedMesh, JsValue> {
    kmp_draco_decode_mesh_js(bytes)
}

#[wasm_bindgen(js_name = kmpDracoDecodeWithOptions)]
pub fn kmp_draco_decode_with_options_js(
    bytes: Uint8Array,
    skip_attr_mask: u32,
) -> Result<JsDecodedMesh, JsValue> {
    kmp_draco_decode_mesh_with_options_js(bytes, skip_attr_mask)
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
    Ok(pc_to_js(pc))
}

#[wasm_bindgen(js_name = kmpDracoDecodeAnimation)]
pub fn kmp_draco_decode_anim_js(bytes: Uint8Array) -> Result<JsDecodedAnimation, JsValue> {
    let buf = copy_u8(&bytes);
    let anim = decode_animation(&buf).map_err(|e| JsValue::from_str(&e.0))?;
    Ok(anim_to_js(anim))
}

#[wasm_bindgen(js_name = kmpDracoEncodeMesh)]
pub fn kmp_draco_encode_mesh_js(mesh: JsValue, opts: Int32Array) -> Result<Uint8Array, JsValue> {
    let num_points = js_sys::Reflect::get(&mesh, &JsValue::from_str("numPoints"))
        .ok()
        .and_then(|v| v.as_f64())
        .ok_or_else(|| JsValue::from_str("mesh.numPoints"))? as i32;
    let indices_val = js_sys::Reflect::get(&mesh, &JsValue::from_str("indices"))
        .map_err(|_| JsValue::from_str("mesh.indices"))?;
    let indices = copy_i32(&Int32Array::new(&indices_val));
    let attrs_val = js_sys::Reflect::get(&mesh, &JsValue::from_str("attributes"))
        .map_err(|_| JsValue::from_str("mesh.attributes"))?;
    let attributes = attrs_from_js(&Array::from(&attrs_val))?;
    let native = DecodedMeshNative {
        num_points,
        indices,
        attributes,
        metadata: Vec::new(),
    };
    let options = opts_from_js(&opts)?;
    let bytes = encode_mesh(&native, &options).map_err(|e| JsValue::from_str(&e.0))?;
    Ok(bytes_to_u8(&bytes))
}

#[wasm_bindgen(js_name = kmpDracoEncodePointCloud)]
pub fn kmp_draco_encode_pc_js(cloud: JsValue, opts: Int32Array) -> Result<Uint8Array, JsValue> {
    let num_points = js_sys::Reflect::get(&cloud, &JsValue::from_str("numPoints"))
        .ok()
        .and_then(|v| v.as_f64())
        .ok_or_else(|| JsValue::from_str("cloud.numPoints"))? as i32;
    let attrs_val = js_sys::Reflect::get(&cloud, &JsValue::from_str("attributes"))
        .map_err(|_| JsValue::from_str("cloud.attributes"))?;
    let attributes = attrs_from_js(&Array::from(&attrs_val))?;
    let native = DecodedPointCloudNative {
        num_points,
        attributes,
        metadata: Vec::new(),
    };
    let options = opts_from_js(&opts)?;
    let bytes = encode_point_cloud(&native, &options).map_err(|e| JsValue::from_str(&e.0))?;
    Ok(bytes_to_u8(&bytes))
}

#[wasm_bindgen(js_name = kmpDracoEncodeAnimation)]
pub fn kmp_draco_encode_anim_js(anim: JsValue, opts: Int32Array) -> Result<Uint8Array, JsValue> {
    let num_frames = js_sys::Reflect::get(&anim, &JsValue::from_str("numFrames"))
        .ok()
        .and_then(|v| v.as_f64())
        .ok_or_else(|| JsValue::from_str("anim.numFrames"))? as i32;
    let ts_val = js_sys::Reflect::get(&anim, &JsValue::from_str("timestamps"))
        .map_err(|_| JsValue::from_str("anim.timestamps"))?;
    let timestamps = copy_f32(&Float32Array::new(&ts_val));
    let tracks_val = js_sys::Reflect::get(&anim, &JsValue::from_str("tracks"))
        .map_err(|_| JsValue::from_str("anim.tracks"))?;
    let tracks = attrs_from_js(&Array::from(&tracks_val))?;
    let native = DecodedAnimationNative {
        num_frames,
        timestamps,
        tracks,
        metadata: Vec::new(),
    };
    let options = opts_from_js(&opts)?;
    let bytes = encode_animation(&native, &options).map_err(|e| JsValue::from_str(&e.0))?;
    Ok(bytes_to_u8(&bytes))
}

#[wasm_bindgen(js_name = kmpDracoAbiVersion)]
pub fn kmp_draco_abi_version_js() -> u32 {
    3
}
