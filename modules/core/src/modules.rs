use serde::Serialize;

/// How a module describes itself to the app: its name, where its React pages live,
/// and the links it adds to the admin menu.
#[derive(Clone, Copy, Debug)]
pub struct Module {
    /// Also the first segment of its Inertia page names, like `licensing/admin/licenses/Index`.
    pub name: &'static str,
    /// The module's page directory, relative to the app root.
    pub pages: &'static str,
    pub admin_menu: &'static [MenuItem],
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct MenuItem {
    pub label: &'static str,
    pub href: &'static str,
}
