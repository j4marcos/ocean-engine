//! What a phone needs from the engine. Android asks through Java (celular/android/Celular.java);
//! iOS has no such layer in Godot, so its few calls are made here.
#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JClass, JObject};
    use jni::JNIEnv;

    /// The network crates look for the app in `ndk_context` and panic when nobody has put it there.
    #[no_mangle]
    pub extern "system" fn Java_io_github_j4marcos_oceanengine_Celular_contexto(env: JNIEnv, _: JClass, app: JObject) {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let (Ok(vm), Ok(app)) = (env.get_java_vm(), env.new_global_ref(app)) else { return };
            unsafe { ndk_context::initialize_android_context(vm.get_java_vm_pointer().cast(), app.as_obj().as_raw().cast()) };
            // it must outlive the network threads, which is to say the game
            std::mem::forget(app);
        });
    }
}

#[cfg(target_os = "ios")]
mod iphone {
    use godot::prelude::*;
    use objc2::ffi;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{class, msg_send, sel};
    use std::ffi::{CStr, CString};
    use std::sync::{Mutex, OnceLock};

    type Obj = *mut AnyObject;
    type Opens = unsafe extern "C-unwind" fn(Obj, Sel, Obj, Obj);
    type Starts = unsafe extern "C-unwind" fn(Obj, Sel, Obj, Obj, Obj);
    static LINK: Mutex<String> = Mutex::new(String::new());
    static OPENS: OnceLock<Opens> = OnceLock::new();
    static STARTS: OnceLock<Starts> = OnceLock::new();
    /// background task in progress, 0 = none
    static TASK: Mutex<usize> = Mutex::new(0);

    fn text(s: &str) -> Obj {
        let c = CString::new(s.replace('\0', "")).unwrap();
        unsafe { msg_send![class!(NSString), stringWithUTF8String: c.as_ptr()] }
    }
    /// Keeps the address out of a set of UIOpenURLContext.
    unsafe fn keep(set: Obj) {
        if set.is_null() { return; }
        let one: Obj = msg_send![set, anyObject];
        if one.is_null() { return; }
        let url: Obj = msg_send![one, URL];
        let s: Obj = msg_send![url, absoluteString];
        let c: *const std::ffi::c_char = msg_send![s, UTF8String];
        if !c.is_null() { *LINK.lock().unwrap() = CStr::from_ptr(c).to_string_lossy().into_owned(); }
    }
    unsafe extern "C-unwind" fn opens(me: Obj, cmd: Sel, scene: Obj, set: Obj) {
        keep(set);
        if let Some(f) = OPENS.get() { f(me, cmd, scene, set); }
    }
    unsafe extern "C-unwind" fn starts(me: Obj, cmd: Sel, scene: Obj, session: Obj, options: Obj) {
        if !options.is_null() { keep(msg_send![options, URLContexts]); }
        if let Some(f) = STARTS.get() { f(me, cmd, scene, session, options); }
    }
    /// Godot drops the links iOS hands it. This listens in, from the moment the library loads, because
    /// the link that starts the game comes before the engine does.
    extern "C" fn listen() {
        unsafe {
            let Some(c) = AnyClass::get(c"GDTAppDelegate") else { return };
            let c = c as *const AnyClass as *mut AnyClass;
            let (a, b) = (sel!(scene:openURLContexts:), sel!(scene:willConnectToSession:options:));
            let (ma, mb) = (ffi::class_getInstanceMethod(c, a), ffi::class_getInstanceMethod(c, b));
            if ma.is_null() || mb.is_null() { return; }
            if let Some(f) = ffi::method_setImplementation(ma.cast_mut(), std::mem::transmute::<Opens, _>(opens)) { let _ = OPENS.set(std::mem::transmute(f)); }
            if let Some(f) = ffi::method_setImplementation(mb.cast_mut(), std::mem::transmute::<Starts, _>(starts)) { let _ = STARTS.set(std::mem::transmute(f)); }
        }
    }
    #[used]
    #[link_section = "__DATA,__mod_init_func"]
    static AT_LOAD: extern "C" fn() = listen;

    fn end() {
        let t = std::mem::take(&mut *TASK.lock().unwrap());
        if t != 0 { unsafe { let app: Obj = msg_send![class!(UIApplication), sharedApplication]; let _: () = msg_send![app, endBackgroundTask: t]; } }
    }

    #[derive(GodotClass)]
    #[class(no_init, base = Object)]
    pub struct Iphone {}
    #[godot_api]
    impl Iphone {
        #[func]
        fn link() -> GString { GString::from(&std::mem::take(&mut *LINK.lock().unwrap())) }
        /// The system sheet with WhatsApp, Messages and the rest.
        #[func]
        fn share(words: GString) {
            unsafe {
                let host: Obj = msg_send![class!(GDTAppDelegateService), viewController];
                if host.is_null() { return; }
                let items: Obj = msg_send![class!(NSArray), arrayWithObject: text(&words.to_string())];
                let none: Obj = std::ptr::null_mut();
                let sheet: Obj = msg_send![class!(UIActivityViewController), alloc];
                let sheet: Obj = msg_send![sheet, initWithActivityItems: items, applicationActivities: none];
                // an iPad shows it as a balloon and needs to know from where
                let balloon: Obj = msg_send![sheet, popoverPresentationController];
                if !balloon.is_null() { let v: Obj = msg_send![host, view]; let _: () = msg_send![balloon, setSourceView: v]; }
                let done: *const std::ffi::c_void = std::ptr::null();
                let _: () = msg_send![host, presentViewController: sheet, animated: true, completion: done.cast::<block2::Block<dyn Fn()>>()];
                let _: () = msg_send![sheet, release];
            }
        }
        /// Asks for the half minute or so that iOS grants after the game leaves the screen.
        #[func]
        fn hold(on: bool) {
            end();
            if !on { return; }
            unsafe {
                let app: Obj = msg_send![class!(UIApplication), sharedApplication];
                let late = block2::RcBlock::new(end);
                let t: usize = msg_send![app, beginBackgroundTaskWithExpirationHandler: &*late];
                *TASK.lock().unwrap() = t;
            }
        }
    }
}
