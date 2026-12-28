import hashlib
import json
from pathlib import Path
import sys


load_asset = (
    "pub(crate) unsafe fn load_asset(filepath: *const ::core::ffi::c_char, "
    r"""out: *mut android_asset) {
    if out.is_null() {
        return;
    }
    (*out).content = std::ptr::null_mut();
    (*out).content_length = 0;
    if filepath.is_null() || ACTIVITY.is_null() {
        return;
    }

    let env = attach_jni_env();
    let jni = &**env;
    let pending = || jni.ExceptionCheck.unwrap()(env) != 0;
    if pending() {
        return;
    }
    if jni.PushLocalFrame.unwrap()(env, 2) != 0 {
        jni.ExceptionClear.unwrap()(env);
        return;
    }

    let read = || {
        let class = jni.GetObjectClass.unwrap()(env, ACTIVITY);
        if pending() || class.is_null() {
            return;
        }
        let mid = jni.GetMethodID.unwrap()(
            env,
            class,
            b"getAssets\0".as_ptr() as _,
            b"()Landroid/content/res/AssetManager;\0".as_ptr() as _,
        );
        if pending() || mid.is_null() {
            return;
        }
        let manager = jni.CallObjectMethod.unwrap()(env, ACTIVITY, mid);
        if pending() || manager.is_null() {
            return;
        }
        let mgr = AAssetManager_fromJava(env, manager);
        if pending() || mgr.is_null() {
            return;
        }
        let asset = ndk_sys::AAssetManager_open(mgr, filepath, ndk_sys::AASSET_MODE_BUFFER as _);
        if asset.is_null() {
            return;
        }
        let length = ndk_sys::AAsset_getLength64(asset);
        if length < 0 || length > i32::MAX as i64 {
            ndk_sys::AAsset_close(asset);
            return;
        }
        let len = length as usize;
        let buffer = libc::malloc(len.max(1));
        if buffer.is_null() {
            ndk_sys::AAsset_close(asset);
            return;
        }
        let mut offset = 0;
        while offset < len {
            let dst = buffer.cast::<u8>().add(offset);
            let count = ndk_sys::AAsset_read(asset, dst.cast(), (len - offset) as _);
            if count <= 0 || count as usize > len - offset {
                break;
            }
            offset += count as usize;
        }
        ndk_sys::AAsset_close(asset);
        if offset == len {
            (*out).content = buffer.cast();
            (*out).content_length = length as _;
        } else {
            libc::free(buffer);
        }
    };
    read();
    if pending() {
        jni.ExceptionClear.unwrap()(env);
    }
    jni.PopLocalFrame.unwrap()(env, std::ptr::null_mut());
}"""
)

load_file_android = """fn load_file_android<F: Fn(Response)>(path: &str, on_loaded: F) {
    fn load_file_sync(path: &str) -> Response {
        use crate::native;

        let filename = std::ffi::CString::new(path).map_err(|_| Error::AndroidAssetLoadingError)?;
        let mut data = native::android_asset {
            content: std::ptr::null_mut(),
            content_length: 0,
        };
        unsafe {
            native::android::load_asset(filename.as_ptr(), &mut data);
            if data.content.is_null() {
                return Err(Error::AndroidAssetLoadingError);
            }
            let len = data.content_length as usize;
            let mut response = Vec::new();
            let result = response.try_reserve_exact(len);
            if result.is_ok() {
                response.extend_from_slice(std::slice::from_raw_parts(data.content.cast(), len));
            }
            libc::free(data.content.cast());
            result.map_err(|_| Error::AndroidAssetLoadingError)?;
            Ok(response)
        }
    }

    on_loaded(load_file_sync(path));
}"""


def patch(root):
    manifest = root / ".cargo-checksum.json"
    checksums = json.loads(manifest.read_bytes())
    original_files = checksums["files"].copy()
    package = (root / "Cargo.toml").read_text().split("[package]\n", 1)[-1].split("\n[", 1)[0]
    if 'version = "0.4.11"' not in package.splitlines():
        raise RuntimeError(f"Expected miniquad 0.4.11 in {root}")
    replacements = [
        (
            "src/native/android.rs",
            "a066c52f3dfee26ae8dfcdcd27808aadefffd00307c3b7cca96be08d91da213e",
            load_asset,
        ),
        (
            "src/fs.rs",
            "cbf903d60970d23189536e0a88a0c8257888ec6fd997c787d6b140b50b5cb648",
            load_file_android,
        ),
    ]
    changes = {}
    for name, digest, replacement in replacements:
        path = root / name
        source = path.read_bytes()
        signature = replacement.splitlines()[0].encode()
        if source.count(signature) != 1 or name not in checksums["files"]:
            raise RuntimeError(f"Unexpected miniquad Android template in {path}")
        start = source.index(signature)
        end = source.index(b"\n}", start) + 2
        original = source[start:end]
        if original != replacement.encode():
            if hashlib.sha256(original).hexdigest() != digest:
                raise RuntimeError(f"Unexpected miniquad Android function in {path}")
            source = source[:start] + replacement.encode() + source[end:]
            changes[path] = source
        checksums["files"][name] = hashlib.sha256(source).hexdigest()
    for path, source in changes.items():
        path.write_bytes(source)
    if checksums["files"] != original_files:
        manifest.write_text(json.dumps(checksums))


if __name__ == "__main__":
    patch(Path(sys.argv[1]) / "miniquad")
