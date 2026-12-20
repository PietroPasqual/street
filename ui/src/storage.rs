//! localStorage sem quebrar: bloqueado ou cheio, o app segue só com a sessão.

fn local() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn get(key: &str) -> Option<String> {
    local()?.get_item(key).ok().flatten()
}

pub fn try_set(key: &str, value: &str) -> bool {
    local().is_some_and(|s| s.set_item(key, value).is_ok())
}

pub fn set(key: &str, value: &str) {
    let _ = try_set(key, value);
}
