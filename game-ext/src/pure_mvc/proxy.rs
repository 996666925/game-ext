use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The Proxy trait defines the interface for data objects in the PureMVC framework.
///
/// Proxies manage data objects and provide access to them. They can also
/// send notifications when their data changes.
///
/// The required `name()` associated function returns the proxy's name as a
/// static string. This enables `retrieve_proxy::<T>()` to work without
/// passing a name argument. The `proxy_name(&self)` method has a default
/// implementation that delegates to `name()`.
///
/// # Example
///
/// ```ignore
/// struct GameProxy { /* ... */ }
///
/// impl Proxy for GameProxy {
///     fn name() -> &'static str { "GameProxy" }
/// }
///
/// // No need to pass the name string — it comes from the type
/// let proxy = facade.retrieve_proxy::<GameProxy>().unwrap();
/// ```
pub trait Proxy: Any {
    /// Returns the name of the proxy as a static string.
    ///
    /// This associated function allows looking up a proxy by type alone,
    /// e.g. `facade.retrieve_proxy::<GameProxy>()`.
    fn name() -> &'static str where Self: Sized;

    /// Returns the name of the proxy from an instance.
    ///
    /// Implementations should return the same value as `Self::name()`.
    /// This method is kept object-safe so that `dyn Proxy` can be used.
    fn proxy_name(&self) -> &str;

    /// Called when the proxy is registered with the Model.
    fn on_register(&mut self) {}

    /// Called when the proxy is removed from the Model.
    fn on_remove(&mut self) {}
}

/// A simple default Proxy implementation that holds a single data value.
///
/// **Note:** `ProxyBase` does **not** implement the `Proxy` trait because
/// its name is dynamic (a `String`), which is incompatible with the
/// `fn name() -> &'static str` requirement. Use `ProxyBase` as a
/// composition helper inside your own Proxy types:
///
/// ```ignore
/// struct GameProxy {
///     inner: ProxyBase<UserData>,
/// }
/// impl Proxy for GameProxy {
///     fn name() -> &'static str { "GameProxy" }
/// }
/// ```
pub struct ProxyBase<T: Any> {
    name: String,
    data: Option<T>,
}

impl<T: Any> ProxyBase<T> {
    /// Creates a new ProxyBase with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data: None,
        }
    }

    /// Creates a new ProxyBase with the given name and data.
    pub fn with_data(name: impl Into<String>, data: T) -> Self {
        Self {
            name: name.into(),
            data: Some(data),
        }
    }

    /// Returns the name of this proxy.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns a reference to the data, if any.
    pub fn data(&self) -> Option<&T> {
        self.data.as_ref()
    }

    /// Returns a mutable reference to the data, if any.
    pub fn data_mut(&mut self) -> Option<&mut T> {
        self.data.as_mut()
    }

    /// Sets the data.
    pub fn set_data(&mut self, data: T) {
        self.data = Some(data);
    }
}

/// The Model stores named references to Proxies and provides methods
/// to register, retrieve, and remove them.
pub struct Model {
    proxy_map: HashMap<String, Rc<RefCell<dyn Proxy>>>,
    /// Stores typed `Rc<RefCell<T>>` as `Rc<dyn Any>` for typed retrieval.
    typed_map: HashMap<String, Rc<dyn Any>>,
}

impl Model {
    /// Creates a new empty Model.
    pub fn new() -> Self {
        Self {
            proxy_map: HashMap::new(),
            typed_map: HashMap::new(),
        }
    }

    /// Registers a proxy with the model (typed, supports `retrieve_proxy`).
    ///
    /// If a proxy with the same name already exists, it is replaced
    /// and the old proxy's `on_remove` is called.
    pub fn register_proxy<T: Proxy + 'static>(&mut self, proxy: Rc<RefCell<T>>) {
        let name = T::name().to_string();
        if let Some(old) = self.proxy_map.remove(&name) {
            old.borrow_mut().on_remove();
        }
        self.typed_map.insert(name.clone(), proxy.clone());
        self.proxy_map.insert(name.clone(), proxy as Rc<RefCell<dyn Proxy>>);
        self.proxy_map.get(&name).unwrap().borrow_mut().on_register();
    }

    /// Registers a dynamically-typed proxy (does not support typed retrieval).
    ///
    /// Use this when you only have `Rc<RefCell<dyn Proxy>>` and don't need typed retrieval.
    pub fn register_proxy_dyn(&mut self, proxy: Rc<RefCell<dyn Proxy>>) {
        let name = proxy.borrow().proxy_name().to_string();
        if let Some(old) = self.proxy_map.remove(&name) {
            old.borrow_mut().on_remove();
        }
        self.typed_map.remove(&name);
        self.proxy_map.insert(name.clone(), proxy);
        self.proxy_map.get(&name).unwrap().borrow_mut().on_register();
    }

    /// Retrieves a proxy by type.
    ///
    /// The proxy name is obtained from `T::name()`, so no name string
    /// is needed. This only works for proxies registered via
    /// `register_proxy` (typed registration).
    ///
    /// # Example
    ///
    /// ```ignore
    /// let proxy = model.retrieve_proxy::<GameProxy>().unwrap();
    /// ```
    pub fn retrieve_proxy<T: Proxy + 'static>(&self) -> Option<Rc<RefCell<T>>> {
        self.typed_map.get(T::name()).and_then(|any| {
            any.clone().downcast::<RefCell<T>>().ok()
        })
    }

    /// Retrieves a proxy by name without type information.
    ///
    /// Returns the proxy as `Rc<RefCell<dyn Proxy>>`. Use this when you don't
    /// know the concrete type at compile time, or when the proxy was registered
    /// via `register_proxy_dyn`.
    pub fn retrieve_proxy_dyn(&self, proxy_name: &str) -> Option<Rc<RefCell<dyn Proxy>>> {
        self.proxy_map.get(proxy_name).cloned()
    }

    /// Checks if a proxy with the given name is registered.
    pub fn has_proxy(&self, proxy_name: &str) -> bool {
        self.proxy_map.contains_key(proxy_name)
    }

    /// Removes a proxy from the model by name.
    ///
    /// Returns the removed proxy, if any.
    pub fn remove_proxy(&mut self, proxy_name: &str) -> Option<Rc<RefCell<dyn Proxy>>> {
        self.typed_map.remove(proxy_name);
        let proxy = self.proxy_map.remove(proxy_name);
        if let Some(p) = &proxy {
            p.borrow_mut().on_remove();
        }
        proxy
    }

    /// Returns the names of all registered proxies.
    pub fn list_proxies(&self) -> Vec<String> {
        self.proxy_map.keys().cloned().collect()
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}
