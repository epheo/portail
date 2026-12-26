//! A channel of Gateways to reconcile, its receiver kept until the
//! controller takes it.

use std::sync::Mutex;

use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};

pub(super) struct Wakes<T> {
    sender: UnboundedSender<T>,
    receiver: Mutex<Option<UnboundedReceiver<T>>>,
}

impl<T> Default for Wakes<T> {
    fn default() -> Self {
        let (sender, receiver) = mpsc::unbounded();
        Self {
            sender,
            receiver: Mutex::new(Some(receiver)),
        }
    }
}

impl<T> Wakes<T> {
    pub(super) fn send(&self, wake: T) {
        let _ = self.sender.unbounded_send(wake);
    }

    pub(super) fn take(&self) -> Option<UnboundedReceiver<T>> {
        self.receiver
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take()
    }
}
