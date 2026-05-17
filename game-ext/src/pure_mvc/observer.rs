use super::notification::Notification;

/// A notification observer that wraps a callback function.
///
/// Observers are used by the View to notify interested parties when
/// a notification is sent. Each Observer wraps a callback that is
/// invoked when the observed notification is dispatched.
pub struct Observer {
    callback: Box<dyn Fn(&Notification)>,
    context: String,
}

impl Observer {
    /// Creates a new observer with the given callback and context identifier.
    ///
    /// The context is typically the name of the Mediator that created the observer,
    /// and is used to identify and remove the observer later.
    pub fn new<F>(callback: F, context: impl Into<String>) -> Self
    where
        F: Fn(&Notification) + 'static,
    {
        Self {
            callback: Box::new(callback),
            context: context.into(),
        }
    }

    /// Invokes the observer's callback with the given notification.
    pub fn notify_observer(&self, notification: &Notification) {
        (self.callback)(notification);
    }

    /// Returns the context identifier of this observer.
    pub fn context(&self) -> &str {
        &self.context
    }
}
