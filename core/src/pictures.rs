//! Small previews that arrive inside messages. They stay in memory: written to disk, they would be the only part of
//! an encrypted archive that anybody can read.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

const KEPT: usize = 1500;

#[derive(Default)]
struct Store {
    by_key: HashMap<String, Arc<[u8]>>,
    order: VecDeque<String>,
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

pub(crate) fn thumbnail(key: &str) -> Option<Arc<[u8]>> {
    let store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    store.as_ref()?.by_key.get(key).cloned()
}

/// Remembers a preview and returns the name the window asks for it with.
pub(crate) fn keep(key: &str, bytes: &[u8]) -> String {
    let mut store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let store = store.get_or_insert_default();
    if store.by_key.get(key).is_none_or(|known| known.len() != bytes.len()) {
        if store.by_key.insert(key.to_owned(), bytes.into()).is_none() {
            store.order.push_back(key.to_owned());
        }
        while store.order.len() > KEPT {
            if let Some(oldest) = store.order.pop_front() {
                store.by_key.remove(&oldest);
            }
        }
    }
    key.to_owned()
}

pub(crate) fn forget_all() {
    *STORE.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
