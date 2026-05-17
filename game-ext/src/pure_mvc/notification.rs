use std::any::Any;
use std::rc::Rc;

/// A PureMVC Notification object.
///
/// Notifications are the primary means of communication between actors
/// (Proxies, Mediators, Commands) in the PureMVC framework.
#[derive(Clone)]
pub struct Notification {
    name: String,
    body: Option<Rc<dyn Any>>,
    kind: Option<String>,
}

impl Notification {
    /// Creates a new notification with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            body: None,
            kind: None,
        }
    }

    /// Creates a new notification with the given name and body.
    pub fn with_body(name: impl Into<String>, body: impl Any) -> Self {
        Self {
            name: name.into(),
            body: Some(Rc::new(body)),
            kind: None,
        }
    }

    /// Creates a new notification with the given name, body, and kind.
    pub fn with_body_and_kind(
        name: impl Into<String>,
        body: impl Any,
        kind: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            body: Some(Rc::new(body)),
            kind: Some(kind.into()),
        }
    }

    /// Returns the name of the notification.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the body of the notification as `Rc<dyn Any>`, if any.
    pub fn body(&self) -> Option<Rc<dyn Any>> {
        self.body.clone()
    }

    /// Attempts to downcast the body to the specified type.
    pub fn body_as<T: 'static>(&self) -> Option<Rc<T>> {
        self.body.clone().and_then(|b| b.downcast::<T>().ok())
    }

    /// Returns the kind of the notification, if any.
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// Sets the body of the notification.
    pub fn set_body(&mut self, body: impl Any) {
        self.body = Some(Rc::new(body));
    }

    /// Sets the kind of the notification.
    pub fn set_kind(&mut self, kind: impl Into<String>) {
        self.kind = Some(kind.into());
    }
}

impl std::fmt::Debug for Notification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Notification")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .finish()
    }
}

impl std::fmt::Display for Notification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Notification[name={}", self.name)?;
        if let Some(kind) = &self.kind {
            write!(f, ", kind={}", kind)?;
        }
        write!(f, "]")
    }
}
