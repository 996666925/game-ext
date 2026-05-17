use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use super::command::Controller;
use super::mediator::{Mediator, View};
use super::notification::Notification;
use super::proxy::{Model, Proxy};

thread_local! {
    pub static FACADE: RefCell<Option<Rc<Facade>>> = const { RefCell::new(None) };
}

/// The Facade provides a unified interface to the Model, View, and Controller.
///
/// The Facade is implemented as a **thread-local singleton**. Access it via
/// [`Facade::instance()`]. This matches the original PureMVC design where
/// actors (Mediators, Commands, Proxies) can send notifications simply by
/// calling `Facade::instance().send_notification(...)`.
///
/// # Singleton Access
///
/// ```ignore
/// let facade = Facade::instance();
/// facade.send_notification("STARTUP");
/// ```
///
/// # Resetting for Tests
///
/// ```ignore
/// Facade::reset(); // clears the singleton; next instance() creates a fresh one
/// ```
pub struct Facade {
    model: Rc<RefCell<Model>>,
    view: Rc<RefCell<View>>,
    controller: Rc<RefCell<Controller>>,
}

impl Facade {
    /// Returns the singleton Facade instance, creating it on first access.
    pub fn instance() -> Rc<Facade> {
        FACADE.with(|cell| {
            if let Some(facade) = cell.borrow().as_ref() {
                return facade.clone();
            }
            let facade = Rc::new(Facade::new_inner());
            *cell.borrow_mut() = Some(facade.clone());
            facade
        })
    }

    /// Resets the singleton so that the next call to `instance()` creates
    /// a fresh Facade. Intended for use in tests.
    pub fn reset() {
        FACADE.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }

    fn new_inner() -> Self {
        Self {
            model: Rc::new(RefCell::new(Model::new())),
            view: Rc::new(RefCell::new(View::new())),
            controller: Rc::new(RefCell::new(Controller::new())),
        }
    }

    // ====== Proxy operations ======

    /// Registers a typed proxy with the Model (supports `retrieve_proxy_as`).
    pub fn register_proxy<T: Proxy + 'static>(&self, proxy: Rc<RefCell<T>>) {
        self.model.borrow_mut().register_proxy(proxy);
    }

    /// Registers a dynamically-typed proxy (no typed retrieval).
    pub fn register_proxy_dyn(&self, proxy: Rc<RefCell<dyn Proxy>>) {
        self.model.borrow_mut().register_proxy_dyn(proxy);
    }

    /// Retrieves a proxy by type.
    ///
    /// The proxy name is obtained from `T::name()`, so no name string
    /// is needed.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let proxy = facade.retrieve_proxy::<GameProxy>().unwrap();
    /// proxy.borrow_mut().set_score(100);
    /// ```
    pub fn retrieve_proxy<T: Proxy + 'static>(&self) -> Option<Rc<RefCell<T>>> {
        self.model.borrow().retrieve_proxy()
    }

    /// Retrieves a proxy by name without type information.
    pub fn retrieve_proxy_dyn(&self, proxy_name: &str) -> Option<Rc<RefCell<dyn Proxy>>> {
        self.model.borrow().retrieve_proxy_dyn(proxy_name)
    }

    /// Checks if a proxy with the given name is registered.
    pub fn has_proxy(&self, proxy_name: &str) -> bool {
        self.model.borrow().has_proxy(proxy_name)
    }

    /// Removes a proxy from the Model by name.
    pub fn remove_proxy(&self, proxy_name: &str) -> Option<Rc<RefCell<dyn Proxy>>> {
        self.model.borrow_mut().remove_proxy(proxy_name)
    }

    // ====== Mediator operations ======

    /// Registers a mediator with the View.
    ///
    /// The mediator's `on_register` callback is called after the internal
    /// registration is complete, allowing it to send notifications.
    pub fn register_mediator(&self, mediator: Rc<RefCell<dyn Mediator>>) {
        // Register internally (does not call on_register)
        self.view.borrow_mut().register_mediator(mediator.clone());
        // Release the mutable borrow, then call on_register.
        // This way, if on_register sends a notification via Facade::instance(),
        // the View's RefCell is not already mutably borrowed.
        mediator.borrow_mut().on_register();
    }

    /// Retrieves a mediator by name.
    pub fn retrieve_mediator(&self, mediator_name: &str) -> Option<Rc<RefCell<dyn Mediator>>> {
        self.view.borrow().retrieve_mediator(mediator_name)
    }

    /// Checks if a mediator with the given name is registered.
    pub fn has_mediator(&self, mediator_name: &str) -> bool {
        self.view.borrow().has_mediator(mediator_name)
    }

    /// Removes a mediator from the View by name.
    pub fn remove_mediator(&self, mediator_name: &str) -> Option<Rc<RefCell<dyn Mediator>>> {
        self.view.borrow_mut().remove_mediator(mediator_name)
    }

    // ====== Command operations ======

    /// Registers a command factory for the given notification name.
    pub fn register_command<F>(&self, notification_name: impl Into<String>, factory: F)
    where
        F: Fn() -> Box<dyn super::command::Command> + 'static,
    {
        self.controller
            .borrow_mut()
            .register_command(notification_name, factory);
    }

    /// Checks if a command is registered for the given notification name.
    pub fn has_command(&self, notification_name: &str) -> bool {
        self.controller.borrow().has_command(notification_name)
    }

    /// Removes the command mapping for the given notification name.
    pub fn remove_command(&self, notification_name: &str) {
        self.controller.borrow_mut().remove_command(notification_name);
    }

    // ====== Notification operations ======

    /// Sends a notification with the given name.
    pub fn send_notification(&self, name: &str) {
        self.notify_observers(&Notification::new(name));
    }

    /// Sends a notification with the given name and body.
    pub fn send_notification_with_body(&self, name: &str, body: impl Any) {
        self.notify_observers(&Notification::with_body(name, body));
    }

    /// Sends a notification with the given name, body, and kind.
    pub fn send_notification_with_body_and_kind(
        &self,
        name: &str,
        body: impl Any,
        kind: &str,
    ) {
        self.notify_observers(&Notification::with_body_and_kind(name, body, kind));
    }

    /// Notifies observers and executes commands for the given notification.
    fn notify_observers(&self, notification: &Notification) {
        // Use borrow() (immutable) so that nested calls from within
        // Command::execute or Mediator::handle_notification work without panic.
        self.controller.borrow().execute_command(notification);
        self.view.borrow().notify_observers(notification);
    }

    // ====== Access to core actors ======

    /// Returns a reference-counted reference to the Model.
    pub fn model(&self) -> Rc<RefCell<Model>> {
        self.model.clone()
    }

    /// Returns a reference-counted reference to the View.
    pub fn view(&self) -> Rc<RefCell<View>> {
        self.view.clone()
    }

    /// Returns a reference-counted reference to the Controller.
    pub fn controller(&self) -> Rc<RefCell<Controller>> {
        self.controller.clone()
    }
}
