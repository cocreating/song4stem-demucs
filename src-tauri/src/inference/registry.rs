use std::collections::HashMap;

use crate::inference::provider::SeparationProvider;
use crate::inference::models::ProviderDescriptor;

pub struct ProviderRegistry {
    providers: HashMap<String, Box<dyn SeparationProvider>>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: HashMap::new(),
        }
    }

    pub fn register(&mut self, provider: Box<dyn SeparationProvider>) {
        let id = provider.descriptor().id;
        self.providers.insert(id, provider);
    }

    pub fn get(&self, id: &str) -> Option<&dyn SeparationProvider> {
        self.providers.get(id).map(|b| b.as_ref())
    }

    pub fn list_descriptors(&self) -> Vec<ProviderDescriptor> {
        let mut list: Vec<_> = self.providers.values().map(|p| p.descriptor()).collect();
        list.sort_by(|a, b| a.display_name.cmp(&b.display_name));
        list
    }
}
