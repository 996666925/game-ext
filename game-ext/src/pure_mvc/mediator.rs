use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::notification::Notification;
use super::observer::Observer;

/// The Mediator trait defines the interface for view-related objects
/// in the PureMVC framework.
///
/// Mediators act as intermediaries between view components and the
/// rest of the application. They listen for notifications and
/// translate them into actions on their view components.
///
/// To send notifications from a Mediator, use `Facade::instance().send_notification()`.
pub trait Mediator: Any {
    /// Returns the name of the mediator.
    fn mediator_name(&self) -> &str;

    /// Returns the list of notification names this mediator is interested in.
    fn list_notification_interests(&self) -> Vec<String>;

    /// Handles a notification that this mediator is interested in.
    ///
    /// Use `Facade::instance().send_notification(...)` to send notifications
    /// from within this method.
    fn handle_notification(&mut self, notification: &Notification);

    /// Called when the mediator is registered with the View.
    ///
    /// Use `Facade::instance().send_notification(...)` to send notifications
    /// upon registration (e.g., to request initial data).
    fn on_register(&mut self) {}

    /// Called when the mediator is removed from the View.
    fn on_remove(&mut self) {}
}

/// The View stores named references to Mediators and manages
/// the Observer mappings for notifications.
pub struct View {
    mediator_map: HashMap<String, Rc<RefCell<dyn Mediator>>>,
    observer_map: HashMap<String, Vec<Observer>>,
}

impl View {
    /// Creates a new empty View.
    pub fn new() -> Self {
        Self {
            mediator_map: HashMap::new(),
            observer_map: HashMap::new(),
        }
    }

    /// Registers a mediator with the view.
    ///
    /// The mediator's notification interests are automatically registered
    /// as observers. If a mediator with the same name already exists,
    /// it is replaced.
    ///
    /// Note: This method does NOT call `on_register`. The caller (typically
    /// the Facade) is responsible for calling `on_register` after this
    /// method returns, so that if `on_register` sends a notification,
    /// the View's RefCell is not already mutably borrowed.
    pub fn register_mediator(&mut self, mediator: Rc<RefCell<dyn Mediator>>) {
        let name = mediator.borrow().mediator_name().to_string();

        // Remove existing mediator with the same name
        if self.mediator_map.contains_key(&name) {
            self.remove_mediator(&name);
        }

        // Get notification interests
        let interests = mediator.borrow().list_notification_interests();

        // Store the mediator
        self.mediator_map.insert(name.clone(), mediator.clone());

        // Register observers for each interest
        for interest in interests {
            let med = mediator.clone();
            let observer = Observer::new(
                move |notification: &Notification| {
                    med.borrow_mut().handle_notification(notification);
                },
                name.clone(),
            );
            self.observer_map
                .entry(interest)
                .or_default()
                .push(observer);
        }
    }

    /// Retrieves a mediator by name.
    pub fn retrieve_mediator(&self, mediator_name: &str) -> Option<Rc<RefCell<dyn Mediator>>> {
        self.mediator_map.get(mediator_name).cloned()
    }

    /// Checks if a mediator with the given name is registered.
    pub fn has_mediator(&self, mediator_name: &str) -> bool {
        self.mediator_map.contains_key(mediator_name)
    }

    /// Removes a mediator from the view by name.
    ///
    /// Returns the removed mediator, if any.
    pub fn remove_mediator(&mut self, mediator_name: &str) -> Option<Rc<RefCell<dyn Mediator>>> {
        let mediator = self.mediator_map.remove(mediator_name)?;

        // Remove all observers for this mediator
        for observers in self.observer_map.values_mut() {
            observers.retain(|observer| observer.context() != mediator_name);
        }

        // Clean up empty observer lists
        self.observer_map.retain(|_, observers| !observers.is_empty());

        // Call on_remove
        mediator.borrow_mut().on_remove();

        Some(mediator)
    }

    /// Notifies all observers that are interested in the given notification.
    pub fn notify_observers(&self, notification: &Notification) {
        if let Some(observers) = self.observer_map.get(notification.name()) {
            // Clone the observer list to allow mutations during iteration
            let observers: Vec<_> = observers.iter().collect();
            for observer in observers {
                observer.notify_observer(notification);
            }
        }
    }

    /// Registers an observer for a specific notification name.
    pub fn register_observer(&mut self, notification_name: impl Into<String>, observer: Observer) {
        self.observer_map
            .entry(notification_name.into())
            .or_default()
            .push(observer);
    }

    /// Removes all observers with the given context from the specified notification.
    pub fn remove_observer(&mut self, notification_name: &str, context: &str) {
        if let Some(observers) = self.observer_map.get_mut(notification_name) {
            observers.retain(|observer| observer.context() != context);
        }
    }

    /// Returns the names of all registered mediators.
    pub fn list_mediators(&self) -> Vec<String> {
        self.mediator_map.keys().cloned().collect()
    }
}

impl Default for View {
    fn default() -> Self {
        Self::new()
    }
}
