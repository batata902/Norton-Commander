use std::collections::HashMap;

pub struct ExecuteContext {
    pub target: &'static str,
    pub meta: HashMap<&'static str, &'static str>
}

