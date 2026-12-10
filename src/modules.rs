use melon_core::modules::{MenuItem, Module};

/// The modules compiled into this build. Each one is behind a Cargo feature of the app.
pub fn enabled() -> Vec<Module> {
    vec![
        #[cfg(feature = "licensing")]
        melon_licensing::MODULE,
    ]
}

pub fn admin_menu() -> Vec<MenuItem> {
    enabled()
        .iter()
        .flat_map(|module| module.admin_menu.iter().copied())
        .collect()
}
