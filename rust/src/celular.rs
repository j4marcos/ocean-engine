//! What Android needs from the engine; the rest is in celular/android/Celular.java.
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
