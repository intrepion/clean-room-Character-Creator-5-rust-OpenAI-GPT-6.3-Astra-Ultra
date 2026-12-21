//! The only raw pointer conversions live in this module.
use std::{panic::catch_unwind, ptr, slice};

#[repr(C)]
pub struct SlBuffer {
    ptr: *const u8,
    len: usize,
    status: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn sl_version() -> u32 {
    1
}

fn split(result: Result<Vec<u8>, String>) -> (u8, Vec<u8>) {
    match result {
        Ok(payload) => (0, payload),
        Err(message) => (1, message.into_bytes()),
    }
}

/// # Safety
/// The two inputs must be readable and immutable for the duration of this call.
/// Null is valid only for an empty slice. Release each result via sl_free_v1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sl_request_v1(
    project: *const u8,
    size: usize,
    message: *const u8,
    length: usize,
) -> SlBuffer {
    let result = catch_unwind(|| {
        if size > storage::MAX_BYTES
            || length > 4096
            || message.is_null()
            || (size > 0 && project.is_null())
        {
            return Err("Invalid buffer".into());
        }
        let project = if size == 0 {
            &[]
        } else {
            // SAFETY: The C contract guarantees readability. Null and size are checked above.
            unsafe { slice::from_raw_parts(project, size) }
        };
        // SAFETY: Same contract for the request buffer.
        let message = unsafe { slice::from_raw_parts(message, length) };
        super::request(project, message)
    })
    .unwrap_or_else(|_| Err("Native request failed".into()));
    let (status, bytes) = split(result);
    SlBuffer {
        len: bytes.len(),
        ptr: Box::into_raw(bytes.into_boxed_slice()).cast::<u8>(),
        status: status.into(),
    }
}

/// # Safety
/// Pass the complete unmodified buffer from sl_request_v1 exactly once. Its
/// pointer and any derived references become invalid immediately on return.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sl_free_v1(result: SlBuffer) {
    let slice = ptr::slice_from_raw_parts_mut(result.ptr.cast_mut(), result.len);
    // SAFETY: sl_request_v1 allocates using Box<[u8]> with exactly this length.
    drop(unsafe { Box::from_raw(slice) });
}

#[cfg(not(target_vendor = "apple"))]
mod java {
    use jni::{
        EnvUnowned,
        errors::{Error, ThrowRuntimeExAndDefault},
        objects::{JByteArray, JClass},
    };

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_studio_sitterlight_Bridge_requestV1<'a>(
        mut context: EnvUnowned<'a>,
        _: JClass<'a>,
        project: JByteArray<'a>,
        message: JByteArray<'a>,
    ) -> JByteArray<'a> {
        context
            .with_env(|env| -> Result<_, Error> {
                let response = if project.len(env)? > storage::MAX_BYTES || message.len(env)? > 4096
                {
                    Err("Input too large".into())
                } else {
                    crate::request(
                        &env.convert_byte_array(&project)?,
                        &env.convert_byte_array(&message)?,
                    )
                };
                let (status, mut bytes) = super::split(response);
                bytes.insert(0, status);
                env.byte_array_from_slice(&bytes)
            })
            .resolve::<ThrowRuntimeExAndDefault>()
    }
}
