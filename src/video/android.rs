use super::movie::{self, Movie};
use super::packed::Index;
use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys::*, ACTIVITY};
use std::ffi::CString;
use std::io::{self, Read};
use std::ptr::null_mut;

#[link(name = "jnigraphics")]
extern "C" {}

fn local_frame<T>(run: impl FnOnce(*mut JNIEnv) -> Option<T>) -> Option<T> {
    unsafe {
        let env = attach_jni_env();
        if env.is_null() {
            return None;
        }
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 12) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return None;
        }
        let result = run(env);
        let failed = jni.ExceptionCheck.unwrap()(env) != 0;
        if failed {
            jni.ExceptionClear.unwrap()(env);
        }
        jni.PopLocalFrame.unwrap()(env, null_mut());
        if failed {
            None
        } else {
            result
        }
    }
}

struct Asset(*mut AAsset);

impl Drop for Asset {
    fn drop(&mut self) {
        unsafe { AAsset_close(self.0) }
    }
}

impl Read for Asset {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = unsafe { AAsset_read(self.0, buf.as_mut_ptr().cast(), buf.len() as _) };
        usize::try_from(n).map_err(|_| io::Error::other("AAsset_read"))
    }
}

impl Asset {
    fn open(path: &str) -> Option<(Self, Index)> {
        let name = CString::new(format!("{}.mjpg", path.strip_suffix(".m4v")?)).ok()?;
        let mut asset = local_frame(|env| unsafe {
            let jni = &**env;
            let activity = ACTIVITY;
            if activity.is_null() {
                return None;
            }
            let class = jni.GetObjectClass.unwrap()(env, activity);
            if class.is_null() {
                return None;
            }
            let method = jni.GetMethodID.unwrap()(
                env,
                class,
                c"getAssets".as_ptr(),
                c"()Landroid/content/res/AssetManager;".as_ptr(),
            );
            if method.is_null() {
                return None;
            }
            let manager = jni.CallObjectMethod.unwrap()(env, activity, method);
            if jni.ExceptionCheck.unwrap()(env) != 0 || manager.is_null() {
                return None;
            }
            let mgr = AAssetManager_fromJava(env, manager);
            if mgr.is_null() {
                return None;
            }
            let ptr = AAssetManager_open(mgr, name.as_ptr(), AASSET_MODE_STREAMING as _);
            if ptr.is_null() {
                return None;
            }
            Some(Self(ptr))
        })?;
        let length = unsafe { AAsset_getLength64(asset.0) };
        let index = Index::read(&mut asset, length)?;
        Some((asset, index))
    }
}

fn decode(jpeg: &[u8], w: usize, h: usize, rgba: &mut [u8]) -> Option<()> {
    local_frame(|env| unsafe {
        let jni = &**env;
        let factory = jni.FindClass.unwrap()(env, c"android/graphics/BitmapFactory".as_ptr());
        if factory.is_null() {
            return None;
        }
        let decode = jni.GetStaticMethodID.unwrap()(
            env,
            factory,
            c"decodeByteArray".as_ptr(),
            c"([BII)Landroid/graphics/Bitmap;".as_ptr(),
        );
        if decode.is_null() {
            return None;
        }
        let len = jpeg.len() as i32;
        let bytes = jni.NewByteArray.unwrap()(env, len);
        if bytes.is_null() {
            return None;
        }
        jni.SetByteArrayRegion.unwrap()(env, bytes, 0, len, jpeg.as_ptr().cast());
        if jni.ExceptionCheck.unwrap()(env) != 0 {
            return None;
        }
        let bitmap = jni.CallStaticObjectMethod.unwrap()(env, factory, decode, bytes, 0i32, len);
        if jni.ExceptionCheck.unwrap()(env) != 0 || bitmap.is_null() {
            return None;
        }
        let class = jni.GetObjectClass.unwrap()(env, bitmap);
        if class.is_null() {
            return None;
        }
        let recycle = jni.GetMethodID.unwrap()(env, class, c"recycle".as_ptr(), c"()V".as_ptr());
        if recycle.is_null() {
            return None;
        }
        let mut info: AndroidBitmapInfo = std::mem::zeroed();
        if AndroidBitmap_getInfo(env, bitmap, &mut info) != 0
            || info.width as usize != w
            || info.height as usize != h
            || info.format != AndroidBitmapFormat_ANDROID_BITMAP_FORMAT_RGBA_8888 as i32
            || (info.stride as usize) < w * 4
        {
            return None;
        }
        let mut pixels = null_mut();
        if AndroidBitmap_lockPixels(env, bitmap, &mut pixels) != 0 {
            return None;
        }
        if !pixels.is_null() {
            for (y, row) in rgba.chunks_exact_mut(w * 4).enumerate() {
                let src = pixels.cast::<u8>().add(y * info.stride as usize);
                std::ptr::copy_nonoverlapping(src, row.as_mut_ptr(), row.len());
            }
        }
        if AndroidBitmap_unlockPixels(env, bitmap) != 0 {
            return None;
        }
        jni.CallVoidMethod.unwrap()(env, bitmap, recycle);
        (!pixels.is_null()).then_some(())
    })
}

pub fn probe(path: &str) -> Option<(usize, usize, f32)> {
    if path == "assets/videos/INTERNETOVERDOSE.m4v" {
        return Some((movie::WIDTH, movie::HEIGHT, 30.0));
    }
    let (_, index) = Asset::open(path)?;
    Some((index.w, index.h, index.fps))
}

struct Slides {
    asset: Asset,
    index: Index,
    jpeg: Vec<u8>,
}

enum Decoder {
    Slides(Slides),
    Movie(Movie),
}

pub struct Video {
    decoder: Decoder,
    rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub fps: f32,
    pub started: f64,
    pub shown: i64,
    last_frame_at: f64,
}

impl Video {
    pub fn open(path: &str, max_w: usize, now: f64) -> Option<Self> {
        if path == "assets/videos/INTERNETOVERDOSE.m4v" {
            let (w, h, fps) = probe(path)?;
            if w > max_w {
                return None;
            }
            let session = Movie::start();
            local_frame(|env| unsafe {
                let jni = &**env;
                let activity = ACTIVITY;
                if activity.is_null() {
                    return None;
                }
                let class = jni.GetObjectClass.unwrap()(env, activity);
                if class.is_null() {
                    return None;
                }
                let method = jni.GetMethodID.unwrap()(env, class, c"startMovie".as_ptr(), c"(I)V".as_ptr());
                if method.is_null() {
                    return None;
                }
                jni.CallVoidMethod.unwrap()(env, activity, method, session.id());
                Some(())
            })?;
            return Some(Self {
                decoder: Decoder::Movie(session),
                rgba: vec![],
                w,
                h,
                fps,
                started: now,
                shown: -1,
                last_frame_at: now,
            });
        }
        let (asset, index) = Asset::open(path)?;
        let (w, h, fps) = (index.w, index.h, index.fps);
        if w > max_w {
            return None;
        }
        let mut video = Self {
            decoder: Decoder::Slides(Slides {
                asset,
                index,
                jpeg: Vec::new(),
            }),
            rgba: vec![0; w * h * 4],
            w,
            h,
            fps,
            started: now,
            shown: -1,
            last_frame_at: now,
        };
        video.load(0)?;
        Some(video)
    }

    fn load(&mut self, frame: usize) -> Option<()> {
        let Decoder::Slides(s) = &mut self.decoder else {
            return None;
        };
        let start = s.index.offsets[frame];
        let end = s.index.offsets[frame + 1];
        if unsafe { AAsset_seek64(s.asset.0, start, 0) } != start {
            return None;
        }
        s.jpeg.resize((end - start) as usize, 0);
        s.asset.read_exact(&mut s.jpeg).ok()?;
        decode(&s.jpeg, self.w, self.h, &mut self.rgba)
    }

    pub fn frame(&mut self, now: f64) -> Option<&[u8]> {
        let target = match &self.decoder {
            Decoder::Slides(s) => s.index.target(self.shown, now - self.started)?,
            Decoder::Movie(m) => {
                if !m.take(now - self.started, &mut self.rgba) {
                    return None;
                }
                self.shown += 1;
                self.last_frame_at = now;
                return Some(&self.rgba);
            }
        };
        if target != 0 {
            self.load(target as usize)?;
        }
        self.shown = target;
        Some(&self.rgba)
    }

    pub fn reset_prepare_timeout(&mut self, now: f64) {
        self.started = now;
        self.last_frame_at = now;
    }

    pub fn stalled(&mut self, now: f64) -> bool {
        now - self.last_frame_at > 6.0 || self.shown < 0 && self.finished()
    }

    pub fn finished(&mut self) -> bool {
        match &self.decoder {
            Decoder::Slides(s) => self.shown == s.index.offsets.len() as i64 - 2,
            Decoder::Movie(m) => m.finished(),
        }
    }
}

#[no_mangle]
extern "system" fn Java_com_needy_desktop_MainActivity_movieEnded(_: *mut JNIEnv, _: jclass, session: jint) {
    movie::end(session);
}

#[no_mangle]
unsafe extern "system" fn Java_com_needy_desktop_MainActivity_movieFrame(
    env: *mut JNIEnv,
    _: jclass,
    session: jint,
    pts: jlong,
    y: jobject,
    ys: jint,
    u: jobject,
    us: jint,
    up: jint,
    v: jobject,
    vs: jint,
    vp: jint,
) -> jboolean {
    let jni = &**env;
    let plane = |buf, row: jint, step: jint| {
        let ptr = jni.GetDirectBufferAddress.unwrap()(env, buf);
        let len = jni.GetDirectBufferCapacity.unwrap()(env, buf);
        if ptr.is_null() || !(1..=16_777_216).contains(&len) {
            return None;
        }
        Some((
            std::slice::from_raw_parts(ptr.cast::<u8>(), len as usize),
            row as usize,
            step as usize,
        ))
    };
    let (Some(y), Some(u), Some(v)) = (plane(y, ys, 1), plane(u, us, up), plane(v, vs, vp)) else {
        return 0;
    };
    movie::submit(session, pts, [y, u, v]) as jboolean
}
