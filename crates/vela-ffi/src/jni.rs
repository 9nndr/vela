//! Zero-dependency native Android JNI bridge for `app.vela.music.VelaNative.dispatchJson`.
//! Matches the exact `JNIEnv` function table offsets defined in Android NDK `jni.h`.

#![allow(non_snake_case)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

type JniEnv = *const *const *const c_void;
type JObject = *mut c_void;
type JString = *mut c_void;
type JBoolean = u8;

// Exact JNIEnv vtable indices per Android NDK jni.h:
// 167: NewStringUTF
// 169: GetStringUTFChars
// 170: ReleaseStringUTFChars
const IDX_NEW_STRING_UTF: usize = 167;
const IDX_GET_STRING_UTF_CHARS: usize = 169;
const IDX_RELEASE_STRING_UTF_CHARS: usize = 170;

type GetStringUtfCharsFn =
    unsafe extern "C" fn(env: JniEnv, s: JString, is_copy: *mut JBoolean) -> *const c_char;
type ReleaseStringUtfCharsFn =
    unsafe extern "C" fn(env: JniEnv, s: JString, chars: *const c_char);
type NewStringUtfFn = unsafe extern "C" fn(env: JniEnv, utf: *const c_char) -> JString;

unsafe fn jstring_to_string(env: JniEnv, input: JString) -> String {
    if env.is_null() || input.is_null() {
        return String::new();
    }
    let vtable = *env;
    let get_fn: GetStringUtfCharsFn = std::mem::transmute(*vtable.add(IDX_GET_STRING_UTF_CHARS));
    let rel_fn: ReleaseStringUtfCharsFn =
        std::mem::transmute(*vtable.add(IDX_RELEASE_STRING_UTF_CHARS));
    let mut is_copy: JBoolean = 0;
    let ptr = get_fn(env, input, &mut is_copy);
    if ptr.is_null() {
        return String::new();
    }
    let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    rel_fn(env, input, ptr);
    s
}

unsafe fn string_to_jstring(env: JniEnv, output: &str) -> JString {
    if env.is_null() {
        return std::ptr::null_mut();
    }
    let vtable = *env;
    let new_fn: NewStringUtfFn = std::mem::transmute(*vtable.add(IDX_NEW_STRING_UTF));
    let c = CString::new(output)
        .unwrap_or_else(|_| CString::new(r#"{"ok":false,"error":"nul byte"}"#).unwrap());
    new_fn(env, c.as_ptr())
}

#[no_mangle]
pub unsafe extern "C" fn Java_app_vela_music_VelaNative_dispatchJson(
    env: JniEnv,
    _class: JObject,
    request: JString,
) -> JString {
    let req = jstring_to_string(env, request);
    let resp = crate::dispatch_command(&req);
    string_to_jstring(env, &resp)
}
