//! JNI: com.jlj.kmp.draco.AndroidDracoPlatform

use jni::objects::{JClass, JFloatArray, JIntArray, JObject, JObjectArray, JValue};
use jni::sys::{jbyteArray, jint, jintArray, jobject};
use jni::JNIEnv;

use crate::decode::{
    decode_mesh_with_options, decode_point_cloud_with_options, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative, MetadataEntry,
};
use crate::encode::{
    decode_animation, encode_animation, encode_mesh, encode_options_from_flat, encode_point_cloud,
    DecodedAnimationNative,
};

fn options_from_mask(skip_attr_mask: i32) -> DecodeOptions {
    let mut skip = Vec::new();
    for code in 0..5 {
        if skip_attr_mask & (1 << code) != 0 {
            skip.push(code);
        }
    }
    DecodeOptions {
        skip_transform_attr_types: skip,
    }
}

fn throw_draco(env: &mut JNIEnv, msg: String) {
    let _ = env.throw_new("com/jlj/kmp/draco/DracoException", msg);
}

fn meta_array<'a>(
    env: &mut JNIEnv<'a>,
    entries: &[MetadataEntry],
) -> Result<JObjectArray<'a>, String> {
    let entry_cls = env
        .find_class("com/jlj/kmp/draco/DracoMetadataEntry")
        .map_err(|e| format!("find DracoMetadataEntry: {e}"))?;
    let arr = env
        .new_object_array(entries.len() as i32, &entry_cls, JObject::null())
        .map_err(|e| format!("new meta array: {e}"))?;
    for (i, e) in entries.iter().enumerate() {
        let key = env
            .new_string(&e.key)
            .map_err(|err| format!("meta key: {err}"))?;
        let value = env
            .new_string(&e.value)
            .map_err(|err| format!("meta value: {err}"))?;
        let obj = env
            .new_object(
                &entry_cls,
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&key), JValue::Object(&value)],
            )
            .map_err(|err| format!("new DracoMetadataEntry: {err}"))?;
        env.set_object_array_element(&arr, i as i32, obj)
            .map_err(|err| format!("set meta[{i}]: {err}"))?;
    }
    Ok(arr)
}

fn attr_object<'a>(env: &mut JNIEnv<'a>, a: &DecodedAttr) -> Result<JObject<'a>, String> {
    let attr_cls = env
        .find_class("com/jlj/kmp/draco/DecodedAttribute")
        .map_err(|e| format!("find DecodedAttribute: {e}"))?;
    let values: JFloatArray = env
        .new_float_array(a.values.len() as i32)
        .map_err(|e| format!("new_float_array: {e}"))?;
    if !a.values.is_empty() {
        env.set_float_array_region(&values, 0, &a.values)
            .map_err(|e| format!("set floats: {e}"))?;
    }
    let raw: JIntArray = env
        .new_int_array(a.raw_values.len() as i32)
        .map_err(|e| format!("new_int_array raw: {e}"))?;
    if !a.raw_values.is_empty() {
        env.set_int_array_region(&raw, 0, &a.raw_values)
            .map_err(|e| format!("set raw: {e}"))?;
    }
    let (tt, bits, mins, range) = match &a.transform {
        Some(t) => (
            t.transform_type,
            t.quantization_bits,
            t.min_values.clone(),
            t.range,
        ),
        None => (-1, 0, Vec::new(), 0.0f32),
    };
    let mins_arr: JFloatArray = env
        .new_float_array(mins.len() as i32)
        .map_err(|e| format!("mins array: {e}"))?;
    if !mins.is_empty() {
        env.set_float_array_region(&mins_arr, 0, &mins)
            .map_err(|e| format!("set mins: {e}"))?;
    }
    let meta = meta_array(env, &a.metadata)?;
    let obj = env
        .call_static_method(
            &attr_cls,
            "fromNative",
            "(III[FI[III[FF[Lcom/jlj/kmp/draco/DracoMetadataEntry;)Lcom/jlj/kmp/draco/DecodedAttribute;",
            &[
                JValue::Int(a.unique_id as i32),
                JValue::Int(a.attr_type),
                JValue::Int(a.num_components),
                JValue::Object(&values),
                JValue::Int(a.data_type),
                JValue::Object(&raw),
                JValue::Int(tt),
                JValue::Int(bits),
                JValue::Object(&mins_arr),
                JValue::Float(range),
                JValue::Object(&meta),
            ],
        )
        .map_err(|e| format!("fromNative: {e}"))?
        .l()
        .map_err(|e| format!("fromNative obj: {e}"))?;
    Ok(obj)
}

fn mesh_object(env: &mut JNIEnv, mesh: DecodedMeshNative) -> Result<jobject, String> {
    let decoded_cls = env
        .find_class("com/jlj/kmp/draco/DecodedMesh")
        .map_err(|e| format!("find DecodedMesh: {e}"))?;
    let attr_cls = env
        .find_class("com/jlj/kmp/draco/DecodedAttribute")
        .map_err(|e| format!("find DecodedAttribute: {e}"))?;

    let indices: JIntArray = env
        .new_int_array(mesh.indices.len() as i32)
        .map_err(|e| format!("new_int_array: {e}"))?;
    if !mesh.indices.is_empty() {
        env.set_int_array_region(&indices, 0, &mesh.indices)
            .map_err(|e| format!("set indices: {e}"))?;
    }

    let attr_array: JObjectArray = env
        .new_object_array(mesh.attributes.len() as i32, &attr_cls, JObject::null())
        .map_err(|e| format!("new attr array: {e}"))?;
    for (i, a) in mesh.attributes.iter().enumerate() {
        let attr_obj = attr_object(env, a)?;
        env.set_object_array_element(&attr_array, i as i32, attr_obj)
            .map_err(|e| format!("set attr[{i}]: {e}"))?;
    }

    let meta = meta_array(env, &mesh.metadata)?;
    let decoded = env
        .new_object(
            &decoded_cls,
            "(I[I[Lcom/jlj/kmp/draco/DecodedAttribute;[Lcom/jlj/kmp/draco/DracoMetadataEntry;)V",
            &[
                JValue::Int(mesh.num_points),
                JValue::Object(&indices),
                JValue::Object(&attr_array),
                JValue::Object(&meta),
            ],
        )
        .map_err(|e| format!("new DecodedMesh: {e}"))?;
    Ok(decoded.into_raw())
}

fn pc_object(env: &mut JNIEnv, pc: DecodedPointCloudNative) -> Result<jobject, String> {
    let cls = env
        .find_class("com/jlj/kmp/draco/DecodedPointCloud")
        .map_err(|e| format!("find DecodedPointCloud: {e}"))?;
    let attr_cls = env
        .find_class("com/jlj/kmp/draco/DecodedAttribute")
        .map_err(|e| format!("find DecodedAttribute: {e}"))?;
    let attr_array: JObjectArray = env
        .new_object_array(pc.attributes.len() as i32, &attr_cls, JObject::null())
        .map_err(|e| format!("new attr array: {e}"))?;
    for (i, a) in pc.attributes.iter().enumerate() {
        let attr_obj = attr_object(env, a)?;
        env.set_object_array_element(&attr_array, i as i32, attr_obj)
            .map_err(|e| format!("set attr[{i}]: {e}"))?;
    }
    let meta = meta_array(env, &pc.metadata)?;
    let decoded = env
        .new_object(
            &cls,
            "(I[Lcom/jlj/kmp/draco/DecodedAttribute;[Lcom/jlj/kmp/draco/DracoMetadataEntry;)V",
            &[
                JValue::Int(pc.num_points),
                JValue::Object(&attr_array),
                JValue::Object(&meta),
            ],
        )
        .map_err(|e| format!("new DecodedPointCloud: {e}"))?;
    Ok(decoded.into_raw())
}

fn anim_object(env: &mut JNIEnv, anim: DecodedAnimationNative) -> Result<jobject, String> {
    let cls = env
        .find_class("com/jlj/kmp/draco/DecodedAnimation")
        .map_err(|e| format!("find DecodedAnimation: {e}"))?;
    let attr_cls = env
        .find_class("com/jlj/kmp/draco/DecodedAttribute")
        .map_err(|e| format!("find DecodedAttribute: {e}"))?;
    let timestamps: JFloatArray = env
        .new_float_array(anim.timestamps.len() as i32)
        .map_err(|e| format!("timestamps: {e}"))?;
    if !anim.timestamps.is_empty() {
        env.set_float_array_region(&timestamps, 0, &anim.timestamps)
            .map_err(|e| format!("set timestamps: {e}"))?;
    }
    let tracks: JObjectArray = env
        .new_object_array(anim.tracks.len() as i32, &attr_cls, JObject::null())
        .map_err(|e| format!("tracks array: {e}"))?;
    for (i, a) in anim.tracks.iter().enumerate() {
        let attr_obj = attr_object(env, a)?;
        env.set_object_array_element(&tracks, i as i32, attr_obj)
            .map_err(|e| format!("set track[{i}]: {e}"))?;
    }
    let meta = meta_array(env, &anim.metadata)?;
    let decoded = env
        .new_object(
            &cls,
            "(I[F[Lcom/jlj/kmp/draco/DecodedAttribute;[Lcom/jlj/kmp/draco/DracoMetadataEntry;)V",
            &[
                JValue::Int(anim.num_frames),
                JValue::Object(&timestamps),
                JValue::Object(&tracks),
                JValue::Object(&meta),
            ],
        )
        .map_err(|e| format!("new DecodedAnimation: {e}"))?;
    Ok(decoded.into_raw())
}

fn read_attrs_from_java(
    env: &mut JNIEnv,
    attrs: &JObjectArray,
) -> Result<Vec<DecodedAttr>, String> {
    let len = env
        .get_array_length(attrs)
        .map_err(|e| format!("attr len: {e}"))? as usize;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let obj = env
            .get_object_array_element(attrs, i as i32)
            .map_err(|e| format!("attr[{i}]: {e}"))?;
        let unique_id = env
            .call_method(&obj, "getUniqueId", "()I", &[])
            .map_err(|e| format!("getUniqueId: {e}"))?
            .i()
            .map_err(|e| format!("uniqueId: {e}"))?;
        let attr_type = env
            .call_method(&obj, "getAttrType", "()I", &[])
            .map_err(|e| format!("getAttrType: {e}"))?
            .i()
            .map_err(|e| format!("attrType: {e}"))?;
        let num_components = env
            .call_method(&obj, "getNumComponents", "()I", &[])
            .map_err(|e| format!("getNumComponents: {e}"))?
            .i()
            .map_err(|e| format!("numComponents: {e}"))?;
        let data_type = env
            .call_method(&obj, "getDataType", "()I", &[])
            .map_err(|e| format!("getDataType: {e}"))?
            .i()
            .map_err(|e| format!("dataType: {e}"))?;
        let values_obj = env
            .call_method(&obj, "getValues", "()[F", &[])
            .map_err(|e| format!("getValues: {e}"))?
            .l()
            .map_err(|e| format!("values obj: {e}"))?;
        let values_arr: JFloatArray = values_obj.into();
        let vlen = env
            .get_array_length(&values_arr)
            .map_err(|e| format!("values len: {e}"))?;
        let mut values = vec![0f32; vlen as usize];
        if vlen > 0 {
            env.get_float_array_region(&values_arr, 0, &mut values)
                .map_err(|e| format!("read values: {e}"))?;
        }
        out.push(DecodedAttr {
            unique_id: unique_id as u32,
            attr_type,
            num_components,
            data_type,
            values,
            raw_values: Vec::new(),
            transform: None,
            metadata: Vec::new(),
        });
    }
    Ok(out)
}

fn read_opts(env: &mut JNIEnv, opts: jintArray) -> Result<crate::EncodeOptionsNative, String> {
    // Safety: JNI local int array for this call.
    let arr = unsafe { JIntArray::from_raw(opts) };
    let len = env
        .get_array_length(&arr)
        .map_err(|e| format!("opts len: {e}"))?;
    if len == 0 {
        return Ok(crate::EncodeOptionsNative::default());
    }
    let mut buf = vec![0i32; len as usize];
    env.get_int_array_region(&arr, 0, &mut buf)
        .map_err(|e| format!("read opts: {e}"))?;
    encode_options_from_flat(&buf).map_err(|e| e.0)
}

fn bytes_to_jbyte_array(env: &mut JNIEnv, bytes: &[u8]) -> Result<jbyteArray, String> {
    let arr = env
        .byte_array_from_slice(bytes)
        .map_err(|e| format!("byte_array_from_slice: {e}"))?;
    Ok(arr.into_raw())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeDecodeMesh(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jbyteArray,
    skip_attr_mask: jint,
) -> jobject {
    let result = (|| -> Result<jobject, String> {
        let arr = unsafe { jni::objects::JByteArray::from_raw(bytes) };
        let data = env
            .convert_byte_array(&arr)
            .map_err(|e| format!("byte array: {e}"))?;
        let mesh =
            decode_mesh_with_options(&data, &options_from_mask(skip_attr_mask)).map_err(|e| e.0)?;
        mesh_object(&mut env, mesh)
    })();
    match result {
        Ok(obj) => obj,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeDecodePointCloud(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jbyteArray,
    skip_attr_mask: jint,
) -> jobject {
    let result = (|| -> Result<jobject, String> {
        let arr = unsafe { jni::objects::JByteArray::from_raw(bytes) };
        let data = env
            .convert_byte_array(&arr)
            .map_err(|e| format!("byte array: {e}"))?;
        let pc = decode_point_cloud_with_options(&data, &options_from_mask(skip_attr_mask))
            .map_err(|e| e.0)?;
        pc_object(&mut env, pc)
    })();
    match result {
        Ok(obj) => obj,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeDecodeAnimation(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jbyteArray,
    _skip_attr_mask: jint,
) -> jobject {
    let result = (|| -> Result<jobject, String> {
        let arr = unsafe { jni::objects::JByteArray::from_raw(bytes) };
        let data = env
            .convert_byte_array(&arr)
            .map_err(|e| format!("byte array: {e}"))?;
        let anim = decode_animation(&data).map_err(|e| e.0)?;
        anim_object(&mut env, anim)
    })();
    match result {
        Ok(obj) => obj,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeEncodeMesh(
    mut env: JNIEnv,
    _class: JClass,
    mesh: jobject,
    opts: jintArray,
) -> jbyteArray {
    let result = (|| -> Result<jbyteArray, String> {
        let mesh_obj = unsafe { JObject::from_raw(mesh) };
        let num_points = env
            .call_method(&mesh_obj, "getNumPoints", "()I", &[])
            .map_err(|e| format!("getNumPoints: {e}"))?
            .i()
            .map_err(|e| format!("numPoints: {e}"))?;
        let indices_obj = env
            .call_method(&mesh_obj, "getIndices", "()[I", &[])
            .map_err(|e| format!("getIndices: {e}"))?
            .l()
            .map_err(|e| format!("indices obj: {e}"))?;
        let indices_arr: JIntArray = indices_obj.into();
        let ilen = env
            .get_array_length(&indices_arr)
            .map_err(|e| format!("indices len: {e}"))?;
        let mut indices = vec![0i32; ilen as usize];
        if ilen > 0 {
            env.get_int_array_region(&indices_arr, 0, &mut indices)
                .map_err(|e| format!("read indices: {e}"))?;
        }
        let attrs_obj = env
            .call_method(
                &mesh_obj,
                "getAttributes",
                "()[Lcom/jlj/kmp/draco/DecodedAttribute;",
                &[],
            )
            .map_err(|e| format!("getAttributes: {e}"))?
            .l()
            .map_err(|e| format!("attrs obj: {e}"))?;
        let attrs_arr: JObjectArray = attrs_obj.into();
        let attributes = read_attrs_from_java(&mut env, &attrs_arr)?;
        let native = DecodedMeshNative {
            num_points,
            indices,
            attributes,
            metadata: Vec::new(),
        };
        let options = read_opts(&mut env, opts)?;
        let bytes = encode_mesh(&native, &options).map_err(|e| e.0)?;
        bytes_to_jbyte_array(&mut env, &bytes)
    })();
    match result {
        Ok(arr) => arr,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeEncodePointCloud(
    mut env: JNIEnv,
    _class: JClass,
    cloud: jobject,
    opts: jintArray,
) -> jbyteArray {
    let result = (|| -> Result<jbyteArray, String> {
        let cloud_obj = unsafe { JObject::from_raw(cloud) };
        let num_points = env
            .call_method(&cloud_obj, "getNumPoints", "()I", &[])
            .map_err(|e| format!("getNumPoints: {e}"))?
            .i()
            .map_err(|e| format!("numPoints: {e}"))?;
        let attrs_obj = env
            .call_method(
                &cloud_obj,
                "getAttributes",
                "()[Lcom/jlj/kmp/draco/DecodedAttribute;",
                &[],
            )
            .map_err(|e| format!("getAttributes: {e}"))?
            .l()
            .map_err(|e| format!("attrs obj: {e}"))?;
        let attrs_arr: JObjectArray = attrs_obj.into();
        let attributes = read_attrs_from_java(&mut env, &attrs_arr)?;
        let native = DecodedPointCloudNative {
            num_points,
            attributes,
            metadata: Vec::new(),
        };
        let options = read_opts(&mut env, opts)?;
        let bytes = encode_point_cloud(&native, &options).map_err(|e| e.0)?;
        bytes_to_jbyte_array(&mut env, &bytes)
    })();
    match result {
        Ok(arr) => arr,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeEncodeAnimation(
    mut env: JNIEnv,
    _class: JClass,
    animation: jobject,
    opts: jintArray,
) -> jbyteArray {
    let result = (|| -> Result<jbyteArray, String> {
        let anim_obj = unsafe { JObject::from_raw(animation) };
        let num_frames = env
            .call_method(&anim_obj, "getNumFrames", "()I", &[])
            .map_err(|e| format!("getNumFrames: {e}"))?
            .i()
            .map_err(|e| format!("numFrames: {e}"))?;
        let ts_obj = env
            .call_method(&anim_obj, "getTimestamps", "()[F", &[])
            .map_err(|e| format!("getTimestamps: {e}"))?
            .l()
            .map_err(|e| format!("timestamps obj: {e}"))?;
        let ts_arr: JFloatArray = ts_obj.into();
        let tlen = env
            .get_array_length(&ts_arr)
            .map_err(|e| format!("ts len: {e}"))?;
        let mut timestamps = vec![0f32; tlen as usize];
        if tlen > 0 {
            env.get_float_array_region(&ts_arr, 0, &mut timestamps)
                .map_err(|e| format!("read timestamps: {e}"))?;
        }
        let tracks_obj = env
            .call_method(
                &anim_obj,
                "getTracks",
                "()[Lcom/jlj/kmp/draco/DecodedAttribute;",
                &[],
            )
            .map_err(|e| format!("getTracks: {e}"))?
            .l()
            .map_err(|e| format!("tracks obj: {e}"))?;
        let tracks_arr: JObjectArray = tracks_obj.into();
        let tracks = read_attrs_from_java(&mut env, &tracks_arr)?;
        let native = DecodedAnimationNative {
            num_frames,
            timestamps,
            tracks,
            metadata: Vec::new(),
        };
        let options = read_opts(&mut env, opts)?;
        let bytes = encode_animation(&native, &options).map_err(|e| e.0)?;
        bytes_to_jbyte_array(&mut env, &bytes)
    })();
    match result {
        Ok(arr) => arr,
        Err(msg) => {
            throw_draco(&mut env, msg);
            std::ptr::null_mut()
        }
    }
}
