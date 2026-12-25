//! Fixed, compiled-in plugin manifests. There is no directory scan, dynamic
//! library loader, shell command or credential field in a manifest.
use crate::security::random_id;
use ninebiz_domain::{
    Fault, Result,
    agent::Agent,
    tools::{self, PluginKind, PluginSpec},
};
use std::collections::{BTreeMap, BTreeSet};

const BUILTIN: [&str; 3] = [
    include_str!("../../../plugins/fake-model.json"),
    include_str!("../../../plugins/fake-channel.json"),
    include_str!("../../../plugins/catalog-mcp.json"),
];

fn valid_capability(value: &str) -> bool {
    value.len() <= 80
        && value.split('.').count() >= 2
        && value.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 40
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        })
}

/// Installed plugins belong to one workspace. Installation is explicit and
/// never inferred from an agent package or model output.
#[derive(Clone, Debug)]
pub struct PluginRegistry {
    plugins: BTreeMap<String, PluginSpec>,
}

impl PluginRegistry {
    pub fn builtin() -> Result<Self> {
        let mut registry = Self {
            plugins: BTreeMap::new(),
        };
        for raw in BUILTIN {
            let spec: PluginSpec = serde_json::from_str(raw).map_err(|_| Fault::Unavailable)?;
            registry.register(spec)?;
        }
        Ok(registry)
    }

    pub fn register(&mut self, spec: PluginSpec) -> Result<()> {
        if !ninebiz_domain::valid_id(&spec.id)
            || spec.revision == 0
            || spec.capabilities.is_empty()
            || spec.capabilities.iter().any(|c| !valid_capability(c))
        {
            return Err(Fault::ValidationFailed);
        }
        if self.plugins.contains_key(&spec.id) {
            return Err(Fault::Conflict);
        }
        self.plugins.insert(spec.id.clone(), spec);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&PluginSpec> {
        self.plugins.get(id).ok_or(Fault::NotFound)
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.plugins.keys().map(String::as_str)
    }

    pub fn capabilities(&self, kind: PluginKind) -> BTreeSet<String> {
        self.plugins
            .values()
            .filter(|p| p.kind == kind)
            .flat_map(|p| p.capabilities.clone())
            .collect()
    }

    /// Domain policy remains the authority. The registry only resolves the
    /// installed manifest and delegates the intersection check.
    pub fn authorize(&self, agent: &Agent, plugin_id: &str, capability: &str) -> Result<()> {
        let plugin = self.get(plugin_id)?;
        tools::authorize(agent, plugin, capability)
    }

    /// A new workspace asks for a fresh installation token only when a human
    /// installs a plugin. It is not derived from the manifest content.
    pub fn installation_nonce() -> Result<String> {
        random_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ninebiz_domain::agent::AgentSpec;

    fn agent_with(grants: BTreeSet<String>) -> Agent {
        Agent {
            spec: AgentSpec {
                id: "sales".into(),
                revision: 1,
                title: "Sales".into(),
                role: "sales".into(),
                skills: vec![],
                knowledge: vec![],
                model: "fake-model-v1".into(),
                tools: BTreeSet::from(["catalog.read".to_string(), "channel.send".to_string()]),
                requires_approval: BTreeSet::from(["channel.send.discount_over_limit".to_string()]),
            },
            enabled: true,
            grants,
            budget_units: 100,
            policy_revision: 1,
        }
    }

    #[test]
    fn builtin_manifest_and_grant_intersection() {
        let registry = PluginRegistry::builtin().unwrap();
        assert_eq!(
            registry.get("catalog-mcp-v1").unwrap().kind,
            PluginKind::Mcp
        );
        let allowed = agent_with(BTreeSet::from(["catalog.read".to_string()]));
        registry
            .authorize(&allowed, "catalog-mcp-v1", "catalog.read")
            .unwrap();
        assert_eq!(
            registry.authorize(&allowed, "catalog-mcp-v1", "catalog.write"),
            Err(Fault::Forbidden)
        );
        assert_eq!(
            registry.authorize(&allowed, "fake-channel-v1", "channel.send"),
            Err(Fault::Forbidden)
        );
        let mut denied = agent_with(BTreeSet::new());
        denied.enabled = false;
        assert_eq!(
            registry.authorize(&denied, "catalog-mcp-v1", "catalog.read"),
            Err(Fault::Forbidden)
        );
    }

    #[test]
    fn duplicate_or_unknown_manifest_fields_are_rejected() {
        let mut registry = PluginRegistry::builtin().unwrap();
        let duplicate: PluginSpec = serde_json::from_str(
            r#"{"id":"catalog-mcp-v1","kind":"mcp","revision":1,"capabilities":["catalog.read"]}"#,
        )
        .unwrap();
        assert_eq!(registry.register(duplicate), Err(Fault::Conflict));
        let extra = serde_json::from_str::<PluginSpec>(
            r#"{"id":"x","kind":"mcp","revision":1,"capabilities":["catalog.read"],"command":"rm"}"#,
        );
        assert!(extra.is_err());
    }
}
