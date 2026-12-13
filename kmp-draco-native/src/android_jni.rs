//! JNI: com.jlj.kmp.draco.AndroidDracoPlatform

use jni::objects::{JClass, JFloatArray, JIntArray, JObject, JObjectArray, JValue};
use jni::sys::{jbyteArray, jint, jobject};
use jni::JNIEnv;

use crate::decode::{
    decode_mesh_with_options, decode_point_cloud_with_options, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative, MetadataEntry,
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

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_draco_AndroidDracoPlatform_nativeDecode(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jbyteArray,
    skip_attr_mask: jint,
) -> jobject {
    let result = (|| -> Result<jobject, String> {
        // Safety: `bytes` is a JNI local `jbyteArray` for this call; copied immediately, not retained.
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
            let _ = env.throw_new("com/jlj/kmp/draco/DracoDecodeException", msg);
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
        // Safety: `bytes` is a JNI local `jbyteArray` for this call; copied immediately, not retained.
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
            let _ = env.throw_new("com/jlj/kmp/draco/DracoDecodeException", msg);
            std::ptr::null_mut()
        }
    }
}
