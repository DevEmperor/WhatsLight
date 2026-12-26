//! Small previews that arrive inside messages. They stay in memory: written to disk, they would be the only part of
//! an encrypted archive that anybody can read.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

const KEPT: usize = 1500;
/// Those of videos are larger
const KEPT_BYTES: usize = 24 * 1024 * 1024;

#[derive(Default)]
struct Store {
    by_key: HashMap<String, Arc<[u8]>>,
    order: VecDeque<String>,
    bytes: usize,
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

/// The preview with a name from [`keep`].
pub(crate) fn thumbnail(name: &str) -> Option<Arc<[u8]>> {
    let store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let key = name.rsplit_once('#').map_or(name, |(key, _)| key);
    store.as_ref()?.by_key.get(key).cloned()
}

/// Remembers a preview and returns the name the window asks for it with. A better one for the same key has another name,
/// so that the window looks again.
pub(crate) fn keep(key: &str, bytes: &[u8]) -> String {
    let mut store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let store = store.get_or_insert_default();
    if store.by_key.get(key).is_none_or(|known| known.len() != bytes.len()) {
        store.bytes += bytes.len();
        match store.by_key.insert(key.to_owned(), bytes.into()) {
            Some(old) => store.bytes -= old.len(),
            None => store.order.push_back(key.to_owned()),
        }
        while store.order.len() > KEPT || store.bytes > KEPT_BYTES && store.order.len() > 1 {
            if let Some(oldest) = store.order.pop_front()
                && let Some(gone) = store.by_key.remove(&oldest)
            {
                store.bytes -= gone.len();
            }
        }
    }
    format!("{key}#{}", bytes.len())
}

pub(crate) fn forget_all() {
    *STORE.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_better_picture_has_another_name() {
        let small = keep("pictures-test", &[1, 2, 3]);
        assert_eq!(thumbnail(&small).as_deref(), Some(&[1u8, 2, 3][..]));
        let large = keep("pictures-test", &[4; 40]);
        assert_ne!(small, large);
        assert_eq!(thumbnail(&large).map(|bytes| bytes.len()), Some(40));
        assert_eq!(keep("pictures-test", &[4; 40]), large);
        assert!(thumbnail("nothing#3").is_none());
    }
}
