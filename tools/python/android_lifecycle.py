import hashlib
import json
from pathlib import Path
import sys


def patch(source):
    def replace(old, new):
        nonlocal source
        if source.count(new) == 1:
            return
        if source.count(old) != 1:
            raise RuntimeError(f'Unexpected miniquad Android lifecycle: {old}')
        source = source.replace(old, new)

    replace('    Destroy,', '    Destroy,\n    Rebind(ndk_sys::jobject),')
    fullscreen = 'unsafe fn set_full_screen(env: *mut ndk_sys::JNIEnv, fullscreen: bool) {'
    replace(fullscreen, fullscreen + '\n    if ACTIVITY.is_null() { return; }')
    replace('''    ACTIVITY = (**env).NewGlobalRef.unwrap()(env, activity);
    quad_main();''', '''    let next = (**env).NewGlobalRef.unwrap()(env, activity);
    if next.is_null() { return; }
    if MESSAGES_TX.with(|tx| tx.borrow().is_some()) {
        send_message(Message::Rebind(next));
    } else {
        ACTIVITY = next;
        quad_main();
    }''')
    replace('impl MainThreadState {', '''unsafe fn rebind_activity(next: ndk_sys::jobject) {
    let old = ACTIVITY;
    ACTIVITY = next;
    if !old.is_null() {
        let env = attach_jni_env();
        (**env).DeleteGlobalRef.unwrap()(env, old);
    }
}

impl MainThreadState {
    unsafe fn release_window(&mut self) {
        if !self.surface.is_null() { self.destroy_surface(); }
        if !self.window.is_null() {
            ndk_sys::ANativeWindow_release(self.window);
            self.window = std::ptr::null_mut();
        }
    }''')
    replace('''        if !self.window.is_null() {
            ndk_sys::ANativeWindow_release(self.window);
        }
        self.window = window;
        if self.surface.is_null() == false {
            self.destroy_surface();
        }''', '''        self.release_window();
        self.window = window;''')
    replace('''            Message::SurfaceDestroyed => unsafe {
                self.destroy_surface();
            },''', '''            Message::SurfaceDestroyed => unsafe {
                self.release_window();
            },''')
    replace('''            Message::Destroy => {
                self.quit = true;
                self.event_handler.quit_requested_event()
            }''', '''            Message::Destroy => unsafe {
                self.release_window();
                rebind_activity(std::ptr::null_mut());
            },
            Message::Rebind(next) => unsafe {
                rebind_activity(next);
            },''')
    replace('''            ShowKeyboard(show) => unsafe {
                let env = attach_jni_env();''', '''            ShowKeyboard(show) => unsafe {
                if ACTIVITY.is_null() { return; }
                let env = attach_jni_env();''')
    replace('''        let window = 'a: loop {
            match rx.try_recv() {
                Ok(Message::SurfaceCreated { window }) => {
                    break 'a window;
                }
                _ => {}
            }
        };
        let (screen_width, screen_height) = 'a: loop {
            match rx.try_recv() {
                Ok(Message::SurfaceChanged { width, height }) => {
                    break 'a (width as f32, height as f32);
                }
                _ => {}
            }
        };''', '''        let mut pending = None;
        let (window, screen_width, screen_height) = loop {
            match rx.recv() {
                Ok(Message::SurfaceCreated { window }) => {
                    if let Some(old) = pending.replace(window) { ndk_sys::ANativeWindow_release(old); }
                }
                Ok(Message::SurfaceChanged { width, height }) => {
                    if let Some(window) = pending.take() { break (window, width as f32, height as f32); }
                }
                Ok(Message::SurfaceDestroyed) => {
                    if let Some(old) = pending.take() { ndk_sys::ANativeWindow_release(old); }
                }
                Ok(Message::Destroy) => {
                    if let Some(old) = pending.take() { ndk_sys::ANativeWindow_release(old); }
                    rebind_activity(std::ptr::null_mut());
                }
                Ok(Message::Rebind(next)) => {
                    rebind_activity(next);
                    if conf.fullscreen { set_full_screen(attach_jni_env(), true); }
                }
                Err(_) => return,
                _ => {}
            }
        };''')
    replace('''        while !s.quit {
            let block_on_wait''', '''        while !s.quit {
            if s.surface.is_null() {
                match rx.recv() {
                    Ok(msg) => s.process_message(msg),
                    Err(_) => break,
                }
                continue;
            }
            let block_on_wait''')
    replace('''            if !conf.platform.blocking_event_loop || s.update_requested {
                s.frame();''', '''            if !s.surface.is_null() && (!conf.platform.blocking_event_loop || s.update_requested) {
                s.frame();''')
    return source


def apply(vendor):
    root = Path(vendor) / 'miniquad'
    path = 'src/native/android.rs'
    native = root / path
    manifest = root / '.cargo-checksum.json'
    checksums = json.loads(manifest.read_text())
    updated = patch(native.read_text())
    if updated != patch(updated):
        raise RuntimeError('Non-idempotent Android lifecycle patch')
    native.write_text(updated)
    checksums['files'][path] = hashlib.sha256(native.read_bytes()).hexdigest()
    manifest.write_text(json.dumps(checksums))


if __name__ == '__main__':
    apply(sys.argv[1])
