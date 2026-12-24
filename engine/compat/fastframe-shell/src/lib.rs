//! Not the real fastframe-shell, which keeps an egui window alive. The engine only needs its `Waker`: it tells the
//! interface that events are waiting. Here it is a callback that the bridge connects to Qt's event loop.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Wakes the interface from any thread. Clones wake the same interface.
#[derive(Clone, Default)]
pub struct Waker {
    context: Arc<Mutex<Option<egui::Context>>>,
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Waker").field("attached", &self.lock().is_some()).finish()
    }
}

impl Waker {
    /// Events that came before are still waiting in the backend, so the interface has to look once itself.
    pub fn attach(&self, context: &egui::Context) {
        *self.lock() = Some(context.clone());
    }

    pub fn detach(&self) {
        *self.lock() = None;
    }

    pub fn wake(&self) {
        let context = self.lock().clone();
        if let Some(context) = context {
            context.request_repaint();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<egui::Context>> {
        self.context.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn wakes_only_while_attached() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let waker = Waker::default();
        waker.wake();
        waker.attach(&egui::Context::new(move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
        }));
        waker.clone().wake();
        waker.detach();
        waker.wake();
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }
}
