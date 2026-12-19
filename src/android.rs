use crate::*;
use jni::{
    objects::{JByteArray, JObject, JString, JValue},
    sys::jstring,
    JNIEnv,
};
use std::os::fd::FromRawFd;
use std::sync::{Mutex, OnceLock};
struct Phone<'a, 'j> {
    env: &'a mut JNIEnv<'j>,
    activity: JObject<'j>,
}
impl Host for Phone<'_, '_> {
    fn io(&mut self, op: &str, uri: &str, data: &[u8]) -> Res<Vec<u8>> {
        let e = &mut self.env;
        let result = e.with_local_frame(12, |env| -> jni::errors::Result<Vec<u8>> {
            let op = env.new_string(op)?;
            let u = env.new_string(uri)?;
            let b = env.byte_array_from_slice(data)?;
            let bytes = env
                .call_method(
                    &self.activity,
                    "io",
                    "(Ljava/lang/String;Ljava/lang/String;[B)[B",
                    &[JValue::Object(&op), JValue::Object(&u), JValue::Object(&b)],
                )?
                .l()?;
            env.convert_byte_array(JByteArray::from(bytes))
        });
        match result {
            Ok(data) => Ok(data),
            Err(_) => {
                let err = e.exception_occurred().ok();
                let _ = e.exception_clear();
                if let Some(obj) = err {
                    if !obj.is_null() {
                        if let Ok(msg) = e
                            .call_method(obj, "getMessage", "()Ljava/lang/String;", &[])
                            .and_then(|x| x.l())
                        {
                            if !msg.is_null() {
                                if let Ok(s) = e.get_string(&JString::from(msg)) {
                                    return Err(s.into());
                                }
                            }
                        }
                    }
                }
                Err(format!("Android · {op}"))
            }
        }
    }
    fn disc(&mut self, uri: &str) -> Res<Disc> {
        let bytes = self.io("fd", uri, &[])?;
        let fd = i32::from_le_bytes(bytes.try_into().map_err(|_| "fd")?);
        ensure(fd >= 0, "fd")?;
        // The Android host transferred ownership using detachFd.
        Disc::open(unsafe { std::fs::File::from_raw_fd(fd) })
    }
}
static SESSION: OnceLock<Mutex<App>> = OnceLock::new();
#[no_mangle]
pub extern "system" fn Java_tr_pitlane_ugeditor_Main_send<'j>(
    mut env: JNIEnv<'j>,
    activity: JObject<'j>,
    cmd: JString<'j>,
    arg: JString<'j>,
) -> jstring {
    let call = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let cmd: String = env.get_string(&cmd).map(|s| s.into()).unwrap_or_default();
        let arg: String = env.get_string(&arg).map(|s| s.into()).unwrap_or_default();
        let mut app = SESSION
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|x| x.into_inner());
        let mut host = Phone {
            env: &mut env,
            activity,
        };
        app.dispatch(&mut host, &cmd, &arg)
    }));
    let text = call.unwrap_or_else(|_| "{\"info\":\"Rust error\"}".to_string());
    env.new_string(text)
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}
