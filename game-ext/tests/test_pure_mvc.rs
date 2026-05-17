use std::cell::RefCell;
use std::rc::Rc;

use game_ext::pure_mvc::*;
use game_ext::Proxy;

// ====== Test helpers ======

// ====== Notification tests ======

#[test]
fn test_notification_creation() {
    let n = Notification::new("TEST");
    assert_eq!(n.name(), "TEST");
    assert!(n.body().is_none());
    assert!(n.kind().is_none());
}

#[test]
fn test_notification_with_body() {
    let n = Notification::with_body("TEST", 42i32);
    assert_eq!(n.name(), "TEST");
    assert_eq!(*n.body_as::<i32>().unwrap(), 42);
}

#[test]
fn test_notification_with_body_and_kind() {
    let n = Notification::with_body_and_kind("TEST", "hello".to_string(), "INFO");
    assert_eq!(n.name(), "TEST");
    assert_eq!(*n.body_as::<String>().unwrap(), "hello");
    assert_eq!(n.kind(), Some("INFO"));
}

// ====== Model/Proxy tests ======

struct UserData {
    score: i32,
}

#[derive(Proxy)]
struct GameProxy {
    data: Option<UserData>,
}

impl GameProxy {
    fn new() -> Self {
        Self {
            data: Some(UserData { score: 0 }),
        }
    }

    fn score(&self) -> i32 {
        self.data.as_ref().map(|d| d.score).unwrap_or(0)
    }

    fn set_score(&mut self, score: i32) {
        if let Some(d) = &mut self.data {
            d.score = score;
        }
    }
}

#[test]
fn test_model_proxy_register_and_retrieve() {
    let mut model = Model::new();
    let proxy = Rc::new(RefCell::new(GameProxy::new()));
    model.register_proxy(proxy);

    assert!(model.has_proxy("GameProxy"));
    assert!(!model.has_proxy("NonExistent"));

    let retrieved = model.retrieve_proxy::<GameProxy>();
    assert!(retrieved.is_some());
}

#[test]
fn test_model_typed_retrieval() {
    let mut model = Model::new();
    let proxy = Rc::new(RefCell::new(GameProxy::new()));
    model.register_proxy(proxy);

    let typed = model.retrieve_proxy::<GameProxy>();
    assert!(typed.is_some());
    assert_eq!(typed.unwrap().borrow().score(), 0);
}

#[test]
fn test_model_proxy_remove() {
    let mut model = Model::new();
    let proxy = Rc::new(RefCell::new(GameProxy::new()));
    model.register_proxy(proxy);

    let removed = model.remove_proxy("GameProxy");
    assert!(removed.is_some());
    assert!(!model.has_proxy("GameProxy"));
}

// ====== View/Mediator tests ======

struct ScoreMediator {
    name: String,
    last_notification: Option<String>,
    handle_count: Rc<RefCell<usize>>,
}

impl ScoreMediator {
    fn new(handle_count: Rc<RefCell<usize>>) -> Self {
        Self {
            name: "ScoreMediator".to_string(),
            last_notification: None,
            handle_count,
        }
    }
}

impl Mediator for ScoreMediator {
    fn mediator_name(&self) -> &str {
        &self.name
    }

    fn list_notification_interests(&self) -> Vec<String> {
        vec!["SCORE_CHANGED".to_string(), "GAME_OVER".to_string()]
    }

    fn handle_notification(&mut self, notification: &Notification) {
        *self.handle_count.borrow_mut() += 1;
        self.last_notification = Some(notification.name().to_string());
    }
}

#[test]
fn test_view_mediator_register_and_notify() {
    let handle_count = Rc::new(RefCell::new(0usize));

    let mut view = View::new();
    let mediator = Rc::new(RefCell::new(ScoreMediator::new(handle_count.clone())));
    view.register_mediator(mediator);

    assert!(view.has_mediator("ScoreMediator"));

    let notification = Notification::new("SCORE_CHANGED");
    view.notify_observers(&notification);

    assert_eq!(*handle_count.borrow(), 1);

    // Uninterested notification should not trigger the mediator
    let notification = Notification::new("UNINTERESTED");
    view.notify_observers(&notification);
    assert_eq!(*handle_count.borrow(), 1);
}

#[test]
fn test_view_mediator_remove() {
    let handle_count = Rc::new(RefCell::new(0usize));

    let mut view = View::new();
    let mediator = Rc::new(RefCell::new(ScoreMediator::new(handle_count.clone())));
    view.register_mediator(mediator);

    let removed = view.remove_mediator("ScoreMediator");
    assert!(removed.is_some());
    assert!(!view.has_mediator("ScoreMediator"));
}

// ====== Controller/Command tests ======

struct TestCommand {
    exec_count: Rc<RefCell<usize>>,
}

impl TestCommand {
    fn new(exec_count: Rc<RefCell<usize>>) -> Self {
        Self { exec_count }
    }
}

impl Command for TestCommand {
    fn execute(&mut self, _notification: &Notification) {
        *self.exec_count.borrow_mut() += 1;
    }
}

/// A command that sends another notification when executed.
struct ChainCommand {
    exec_count: Rc<RefCell<usize>>,
}

impl ChainCommand {
    fn new(exec_count: Rc<RefCell<usize>>) -> Self {
        Self { exec_count }
    }
}

impl Command for ChainCommand {
    fn execute(&mut self, _notification: &Notification) {
        *self.exec_count.borrow_mut() += 1;
        Facade::instance().send_notification("CHAINED");
    }
}

#[test]
fn test_controller_register_and_execute() {
    let exec_count = Rc::new(RefCell::new(0usize));

    let mut controller = Controller::new();
    let ec = exec_count.clone();
    controller.register_command("START", move || Box::new(TestCommand::new(ec.clone())));

    assert!(controller.has_command("START"));

    let notification = Notification::new("START");
    controller.execute_command(&notification);

    assert_eq!(*exec_count.borrow(), 1);
}

#[test]
fn test_controller_remove_command() {
    let exec_count = Rc::new(RefCell::new(0usize));

    let mut controller = Controller::new();
    let ec = exec_count.clone();
    controller.register_command("START", move || Box::new(TestCommand::new(ec.clone())));

    controller.remove_command("START");
    assert!(!controller.has_command("START"));
}

// ====== Facade integration tests ======

#[test]
fn test_facade_full_workflow() {
    Facade::reset();
    let command_exec = Rc::new(RefCell::new(0usize));
    let mediator_handle = Rc::new(RefCell::new(0usize));

    let facade = Facade::instance();

    // Register command
    let ce = command_exec.clone();
    facade.register_command("STARTUP", move || Box::new(TestCommand::new(ce.clone())));

    // Register proxy (typed)
    let proxy = Rc::new(RefCell::new(GameProxy::new()));
    facade.register_proxy(proxy);

    // Register mediator
    let mediator = Rc::new(RefCell::new(ScoreMediator::new(mediator_handle.clone())));
    facade.register_mediator(mediator);

    // Send notification that triggers command only
    facade.send_notification("STARTUP");
    assert_eq!(*command_exec.borrow(), 1);

    // Send notification that triggers mediator
    facade.send_notification("SCORE_CHANGED");
    assert_eq!(*mediator_handle.borrow(), 1);

    // Verify proxy retrieval
    let proxy = facade.retrieve_proxy::<GameProxy>();
    assert!(proxy.is_some());
    proxy.unwrap().borrow_mut().set_score(100);
    let proxy = facade.retrieve_proxy::<GameProxy>();
    assert_eq!(proxy.unwrap().borrow().score(), 100);

    // Remove mediator
    facade.remove_mediator("ScoreMediator");
    assert!(!facade.has_mediator("ScoreMediator"));

    // Send notification again - mediator should NOT be triggered
    facade.send_notification("SCORE_CHANGED");
    assert_eq!(*mediator_handle.borrow(), 1);
}

// ====== SimpleCommand / MacroCommand tests ======

#[test]
fn test_simple_command() {
    let mut cmd = SimpleCommand::new();
    let notification = Notification::new("TEST");
    cmd.execute(&notification);
    assert!(cmd.notification().is_some());
    assert_eq!(cmd.notification().unwrap().name(), "TEST");
}

#[test]
fn test_macro_command() {
    let sub1_count = Rc::new(RefCell::new(0usize));
    let sub2_count = Rc::new(RefCell::new(0usize));

    struct Sub1 { count: Rc<RefCell<usize>> }
    impl Command for Sub1 {
        fn execute(&mut self, _: &Notification) {
            *self.count.borrow_mut() += 1;
        }
    }

    struct Sub2 { count: Rc<RefCell<usize>> }
    impl Command for Sub2 {
        fn execute(&mut self, _: &Notification) {
            *self.count.borrow_mut() += 1;
        }
    }

    struct MyMacro {
        sub1_count: Rc<RefCell<usize>>,
        sub2_count: Rc<RefCell<usize>>,
    }
    impl MyMacro {
        fn new(sub1: Rc<RefCell<usize>>, sub2: Rc<RefCell<usize>>) -> Self {
            Self { sub1_count: sub1, sub2_count: sub2 }
        }
    }
    impl Command for MyMacro {
        fn execute(&mut self, notification: &Notification) {
            let mut macro_cmd = MacroCommand::new();
            let s1 = self.sub1_count.clone();
            let s2 = self.sub2_count.clone();
            macro_cmd.add_sub_command(Sub1 { count: s1 });
            macro_cmd.add_sub_command(Sub2 { count: s2 });
            macro_cmd.execute(notification);
        }
    }

    let mut cmd = MyMacro::new(sub1_count.clone(), sub2_count.clone());
    cmd.execute(&Notification::new("MACRO_TEST"));

    assert_eq!(*sub1_count.borrow(), 1);
    assert_eq!(*sub2_count.borrow(), 1);
}

// ====== ProxyBase test ======

#[test]
fn test_proxy_base() {
    let mut proxy: ProxyBase<String> = ProxyBase::new("TestProxy");
    assert_eq!(proxy.name(), "TestProxy");
    assert!(proxy.data().is_none());

    proxy.set_data("hello".to_string());
    assert_eq!(proxy.data(), Some(&"hello".to_string()));

    *proxy.data_mut().unwrap() = "world".to_string();
    assert_eq!(proxy.data(), Some(&"world".to_string()));
}

// ====== Observer test ======

#[test]
fn test_observer() {
    let observer_called = Rc::new(RefCell::new(0usize));

    let called = observer_called.clone();
    let observer = Observer::new(
        move |_: &Notification| {
            *called.borrow_mut() += 1;
        },
        "TestContext",
    );

    assert_eq!(observer.context(), "TestContext");

    let notification = Notification::new("TEST");
    observer.notify_observer(&notification);
    assert_eq!(*observer_called.borrow(), 1);
}

// ====== Notification display test ======

#[test]
fn test_notification_display() {
    let n = Notification::new("TEST");
    assert_eq!(format!("{}", n), "Notification[name=TEST]");

    let n = Notification::with_body_and_kind("TEST", 42i32, "INFO");
    assert_eq!(format!("{}", n), "Notification[name=TEST, kind=INFO]");
}

// ====== Notifier chaining tests (via Facade singleton) ======

/// A mediator that sends a notification when it receives one.
struct ChainedMediator {
    name: String,
    handle_count: Rc<RefCell<usize>>,
}

impl ChainedMediator {
    fn new(handle_count: Rc<RefCell<usize>>) -> Self {
        Self {
            name: "ChainedMediator".to_string(),
            handle_count,
        }
    }
}

impl Mediator for ChainedMediator {
    fn mediator_name(&self) -> &str {
        &self.name
    }

    fn list_notification_interests(&self) -> Vec<String> {
        vec!["TRIGGER_CHAIN".to_string()]
    }

    fn handle_notification(&mut self, _notification: &Notification) {
        *self.handle_count.borrow_mut() += 1;
        // Mediator sends a notification that triggers a Command
        Facade::instance().send_notification("DO_WORK");
    }
}

/// A mediator that listens for chained notifications.
struct ResultMediator {
    name: String,
    chained_count: Rc<RefCell<usize>>,
}

impl ResultMediator {
    fn new(chained_count: Rc<RefCell<usize>>) -> Self {
        Self {
            name: "ResultMediator".to_string(),
            chained_count,
        }
    }
}

impl Mediator for ResultMediator {
    fn mediator_name(&self) -> &str {
        &self.name
    }

    fn list_notification_interests(&self) -> Vec<String> {
        vec!["CHAINED".to_string()]
    }

    fn handle_notification(&mut self, _notification: &Notification) {
        *self.chained_count.borrow_mut() += 1;
    }
}

#[test]
fn test_mediator_sends_notification_via_facade() {
    Facade::reset();
    let command_exec = Rc::new(RefCell::new(0usize));
    let mediator_handle = Rc::new(RefCell::new(0usize));

    let facade = Facade::instance();

    // Register a command that the mediator will trigger
    let ce = command_exec.clone();
    facade.register_command("DO_WORK", move || Box::new(TestCommand::new(ce.clone())));

    // Register the chained mediator (sends DO_WORK when it receives TRIGGER_CHAIN)
    let mediator = Rc::new(RefCell::new(ChainedMediator::new(mediator_handle.clone())));
    facade.register_mediator(mediator);

    // Send the trigger notification
    facade.send_notification("TRIGGER_CHAIN");

    // The mediator should have handled TRIGGER_CHAIN
    assert_eq!(*mediator_handle.borrow(), 1);
    // The command should have been executed (triggered by mediator's Facade::instance().send_notification)
    assert_eq!(*command_exec.borrow(), 1);
}

#[test]
fn test_command_sends_notification_via_facade() {
    Facade::reset();
    let command_exec = Rc::new(RefCell::new(0usize));
    let chained_count = Rc::new(RefCell::new(0usize));

    let facade = Facade::instance();

    // Register ChainCommand that sends "CHAINED" notification
    let ce = command_exec.clone();
    facade.register_command("START", move || Box::new(ChainCommand::new(ce.clone())));

    // Register ResultMediator that listens for "CHAINED"
    let mediator = Rc::new(RefCell::new(ResultMediator::new(chained_count.clone())));
    facade.register_mediator(mediator);

    // Send START
    facade.send_notification("START");

    // Command should have executed
    assert_eq!(*command_exec.borrow(), 1);
    // The chained notification should have been received by ResultMediator
    assert_eq!(*chained_count.borrow(), 1);
}

#[test]
fn test_facade_send_notification_with_body() {
    Facade::reset();
    let received_score = Rc::new(RefCell::new(0i32));

    struct ScoreCheckMediator {
        name: String,
        received_score: Rc<RefCell<i32>>,
    }

    impl Mediator for ScoreCheckMediator {
        fn mediator_name(&self) -> &str {
            &self.name
        }

        fn list_notification_interests(&self) -> Vec<String> {
            vec!["SCORE_UPDATE".to_string()]
        }

        fn handle_notification(&mut self, notification: &Notification) {
            if let Some(score) = notification.body_as::<i32>() {
                *self.received_score.borrow_mut() = *Rc::as_ref(&score);
            }
        }
    }

    let facade = Facade::instance();

    let mediator = Rc::new(RefCell::new(ScoreCheckMediator {
        name: "ScoreCheckMediator".to_string(),
        received_score: received_score.clone(),
    }));
    facade.register_mediator(mediator);

    // Use facade to send notification with body
    facade.send_notification_with_body("SCORE_UPDATE", 42i32);

    assert_eq!(*received_score.borrow(), 42);
}

// ====== on_register test (via Facade singleton) ======

/// A mediator that sends a notification immediately upon registration.
struct InitMediator {
    name: String,
    initialized: Rc<RefCell<bool>>,
}

impl InitMediator {
    fn new(initialized: Rc<RefCell<bool>>) -> Self {
        Self {
            name: "InitMediator".to_string(),
            initialized,
        }
    }
}

impl Mediator for InitMediator {
    fn mediator_name(&self) -> &str {
        &self.name
    }

    fn list_notification_interests(&self) -> Vec<String> {
        vec!["INIT_COMPLETE".to_string()]
    }

    fn handle_notification(&mut self, _notification: &Notification) {
        // React to the init complete notification
    }

    fn on_register(&mut self) {
        // Send a notification upon registration via Facade singleton
        Facade::instance().send_notification("INIT_REQUEST");
        *self.initialized.borrow_mut() = true;
    }
}

#[test]
fn test_mediator_on_register_sends_notification() {
    Facade::reset();
    let command_exec = Rc::new(RefCell::new(0usize));
    let initialized = Rc::new(RefCell::new(false));

    let facade = Facade::instance();

    // Register a command that should be triggered by the mediator's on_register
    let ce = command_exec.clone();
    facade.register_command("INIT_REQUEST", move || Box::new(TestCommand::new(ce.clone())));

    // Register the mediator - on_register should fire INIT_REQUEST
    let mediator = Rc::new(RefCell::new(InitMediator::new(initialized.clone())));
    facade.register_mediator(mediator);

    // The mediator should be marked as initialized
    assert!(*initialized.borrow());
    // The command should have been triggered by the on_register notification
    assert_eq!(*command_exec.borrow(), 1);
}

/// A mediator that listens for the notification sent by another mediator's on_register.
struct LateInitMediator {
    name: String,
    init_received: Rc<RefCell<bool>>,
}

impl LateInitMediator {
    fn new(init_received: Rc<RefCell<bool>>) -> Self {
        Self {
            name: "LateInitMediator".to_string(),
            init_received,
        }
    }
}

impl Mediator for LateInitMediator {
    fn mediator_name(&self) -> &str {
        &self.name
    }

    fn list_notification_interests(&self) -> Vec<String> {
        vec!["INIT_REQUEST".to_string()]
    }

    fn handle_notification(&mut self, _notification: &Notification) {
        *self.init_received.borrow_mut() = true;
    }
}

#[test]
fn test_mediator_on_register_notifies_other_mediator() {
    Facade::reset();
    let init_received = Rc::new(RefCell::new(false));
    let initialized = Rc::new(RefCell::new(false));

    let facade = Facade::instance();

    // Register LateInitMediator first (it listens for INIT_REQUEST)
    let listener = Rc::new(RefCell::new(LateInitMediator::new(init_received.clone())));
    facade.register_mediator(listener);

    // Register InitMediator - its on_register sends INIT_REQUEST
    let initiator = Rc::new(RefCell::new(InitMediator::new(initialized.clone())));
    facade.register_mediator(initiator);

    // LateInitMediator should have received the INIT_REQUEST notification
    // sent by InitMediator's on_register
    assert!(*init_received.borrow());
    assert!(*initialized.borrow());
}
