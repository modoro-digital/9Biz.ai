//! Deterministic local model adapter. It turns a test sentence into a typed
//! intent; it never selects a recipient, price, discount or tool. Real model
//! adapters return the same `Intent` and stay behind the port.
use ninebiz_domain::{Fault, Result, agent::Intent};
use ninebiz_ports::integrations::Model;

#[derive(Debug, Clone)]
pub struct FakeModel {
    id: String,
}

impl Default for FakeModel {
    fn default() -> Self {
        Self {
            id: "fake-model-v1".into(),
        }
    }
}

fn clean(token: &str) -> &str {
    token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '%')
}

fn extract_sku(text: &str) -> Option<String> {
    text.split_whitespace().map(clean).find_map(|token| {
        let (left, right) = token.split_once('-')?;
        let valid = left.len() >= 2
            && left.len() <= 12
            && left.bytes().all(|b| b.is_ascii_alphabetic())
            && !right.is_empty()
            && right.bytes().all(|b| b.is_ascii_digit());
        valid.then(|| token.to_ascii_uppercase())
    })
}

fn number_before_percent(text: &str) -> Option<u16> {
    let mut digits = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() {
            if ch == '%'
                && let Ok(value) = digits.parse::<u16>()
            {
                return Some(value);
            }
            digits.clear();
        } else {
            digits.clear();
        }
    }
    None
}

fn extract_quantity(text: &str) -> Option<u32> {
    let tokens: Vec<String> = text
        .split_whitespace()
        .map(|t| clean(t).to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    let units = [
        "chiếc", "chiec", "cai", "cái", "hộp", "hop", "sản", "phẩm", "pham", "san", "unit",
        "units", "pcs", "piece", "pieces",
    ];
    for (index, token) in tokens.iter().enumerate() {
        let Ok(value) = token.parse::<u32>() else {
            continue;
        };
        if value == 0 || value > 10_000 {
            continue;
        }
        let next = tokens.get(index + 1).map(String::as_str).unwrap_or("");
        let previous = index
            .checked_sub(1)
            .map(|i| tokens[i].as_str())
            .unwrap_or("");
        let before = text.contains(&format!("{token}%")) || text.contains(&format!("{token} %"));
        if before {
            continue;
        }
        if units.contains(&next) || units.contains(&previous) {
            return Some(value);
        }
    }
    None
}

impl FakeModel {
    pub fn new(id: &str) -> Result<Self> {
        if id.is_empty() || id.len() > 80 {
            return Err(Fault::ValidationFailed);
        }
        Ok(Self { id: id.into() })
    }
}

impl Model for FakeModel {
    fn id(&self) -> &str {
        &self.id
    }

    fn infer(&self, text: &str) -> Result<Intent> {
        if text.contains("[model-down]") {
            return Err(Fault::Unavailable);
        }
        let lower = text.to_lowercase();
        if [
            "gặp người",
            "gap nguoi",
            "nhân viên",
            "nhan vien",
            "khiếu nại",
            "khieu nai",
            "human",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
        {
            return Ok(Intent::AskHuman);
        }
        let Some(sku) = extract_sku(text) else {
            return Ok(Intent::Unknown);
        };
        let quantity = extract_quantity(text).unwrap_or(1);
        if let Some(percent) = number_before_percent(text) {
            if percent > 100 {
                return Ok(Intent::Unknown);
            }
            return Ok(Intent::Discount {
                sku,
                quantity,
                percent,
            });
        }
        if [
            "giá",
            "gia",
            "báo giá",
            "bao gia",
            "quote",
            "price",
            "bao nhiêu",
            "bao nhieu",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
        {
            return Ok(Intent::Quote { sku, quantity });
        }
        Ok(Intent::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quote_and_discount_but_not_prices() {
        let model = FakeModel::default();
        assert_eq!(
            model.infer("Báo giá GH-01 30 chiếc").unwrap(),
            Intent::Quote {
                sku: "GH-01".into(),
                quantity: 30
            }
        );
        assert_eq!(
            model.infer("Cho tôi giảm 12% GH-01 30 cái").unwrap(),
            Intent::Discount {
                sku: "GH-01".into(),
                quantity: 30,
                percent: 12
            }
        );
        assert_eq!(
            model.infer("Tôi muốn gặp nhân viên").unwrap(),
            Intent::AskHuman
        );
        assert_eq!(model.infer("hello").unwrap(), Intent::Unknown);
    }

    #[test]
    fn outage_is_a_port_error_not_an_authorization() {
        let model = FakeModel::default();
        assert_eq!(
            model.infer("[model-down] GH-01").unwrap_err(),
            Fault::Unavailable
        );
        assert!(FakeModel::new("").is_err());
    }
}
