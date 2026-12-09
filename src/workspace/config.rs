use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct WorkspaceToml {
    pub workspace: WorkspaceMeta,
    pub components: HashMap<String, ComponentMeta>,
}

#[derive(Debug, Deserialize)]
pub struct WorkspaceMeta {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Deserialize)]
pub struct ComponentMeta {
    pub path: String,
}
