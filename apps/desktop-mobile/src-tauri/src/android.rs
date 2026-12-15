//! Ponts JNI vers `PontBridge` (verrou multicast, fichiers, Téléchargements).
//!
//! Le `JavaVM` et l'activité appartiennent au runtime Android : on ne les
//! détruit pas en quittant la fonction.

use std::path::Path;
use std::sync::Mutex;

use jni::objects::{GlobalRef, JObject, JString, JValue};
use jni::JavaVM;

/// Classe résolue via le class loader de l'application. `FindClass` sur un
/// thread attaché depuis Rust utilise le class loader système et ne voit pas
/// `PontBridge`.
static BRIDGE_CLASS: Mutex<Option<GlobalRef>> = Mutex::new(None);

fn with_activity<T>(
    body: impl FnOnce(&mut jni::JNIEnv, &JObject) -> Result<T, String>,
) -> Result<T, String> {
    let context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|error| error.to_string())?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(context.context().cast()) };
    let result = body(&mut env, &activity);
    // Une exception encore en attente ferait avorter le détachement du fil.
    clear_jni_exception(&mut env);
    // Références globales du processus, pas des locales à libérer.
    std::mem::forget(activity);
    drop(env);
    std::mem::forget(vm);
    result
}

fn check_status(value: String) -> Result<String, String> {
    if let Some(message) = value.strip_prefix("error:") {
        Err(message.to_string())
    } else {
        Ok(value)
    }
}

/// Un appel JNI en erreur laisse souvent l'exception Java en attente.
/// La détacher avec le fil ferait avorter le processus.
fn clear_jni_exception(env: &mut jni::JNIEnv) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

macro_rules! jni_call {
    ($env:expr, $call:expr) => {
        match $call {
            Ok(value) => value,
            Err(error) => {
                clear_jni_exception($env);
                return Err(error.to_string());
            }
        }
    };
}

fn bridge_class(env: &mut jni::JNIEnv, activity: &JObject) -> Result<GlobalRef, String> {
    if let Some(class) = BRIDGE_CLASS.lock().map_err(|error| error.to_string())?.clone() {
        return Ok(class);
    }
    let loader = jni_call!(
        env,
        env.call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])
            .and_then(|value| value.l())
    );
    let name = jni_call!(env, env.new_string("app.pont.local.PontBridge"));
    let class = jni_call!(
        env,
        env.call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&name)],
        )
        .and_then(|value| value.l())
    );
    if env.exception_check().unwrap_or(false) {
        clear_jni_exception(env);
        return Err("PontBridge introuvable".into());
    }
    let global = jni_call!(env, env.new_global_ref(&class));
    *BRIDGE_CLASS.lock().map_err(|error| error.to_string())? = Some(global.clone());
    Ok(global)
}

fn call_bridge(
    env: &mut jni::JNIEnv,
    activity: &JObject,
    method: &str,
    signature: &str,
    extra: &[JValue],
) -> Result<String, String> {
    let class = bridge_class(env, activity)?;
    let mut args = Vec::with_capacity(1 + extra.len());
    args.push(JValue::Object(activity));
    args.extend_from_slice(extra);
    let value = jni_call!(env, env.call_static_method(&class, method, signature, &args));
    if env.exception_check().unwrap_or(false) {
        clear_jni_exception(env);
        return Err(format!("{method} a levé une exception"));
    }
    let object = jni_call!(env, value.l());
    let text: String = jni_call!(env, env.get_string(&JString::from(object))).into();
    check_status(text)
}

pub fn acquire_multicast() -> Result<(), String> {
    with_activity(|env, activity| {
        call_bridge(
            env,
            activity,
            "acquireMulticast",
            "(Landroid/content/Context;)Ljava/lang/String;",
            &[],
        )?;
        Ok(())
    })
}

pub fn ensure_camera(request: bool) -> Result<(), String> {
    with_activity(|env, activity| {
        call_bridge(
            env,
            activity,
            "ensureCamera",
            "(Landroid/app/Activity;Z)Ljava/lang/String;",
            &[JValue::Bool(u8::from(request))],
        )?;
        Ok(())
    })
}

pub fn open_downloads() -> Result<(), String> {
    with_activity(|env, activity| {
        call_bridge(
            env,
            activity,
            "openDownloads",
            "(Landroid/app/Activity;)Ljava/lang/String;",
            &[],
        )?;
        Ok(())
    })
}

pub fn materialize_paths(dest_dir: &Path, paths: &[String]) -> Result<Vec<String>, String> {
    let dir = dest_dir.to_string_lossy().to_string();
    with_activity(|env, activity| {
        let mut copied = Vec::with_capacity(paths.len());
        for path in paths {
            let uri = env
                .new_string(path)
                .map_err(|error| error.to_string())?;
            let folder = env
                .new_string(&dir)
                .map_err(|error| error.to_string())?;
            let saved = call_bridge(
                env,
                activity,
                "materialize",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&uri), JValue::Object(&folder)],
            )?;
            copied.push(saved);
        }
        Ok(copied)
    })
}

pub fn publish_download(path: &Path, mime: &str) -> Result<(), String> {
    let path = path.to_string_lossy().to_string();
    let mime = mime.to_string();
    with_activity(|env, activity| {
        let source = env
            .new_string(&path)
            .map_err(|error| error.to_string())?;
        let kind = env
            .new_string(&mime)
            .map_err(|error| error.to_string())?;
        call_bridge(
            env,
            activity,
            "publishDownload",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            &[JValue::Object(&source), JValue::Object(&kind)],
        )?;
        Ok(())
    })
}
