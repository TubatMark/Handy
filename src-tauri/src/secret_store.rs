//! Handy M4rk: keeps post-processing API keys in the macOS Keychain instead of
//! as plain text in `settings_store.json`.
//!
//! In memory, `AppSettings.post_process_api_keys` still holds the real keys, so
//! the rest of the app is unchanged. Only the copy written to disk is blanked:
//! [`hydrate`] fills empty keys from the Keychain after a load, and
//! [`for_disk`] moves keys into the Keychain before a save. A key that cannot
//! be written to the Keychain stays in the JSON file (upstream behavior) rather
//! than being lost.
//!
//! On other platforms, and in unit tests (so they never touch the real
//! Keychain), both functions keep upstream behavior.

use std::collections::HashMap;

/// Fills each empty key in `keys` from the Keychain.
pub fn hydrate(keys: &mut HashMap<String, String>) {
    imp::hydrate(keys)
}

/// Returns the copy of `keys` to write to disk. Non-empty keys are moved into
/// the Keychain and blanked; a key the user cleared is deleted from it.
pub fn for_disk(keys: &HashMap<String, String>) -> HashMap<String, String> {
    imp::for_disk(keys)
}

#[cfg(all(target_os = "macos", not(test)))]
mod imp {
    use log::warn;
    use security_framework::passwords::{
        delete_generic_password, get_generic_password, set_generic_password,
    };
    use std::collections::HashMap;
    use std::sync::Mutex;

    const SERVICE: &str = "com.m4rk.handy";
    /// `errSecItemNotFound` from Security.framework.
    const ITEM_NOT_FOUND: i32 = -25300;

    /// What the Keychain holds per provider id, so settings reads (frequent)
    /// hit the Keychain once per provider and never prompt twice.
    static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

    fn account(provider_id: &str) -> String {
        format!("post-process-api-key:{provider_id}")
    }

    fn cached(cache: &mut HashMap<String, Option<String>>, id: &str) -> Option<String> {
        if let Some(value) = cache.get(id) {
            return value.clone();
        }
        let value = match get_generic_password(SERVICE, &account(id)) {
            Ok(bytes) => String::from_utf8(bytes).ok(),
            Err(e) if e.code() == ITEM_NOT_FOUND => None,
            Err(e) => {
                // Includes the user denying access. Cached as None so the
                // prompt doesn't repeat on every settings read.
                warn!("Keychain read failed for provider '{id}': {e}");
                None
            }
        };
        cache.insert(id.to_string(), value.clone());
        value
    }

    pub fn hydrate(keys: &mut HashMap<String, String>) {
        let mut guard = CACHE.lock().unwrap_or_else(|p| p.into_inner());
        let cache = guard.get_or_insert_with(HashMap::new);
        for (id, value) in keys.iter_mut() {
            if value.is_empty() {
                if let Some(stored) = cached(cache, id) {
                    *value = stored;
                }
            }
        }
    }

    pub fn for_disk(keys: &HashMap<String, String>) -> HashMap<String, String> {
        let mut guard = CACHE.lock().unwrap_or_else(|p| p.into_inner());
        let cache = guard.get_or_insert_with(HashMap::new);
        let mut out = HashMap::with_capacity(keys.len());
        for (id, value) in keys {
            let on_disk = if value.is_empty() {
                if cached(cache, id).is_some() {
                    match delete_generic_password(SERVICE, &account(id)) {
                        Ok(()) => {
                            cache.insert(id.clone(), None);
                        }
                        Err(e) => warn!("Keychain delete failed for provider '{id}': {e}"),
                    }
                }
                String::new()
            } else if cached(cache, id).as_deref() == Some(value.as_str()) {
                String::new()
            } else {
                match set_generic_password(SERVICE, &account(id), value.as_bytes()) {
                    Ok(()) => {
                        cache.insert(id.clone(), Some(value.clone()));
                        String::new()
                    }
                    Err(e) => {
                        warn!(
                            "Keychain write failed for provider '{id}' ({e}); keeping it in settings"
                        );
                        value.clone()
                    }
                }
            };
            out.insert(id.clone(), on_disk);
        }
        out
    }
}

#[cfg(not(all(target_os = "macos", not(test))))]
mod imp {
    use std::collections::HashMap;

    pub fn hydrate(_keys: &mut HashMap<String, String>) {}

    pub fn for_disk(keys: &HashMap<String, String>) -> HashMap<String, String> {
        keys.clone()
    }
}
