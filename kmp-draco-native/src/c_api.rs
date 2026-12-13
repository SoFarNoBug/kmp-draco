//! C ABI for iOS / Ohos (opaque mesh / point cloud). Android keeps JNI. ABI 2.

use std::cell::RefCell;
use std::os::raw::{c_char, c_float, c_int};
use std::ptr;
use std::slice;

use crate::decode::{
    decode_mesh_with_options, decode_point_cloud_with_options, DecodeOptions, DecodedAttr,
    DecodedMeshNative, DecodedPointCloudNative,
};

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn set_error(msg: impl Into<String>) {
    LAST_ERROR.with(|e| *e.borrow_mut() = msg.into());
}

fn clear_error() {
    LAST_ERROR.with(|e| e.borrow_mut().clear());
}

fn options_from_mask(skip_attr_mask: u32) -> DecodeOptions {
    let mut skip = Vec::new();
    for code in 0..5 {
        if skip_attr_mask & (1u32 << code) != 0 {
            skip.push(code);
        }
    }
    DecodeOptions {
        skip_transform_attr_types: skip,
    }
}

fn copy_cstr(src: &str, out_buf: *mut c_char, out_len: u32) -> u32 {
    if out_buf.is_null() || out_len == 0 {
        return 0;
    }
    let bytes = src.as_bytes();
    let max = (out_len as usize).saturating_sub(1);
    let n = bytes.len().min(max);
    // Safety: caller already rejected null/`out_len==0`; `n < out_len` so NUL fits.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf as *mut u8, n);
        *out_buf.add(n) = 0;
    }
    n as u32
}

/// Borrow the caller buffer for this decode only. Lifetime is the pointer's, not `'static`.
///
/// # Safety
/// - `len == 0`: `bytes` may be null; returns empty slice.
/// - `len > 0`: `bytes` must be non-null and point to `len` readable bytes that remain
///   valid for `'a` (typically the duration of `kmp_draco_decode*`).
unsafe fn decode_slice<'a>(bytes: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        slice::from_raw_parts(bytes, len)
    }
}

/// # Safety
/// `ptr` is a non-null handle from `kmp_draco_decode*` that has not been freed.
unsafe fn mesh_ref<'a>(ptr: *const DecodedMeshNative) -> &'a DecodedMeshNative {
    &*ptr
}

/// # Safety
/// `ptr` is a non-null handle from `kmp_draco_decode_point_cloud*` that has not been freed.
unsafe fn pc_ref<'a>(ptr: *const DecodedPointCloudNative) -> &'a DecodedPointCloudNative {
    &*ptr
}

fn as_mesh<'a>(mesh: *const DecodedMeshNative) -> Option<&'a DecodedMeshNative> {
    if mesh.is_null() {
        None
    } else {
        // Safety: non-null decode handle, not freed.
        Some(unsafe { mesh_ref(mesh) })
    }
}

fn as_pc<'a>(pc: *const DecodedPointCloudNative) -> Option<&'a DecodedPointCloudNative> {
    if pc.is_null() {
        None
    } else {
        // Safety: non-null decode handle, not freed.
        Some(unsafe { pc_ref(pc) })
    }
}

fn with_mesh_attr<R>(
    mesh: *const DecodedMeshNative,
    index: u32,
    f: impl FnOnce(&DecodedAttr) -> R,
    default: R,
) -> R {
    as_mesh(mesh)
        .and_then(|m| m.attributes.get(index as usize).map(f))
        .unwrap_or(default)
}

fn with_pc_attr<R>(
    pc: *const DecodedPointCloudNative,
    index: u32,
    f: impl FnOnce(&DecodedAttr) -> R,
    default: R,
) -> R {
    as_pc(pc)
        .and_then(|p| p.attributes.get(index as usize).map(f))
        .unwrap_or(default)
}

#[no_mangle]
pub extern "C" fn kmp_draco_abi_version() -> u32 {
    2
}

#[no_mangle]
pub extern "C" fn kmp_draco_last_error(out_buf: *mut c_char, out_len: u32) -> u32 {
    let msg = LAST_ERROR.with(|e| e.borrow().clone());
    copy_cstr(&msg, out_buf, out_len)
}

#[no_mangle]
pub extern "C" fn kmp_draco_decode(bytes: *const u8, len: usize) -> *mut DecodedMeshNative {
    kmp_draco_decode_with_options(bytes, len, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_decode_with_options(
    bytes: *const u8,
    len: usize,
    skip_attr_mask: u32,
) -> *mut DecodedMeshNative {
    clear_error();
    if bytes.is_null() && len > 0 {
        set_error("null bytes pointer");
        return ptr::null_mut();
    }
    let opts = options_from_mask(skip_attr_mask);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Safety: null+len>0 already rejected; buffer is caller-owned for this call.
        let slice = unsafe { decode_slice(bytes, len) };
        decode_mesh_with_options(slice, &opts)
    }));
    match result {
        Ok(Ok(mesh)) => Box::into_raw(Box::new(mesh)),
        Ok(Err(e)) => {
            set_error(e.0);
            ptr::null_mut()
        }
        Err(_) => {
            set_error("panic in kmp_draco_decode");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn kmp_draco_decode_point_cloud(
    bytes: *const u8,
    len: usize,
) -> *mut DecodedPointCloudNative {
    kmp_draco_decode_point_cloud_with_options(bytes, len, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_decode_point_cloud_with_options(
    bytes: *const u8,
    len: usize,
    skip_attr_mask: u32,
) -> *mut DecodedPointCloudNative {
    clear_error();
    if bytes.is_null() && len > 0 {
        set_error("null bytes pointer");
        return ptr::null_mut();
    }
    let opts = options_from_mask(skip_attr_mask);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Safety: null+len>0 already rejected; buffer is caller-owned for this call.
        let slice = unsafe { decode_slice(bytes, len) };
        decode_point_cloud_with_options(slice, &opts)
    }));
    match result {
        Ok(Ok(pc)) => Box::into_raw(Box::new(pc)),
        Ok(Err(e)) => {
            set_error(e.0);
            ptr::null_mut()
        }
        Err(_) => {
            set_error("panic in kmp_draco_decode_point_cloud");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_free(mesh: *mut DecodedMeshNative) {
    if !mesh.is_null() {
        // Safety: unique pointer from `Box::into_raw` in `kmp_draco_decode*`; not previously freed.
        unsafe {
            drop(Box::from_raw(mesh));
        }
    }
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_free(pc: *mut DecodedPointCloudNative) {
    if !pc.is_null() {
        // Safety: unique pointer from `Box::into_raw` in `kmp_draco_decode_point_cloud*`.
        unsafe {
            drop(Box::from_raw(pc));
        }
    }
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_num_points(mesh: *const DecodedMeshNative) -> c_int {
    as_mesh(mesh).map(|m| m.num_points).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_index_count(mesh: *const DecodedMeshNative) -> u32 {
    as_mesh(mesh).map(|m| m.indices.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_indices(mesh: *const DecodedMeshNative) -> *const c_int {
    as_mesh(mesh)
        .filter(|m| !m.indices.is_empty())
        .map(|m| m.indices.as_ptr())
        .unwrap_or(ptr::null())
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_attr_count(mesh: *const DecodedMeshNative) -> u32 {
    as_mesh(mesh)
        .map(|m| m.attributes.len() as u32)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_meta_count(mesh: *const DecodedMeshNative) -> u32 {
    as_mesh(mesh).map(|m| m.metadata.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_num_points(pc: *const DecodedPointCloudNative) -> c_int {
    as_pc(pc).map(|p| p.num_points).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_count(pc: *const DecodedPointCloudNative) -> u32 {
    as_pc(pc).map(|p| p.attributes.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_meta_count(pc: *const DecodedPointCloudNative) -> u32 {
    as_pc(pc).map(|p| p.metadata.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_unique_id(mesh: *const DecodedMeshNative, index: u32) -> c_int {
    with_mesh_attr(mesh, index, |a| a.unique_id as c_int, -1)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_type(mesh: *const DecodedMeshNative, index: u32) -> c_int {
    with_mesh_attr(mesh, index, |a| a.attr_type, -1)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_num_components(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> c_int {
    with_mesh_attr(mesh, index, |a| a.num_components, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_data_type(mesh: *const DecodedMeshNative, index: u32) -> c_int {
    with_mesh_attr(mesh, index, |a| a.data_type, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_value_count(mesh: *const DecodedMeshNative, index: u32) -> u32 {
    with_mesh_attr(mesh, index, |a| a.values.len() as u32, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_values(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> *const c_float {
    with_mesh_attr(
        mesh,
        index,
        |a| {
            if a.values.is_empty() {
                ptr::null()
            } else {
                a.values.as_ptr()
            }
        },
        ptr::null(),
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_raw_count(mesh: *const DecodedMeshNative, index: u32) -> u32 {
    with_mesh_attr(mesh, index, |a| a.raw_values.len() as u32, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_raw_values(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> *const c_int {
    with_mesh_attr(
        mesh,
        index,
        |a| {
            if a.raw_values.is_empty() {
                ptr::null()
            } else {
                a.raw_values.as_ptr()
            }
        },
        ptr::null(),
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_transform_type(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> c_int {
    with_mesh_attr(
        mesh,
        index,
        |a| a.transform.as_ref().map(|t| t.transform_type).unwrap_or(-1),
        -1,
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_quantization_bits(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> c_int {
    with_mesh_attr(
        mesh,
        index,
        |a| {
            a.transform
                .as_ref()
                .map(|t| t.quantization_bits)
                .unwrap_or(0)
        },
        0,
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_quantization_range(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> c_float {
    with_mesh_attr(
        mesh,
        index,
        |a| a.transform.as_ref().map(|t| t.range).unwrap_or(0.0),
        0.0,
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_quantization_min_count(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> u32 {
    with_mesh_attr(
        mesh,
        index,
        |a| {
            a.transform
                .as_ref()
                .map(|t| t.min_values.len() as u32)
                .unwrap_or(0)
        },
        0,
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_attr_quantization_mins(
    mesh: *const DecodedMeshNative,
    index: u32,
) -> *const c_float {
    with_mesh_attr(
        mesh,
        index,
        |a| {
            a.transform
                .as_ref()
                .filter(|t| !t.min_values.is_empty())
                .map(|t| t.min_values.as_ptr())
                .unwrap_or(ptr::null())
        },
        ptr::null(),
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_unique_id(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> c_int {
    with_pc_attr(pc, index, |a| a.unique_id as c_int, -1)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_type(pc: *const DecodedPointCloudNative, index: u32) -> c_int {
    with_pc_attr(pc, index, |a| a.attr_type, -1)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_num_components(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> c_int {
    with_pc_attr(pc, index, |a| a.num_components, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_data_type(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> c_int {
    with_pc_attr(pc, index, |a| a.data_type, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_value_count(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> u32 {
    with_pc_attr(pc, index, |a| a.values.len() as u32, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_values(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> *const c_float {
    with_pc_attr(
        pc,
        index,
        |a| {
            if a.values.is_empty() {
                ptr::null()
            } else {
                a.values.as_ptr()
            }
        },
        ptr::null(),
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_raw_count(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> u32 {
    with_pc_attr(pc, index, |a| a.raw_values.len() as u32, 0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_attr_raw_values(
    pc: *const DecodedPointCloudNative,
    index: u32,
) -> *const c_int {
    with_pc_attr(
        pc,
        index,
        |a| {
            if a.raw_values.is_empty() {
                ptr::null()
            } else {
                a.raw_values.as_ptr()
            }
        },
        ptr::null(),
    )
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_meta_key(
    mesh: *const DecodedMeshNative,
    index: u32,
    out: *mut c_char,
    out_len: u32,
) -> u32 {
    as_mesh(mesh)
        .and_then(|m| m.metadata.get(index as usize))
        .map(|e| copy_cstr(&e.key, out, out_len))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_mesh_meta_value(
    mesh: *const DecodedMeshNative,
    index: u32,
    out: *mut c_char,
    out_len: u32,
) -> u32 {
    as_mesh(mesh)
        .and_then(|m| m.metadata.get(index as usize))
        .map(|e| copy_cstr(&e.value, out, out_len))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_meta_key(
    pc: *const DecodedPointCloudNative,
    index: u32,
    out: *mut c_char,
    out_len: u32,
) -> u32 {
    as_pc(pc)
        .and_then(|p| p.metadata.get(index as usize))
        .map(|e| copy_cstr(&e.key, out, out_len))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_draco_pc_meta_value(
    pc: *const DecodedPointCloudNative,
    index: u32,
    out: *mut c_char,
    out_len: u32,
) -> u32 {
    as_pc(pc)
        .and_then(|p| p.metadata.get(index as usize))
        .map(|e| copy_cstr(&e.value, out, out_len))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn c_api_tokyo_roundtrip() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/tokyo_prim0.drc");
        let bytes = std::fs::read(&path).expect("fixture");
        let mesh = kmp_draco_decode(bytes.as_ptr(), bytes.len());
        assert!(!mesh.is_null());
        assert!(kmp_draco_mesh_num_points(mesh) > 0);
        assert!(kmp_draco_mesh_attr_count(mesh) > 0);
        kmp_draco_mesh_free(mesh);
        assert_eq!(kmp_draco_abi_version(), 2);
    }

    #[test]
    fn c_api_tiny_pc() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/tiny_pc.drc");
        let bytes = std::fs::read(&path).expect("fixture");
        let pc = kmp_draco_decode_point_cloud(bytes.as_ptr(), bytes.len());
        assert!(!pc.is_null());
        assert_eq!(kmp_draco_pc_num_points(pc), 3);
        kmp_draco_pc_free(pc);
    }
}
