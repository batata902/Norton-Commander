use crate::core::traits::Module;

pub struct ModuleRegistry {
    pub name: &'static str,
    pub create: fn() -> Box<dyn Module>
}

inventory::collect!(
    ModuleRegistry
);