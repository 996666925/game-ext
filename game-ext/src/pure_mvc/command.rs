use std::any::Any;
use std::collections::HashMap;

use super::notification::Notification;

/// The Command trait defines the interface for executable commands
/// in the PureMVC framework.
///
/// Commands are stateless operations that are executed in response to
/// notifications. They encapsulate application logic and can interact
/// with Proxies and Mediators through the Facade.
///
/// To send notifications from a Command, use `Facade::instance().send_notification()`.
pub trait Command: Any {
    /// Executes the command with the given notification.
    ///
    /// Use `Facade::instance().send_notification(...)` to send notifications
    /// from within this method.
    fn execute(&mut self, notification: &Notification);
}

/// A simple command that can be extended by implementing the `execute` method.
///
/// SimpleCommands are created fresh each time their associated notification
/// is sent.
pub struct SimpleCommand {
    notification: Option<Notification>,
}

impl SimpleCommand {
    /// Creates a new SimpleCommand.
    pub fn new() -> Self {
        Self { notification: None }
    }

    /// Returns the notification that triggered this command.
    pub fn notification(&self) -> Option<&Notification> {
        self.notification.as_ref()
    }
}

impl Default for SimpleCommand {
    fn default() -> Self {
        Self::new()
    }
}

impl Command for SimpleCommand {
    fn execute(&mut self, notification: &Notification) {
        self.notification = Some(notification.clone());
    }
}

/// A macro command that executes a sequence of sub-commands.
///
/// Sub-commands are executed in the order they were added.
/// Override `initialize_macro_command` to add sub-commands.
pub struct MacroCommand {
    sub_commands: Vec<Box<dyn Command>>,
    notification: Option<Notification>,
}

impl MacroCommand {
    /// Creates a new MacroCommand.
    pub fn new() -> Self {
        let mut cmd = Self {
            sub_commands: Vec::new(),
            notification: None,
        };
        cmd.initialize_macro_command();
        cmd
    }

    /// Override this method to add sub-commands.
    fn initialize_macro_command(&mut self) {}

    /// Adds a sub-command to the macro command.
    pub fn add_sub_command(&mut self, command: impl Command + 'static) {
        self.sub_commands.push(Box::new(command));
    }

    /// Returns the notification that triggered this command.
    pub fn notification(&self) -> Option<&Notification> {
        self.notification.as_ref()
    }
}

impl Default for MacroCommand {
    fn default() -> Self {
        Self::new()
    }
}

impl Command for MacroCommand {
    fn execute(&mut self, notification: &Notification) {
        self.notification = Some(notification.clone());
        for command in &mut self.sub_commands {
            command.execute(notification);
        }
    }
}

/// The Controller maintains a mapping of notification names to
/// Command factories. When a notification is sent, the Controller
/// creates a new Command instance and executes it.
pub struct Controller {
    command_map: HashMap<String, Box<dyn Fn() -> Box<dyn Command>>>,
}

impl Controller {
    /// Creates a new empty Controller.
    pub fn new() -> Self {
        Self {
            command_map: HashMap::new(),
        }
    }

    /// Registers a command factory for the given notification name.
    ///
    /// When a notification with this name is sent, the factory will be
    /// called to create a new Command instance, which will then be executed.
    pub fn register_command<F>(&mut self, notification_name: impl Into<String>, factory: F)
    where
        F: Fn() -> Box<dyn Command> + 'static,
    {
        self.command_map
            .insert(notification_name.into(), Box::new(factory));
    }

    /// Checks if a command is registered for the given notification name.
    pub fn has_command(&self, notification_name: &str) -> bool {
        self.command_map.contains_key(notification_name)
    }

    /// Removes the command mapping for the given notification name.
    pub fn remove_command(&mut self, notification_name: &str) {
        self.command_map.remove(notification_name);
    }

    /// Executes the command for the given notification, if one is registered.
    pub fn execute_command(&self, notification: &Notification) {
        if let Some(factory) = self.command_map.get(notification.name()) {
            let mut command = factory();
            command.execute(notification);
        }
    }
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}
