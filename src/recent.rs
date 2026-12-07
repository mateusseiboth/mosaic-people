//! "recentes": os contatos abertos ou editados por último, mais novo primeiro.
//! Guardado à parte (people-recent.json), fora do contrato de contatos.

use serde::{Deserialize, Serialize};

use crate::contact::Contact;
use crate::naming::{ContactRow, NameOrder, SortBy, build_row};

pub const RECENT_LIMIT: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentEntry {
    pub id: String,
    /// Segundos Unix.
    pub time: i64,
}

/// Põe o contato no topo, sem repetir, e corta no limite.
pub fn touch(recent: &mut Vec<RecentEntry>, id: &str, time: i64) {
    recent.retain(|e| e.id != id);
    recent.insert(0, RecentEntry { id: id.to_string(), time });
    recent.truncate(RECENT_LIMIT);
}

/// Tira os que não existem mais.
pub fn prune(recent: &mut Vec<RecentEntry>, contacts: &[Contact]) {
    recent.retain(|e| contacts.iter().any(|c| c.id == e.id));
}

/// Lista gravada; o que não se consegue ler fica vazio.
pub fn parse_recent(text: &str) -> Vec<RecentEntry> {
    serde_json::from_str(text).unwrap_or_default()
}

pub fn serialize_recent(recent: &[RecentEntry]) -> String {
    serde_json::to_string_pretty(recent).unwrap_or_else(|_| "[]".to_string())
}

/// Linhas na ordem dos recentes, pulando quem não existe mais.
pub fn build_recent_rows(contacts: &[Contact], recent: &[RecentEntry], sort_by: SortBy, order: NameOrder) -> Vec<ContactRow> {
    recent
        .iter()
        .filter_map(|e| contacts.iter().find(|c| c.id == e.id))
        .map(|c| build_row(c, sort_by, order))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(recent: &[RecentEntry]) -> Vec<&str> {
        recent.iter().map(|e| e.id.as_str()).collect()
    }

    fn contact(id: &str, first: &str) -> Contact {
        Contact { id: id.into(), first_name: first.into(), ..Contact::default() }
    }

    #[test]
    fn touch_puts_the_contact_first_without_repeating() {
        let mut recent = Vec::new();
        touch(&mut recent, "a", 1);
        touch(&mut recent, "b", 2);
        touch(&mut recent, "a", 3);
        assert_eq!(ids(&recent), ["a", "b"]);
        assert_eq!(recent[0].time, 3);
    }

    #[test]
    fn touch_keeps_only_the_limit() {
        let mut recent = Vec::new();
        for i in 0..(RECENT_LIMIT + 5) {
            touch(&mut recent, &i.to_string(), i as i64);
        }
        assert_eq!(recent.len(), RECENT_LIMIT);
        assert_eq!(recent[0].id, (RECENT_LIMIT + 4).to_string());
    }

    #[test]
    fn prune_drops_deleted_contacts() {
        let mut recent = vec![RecentEntry { id: "a".into(), time: 1 }, RecentEntry { id: "x".into(), time: 2 }];
        prune(&mut recent, &[contact("a", "Ana")]);
        assert_eq!(ids(&recent), ["a"]);
    }

    #[test]
    fn parse_recent_round_trips_and_tolerates_garbage() {
        let recent = vec![RecentEntry { id: "a".into(), time: 10 }];
        assert_eq!(parse_recent(&serialize_recent(&recent)), recent);
        assert!(parse_recent("{oops").is_empty());
        assert!(parse_recent("").is_empty());
    }

    #[test]
    fn build_recent_rows_keeps_recent_order_and_skips_missing() {
        let contacts = vec![contact("a", "Ana"), contact("b", "Bruno")];
        let recent = vec![
            RecentEntry { id: "b".into(), time: 3 },
            RecentEntry { id: "gone".into(), time: 2 },
            RecentEntry { id: "a".into(), time: 1 },
        ];
        let rows = build_recent_rows(&contacts, &recent, SortBy::FirstName, NameOrder::FirstLast);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["Bruno", "Ana"]);
    }
}
