//! PureMVC framework implementation in Rust.
//!
//! PureMVC is a lightweight framework for creating applications based on the
//! Classic Model-View-Controller design pattern. This implementation follows
//! the standard PureMVC patterns with Rust-idiomatic adaptations.
//!
//! # Core Actors
//!
//! - **Model**: Manages [`Proxy`] objects (data access)
//! - **View**: Manages [`Mediator`] objects (view logic) and [`Observer`] mappings
//! - **Controller**: Manages [`Command`] mappings (application logic)
//! - **Facade**: Thread-local singleton; unified interface to Model, View, and Controller
//!
//! # Notification Flow
//!
//! When a notification is sent (via `Facade::instance().send_notification(...)`):
//! 1. The Controller checks if a Command is registered for that notification name
//! 2. If so, it creates and executes the Command
//! 3. The View then notifies all Mediators that expressed interest in that notification
//! 4. Mediators receive the notification and can send further notifications through the Facade
//!
//! # Quick Start
//!
//! ```ignore
//! use std::cell::RefCell;
//! use std::rc::Rc;
//! use game_ext::pure_mvc::*;
//!
//! // Define your proxy
//! struct MyProxy { /* ... */ }
//! impl Proxy for MyProxy {
//!     fn name() -> &'static str { "MyProxy" }
//! }
//!
//! // Get the singleton Facade
//! let facade = Facade::instance();
//!
//! // Register a command
//! facade.register_command("STARTUP", || Box::new(MyCommand::new()));
//!
//! // Register a proxy
//! let proxy = Rc::new(RefCell::new(MyProxy::new()));
//! facade.register_proxy(proxy);
//!
//! // Retrieve by type — no name string needed!
//! let proxy = facade.retrieve_proxy::<MyProxy>().unwrap();
//!
//! // Register a mediator
//! let mediator = Rc::new(RefCell::new(MyMediator::new()));
//! facade.register_mediator(mediator);
//!
//! // Send a notification
//! facade.send_notification("STARTUP");
//!
//! // From inside any Mediator or Command:
//! fn handle_notification(&mut self, notification: &Notification) {
//!     Facade::instance().send_notification("ANOTHER_EVENT");
//! }
//! ```

mod notification;
mod observer;
mod proxy;
mod mediator;
mod command;
mod facade;

pub use notification::Notification;
pub use observer::Observer;
pub use proxy::{Proxy, ProxyBase, Model};
pub use mediator::{Mediator, View};
pub use command::{Command, SimpleCommand, MacroCommand, Controller};
pub use facade::Facade;
