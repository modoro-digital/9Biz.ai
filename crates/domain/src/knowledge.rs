//! M07. Money is integer VND. The model cannot choose either price or discount.
use crate::{Fault, Result, care::Reason, identity::Role};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Rule {
    pub sku: String,
    pub min_quantity: u32,
    pub discount_bps: u16,
    pub starts_at: i64,
    pub ends_at: i64,
    pub peer: Option<String>,
}

#[derive(Clone, Default, Debug)]
pub struct History {
    revisions: Vec<Vec<Rule>>,
}

impl History {
    /// Revision 1 is always the undiscounted catalog.
    pub fn revision(&self) -> u32 {
        self.revisions.len() as u32 + 1
    }

    pub fn publish(&mut self, actor: Role, rules: Vec<Rule>) -> Result<u32> {
        if !matches!(actor, Role::Owner | Role::Trainer) {
            return Err(Fault::Forbidden);
        }
        if rules.iter().any(|r| {
            r.min_quantity == 0
                || r.sku.is_empty()
                || r.discount_bps > 10000
                || r.starts_at >= r.ends_at
        }) {
            return Err(Fault::ValidationFailed);
        }
        self.revisions.push(rules);
        Ok(self.revision())
    }

    pub fn restore(&mut self, actor: Role, revision: u32) -> Result<u32> {
        let rules = match revision {
            0 => return Err(Fault::NotFound),
            1 => vec![],
            n => self
                .revisions
                .get(n as usize - 2)
                .cloned()
                .ok_or(Fault::NotFound)?,
        };
        self.publish(actor, rules)
    }

    pub fn quote(
        &self,
        sku: &str,
        unit_vnd: Option<u64>,
        quantity: u32,
        peer: &str,
        now: i64,
    ) -> std::result::Result<u64, Reason> {
        let unit = unit_vnd.filter(|&v| v > 0).ok_or(Reason::MissingPrice)?;
        if quantity == 0 {
            return Err(Reason::Unsupported);
        }
        let mut matches = self.revisions.last().into_iter().flatten().filter(|r| {
            r.sku == sku
                && quantity >= r.min_quantity
                && (r.starts_at..r.ends_at).contains(&now)
                && r.peer.as_deref().is_none_or(|v| v == peer)
        });
        let discount = matches.next().map_or(0, |r| r.discount_bps);
        if matches.next().is_some() {
            return Err(Reason::ConflictingPolicy);
        }
        let total = u128::from(unit) * u128::from(quantity) * u128::from(10000 - discount) / 10000;
        u64::try_from(total).map_err(|_| Reason::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn discount(peer: Option<&str>) -> Rule {
        Rule {
            sku: "GH-01".into(),
            min_quantity: 30,
            discount_bps: 500,
            starts_at: 10,
            ends_at: 20,
            peer: peer.map(Into::into),
        }
    }
    #[test]
    fn effective_window_and_non_stacking() {
        let mut h = History::default();
        assert!(h.publish(Role::Sales, vec![]).is_err());
        h.publish(Role::Trainer, vec![discount(Some("A"))]).unwrap();
        assert_eq!(h.quote("GH-01", Some(400000), 30, "A", 10), Ok(11400000));
        assert_eq!(h.quote("GH-01", Some(400000), 30, "A", 20), Ok(12000000));
        assert_eq!(h.quote("GH-01", Some(400000), 30, "B", 10), Ok(12000000));
        h.publish(Role::Trainer, vec![discount(None), discount(Some("A"))])
            .unwrap();
        assert_eq!(
            h.quote("GH-01", Some(400000), 30, "A", 15),
            Err(Reason::ConflictingPolicy)
        );
        assert_eq!(
            h.quote("GH-01", None, 30, "A", 15),
            Err(Reason::MissingPrice)
        );
    }
}
