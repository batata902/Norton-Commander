#[macro_export]
macro_rules! register {
    ($module: ident, $name: expr) => {
        inventory::submit! {
            ModuleRegistry {
                name: $name,
                create: $module::new
            }
        }
    };
}