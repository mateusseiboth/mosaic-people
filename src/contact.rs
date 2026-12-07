//! O contato e o arquivo de contatos compartilhado com Telefone e Mensagens:
//!
//! ```json
//! {"version":1,"contacts":[{"id","first_name","last_name","company",
//!   "phones":[{"kind","number"}],"emails":[{"kind","address"}],
//!   "birthday":"AAAA-MM-DD"|"","notes","photo":"caminho"|"","favorite":bool}]}
//! ```

use serde::{Deserialize, Serialize};

pub const BOOK_VERSION: u32 = 1;

/// Tipos de telefone, na ordem do seletor. O último é o padrão.
pub const PHONE_KINDS: [&str; 4] = ["celular", "residencial", "comercial", "outro"];
/// Tipos de email, na ordem do seletor. O último é o padrão.
pub const EMAIL_KINDS: [&str; 3] = ["pessoal", "comercial", "outro"];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Phone {
    pub kind: String,
    pub number: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Email {
    pub kind: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub company: String,
    pub phones: Vec<Phone>,
    pub emails: Vec<Email>,
    /// "AAAA-MM-DD" ou "".
    pub birthday: String,
    pub notes: String,
    /// Caminho de uma imagem ou "".
    pub photo: String,
    pub favorite: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BookError {
    Invalid(String),
    UnsupportedVersion(u32),
}

impl std::fmt::Display for BookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "arquivo de contatos inválido: {reason}"),
            Self::UnsupportedVersion(version) => write!(f, "versão {version} do arquivo de contatos não suportada"),
        }
    }
}

#[derive(Deserialize)]
struct Book {
    version: u32,
    #[serde(default)]
    contacts: Vec<Contact>,
}

#[derive(Serialize)]
struct BookRef<'a> {
    version: u32,
    contacts: &'a [Contact],
}

/// Lê o arquivo de contatos. Texto vazio é uma lista vazia.
pub fn parse_book(text: &str) -> Result<Vec<Contact>, BookError> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let book: Book = serde_json::from_str(text).map_err(|e| BookError::Invalid(e.to_string()))?;
    if book.version != BOOK_VERSION {
        return Err(BookError::UnsupportedVersion(book.version));
    }
    Ok(book.contacts.into_iter().map(normalize_kinds).collect())
}

fn normalize_kinds(mut contact: Contact) -> Contact {
    for phone in &mut contact.phones {
        phone.kind = normalize_phone_kind(&phone.kind).to_string();
    }
    for email in &mut contact.emails {
        email.kind = normalize_email_kind(&email.kind).to_string();
    }
    contact
}

/// O arquivo de contatos, indentado.
pub fn serialize_book(contacts: &[Contact]) -> String {
    let book = BookRef { version: BOOK_VERSION, contacts };
    // Só strings, listas e booleanos: a serialização não tem como falhar.
    serde_json::to_string_pretty(&book).unwrap_or_default()
}

fn find_kind(kinds: &[&'static str], kind: &str) -> &'static str {
    let wanted = kind.trim().to_lowercase();
    kinds.iter().copied().find(|k| *k == wanted).unwrap_or("outro")
}

/// Um tipo de telefone conhecido; o resto vira "outro".
pub fn normalize_phone_kind(kind: &str) -> &'static str {
    find_kind(&PHONE_KINDS, kind)
}

/// Um tipo de email conhecido; o resto vira "outro".
pub fn normalize_email_kind(kind: &str) -> &'static str {
    find_kind(&EMAIL_KINDS, kind)
}

/// Identificador de contato a partir do relógio e de um contador.
pub fn build_id(nanos: u128, seq: u64) -> String {
    format!("{nanos:x}-{seq:x}")
}

/// Dá um id a quem chegou sem (escrito à mão ou por outro app).
pub fn ensure_ids(contacts: &mut [Contact], mut new_id: impl FnMut() -> String) {
    for contact in contacts.iter_mut().filter(|c| c.id.trim().is_empty()) {
        contact.id = new_id();
    }
}

/// Troca o contato de mesmo id ou acrescenta no fim.
pub fn upsert(contacts: &mut Vec<Contact>, contact: Contact) {
    match contacts.iter_mut().find(|c| c.id == contact.id) {
        Some(slot) => *slot = contact,
        None => contacts.push(contact),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "version": 1,
        "contacts": [{
            "id": "c1",
            "first_name": "Ágata",
            "last_name": "Moreira",
            "company": "Ateliê Moreira",
            "phones": [{"kind": "celular", "number": "+55 67 99988-1234"}],
            "emails": [{"kind": "pessoal", "address": "agata@exemplo.com.br"}],
            "birthday": "1990-03-15",
            "notes": "Prefere mensagens.",
            "photo": "/home/u/Imagens/agata.jpg",
            "favorite": true
        }]
    }"#;

    fn agata() -> Contact {
        Contact {
            id: "c1".into(),
            first_name: "Ágata".into(),
            last_name: "Moreira".into(),
            company: "Ateliê Moreira".into(),
            phones: vec![Phone { kind: "celular".into(), number: "+55 67 99988-1234".into() }],
            emails: vec![Email { kind: "pessoal".into(), address: "agata@exemplo.com.br".into() }],
            birthday: "1990-03-15".into(),
            notes: "Prefere mensagens.".into(),
            photo: "/home/u/Imagens/agata.jpg".into(),
            favorite: true,
        }
    }

    #[test]
    fn parse_book_reads_every_field_of_the_contract() {
        assert_eq!(parse_book(SAMPLE), Ok(vec![agata()]));
    }

    #[test]
    fn parse_book_fills_missing_fields_with_defaults() {
        let parsed = parse_book(r#"{"version":1,"contacts":[{"id":"a","first_name":"Ana"}]}"#).unwrap();
        let expected = Contact { id: "a".into(), first_name: "Ana".into(), ..Contact::default() };
        assert_eq!(parsed, vec![expected]);
    }

    #[test]
    fn parse_book_without_contacts_is_empty() {
        assert_eq!(parse_book(r#"{"version":1}"#), Ok(vec![]));
    }

    #[test]
    fn parse_book_normalizes_kinds() {
        let text = r#"{"version":1,"contacts":[{"id":"a",
            "phones":[{"kind":"Celular","number":"1"},{"kind":"fax","number":"2"}],
            "emails":[{"kind":"COMERCIAL","address":"a@b.c"},{"kind":"","address":"d@e.f"}]}]}"#;
        let c = &parse_book(text).unwrap()[0];
        let phone_kinds: Vec<&str> = c.phones.iter().map(|p| p.kind.as_str()).collect();
        let email_kinds: Vec<&str> = c.emails.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(phone_kinds, ["celular", "outro"]);
        assert_eq!(email_kinds, ["comercial", "outro"]);
    }

    #[test]
    fn parse_book_treats_blank_text_as_empty() {
        assert_eq!(parse_book(""), Ok(vec![]));
        assert_eq!(parse_book("  \n"), Ok(vec![]));
    }

    #[test]
    fn parse_book_rejects_other_versions() {
        assert_eq!(parse_book(r#"{"version":2,"contacts":[]}"#), Err(BookError::UnsupportedVersion(2)));
    }

    #[test]
    fn parse_book_rejects_broken_json() {
        assert!(matches!(parse_book("{\"version\":1,"), Err(BookError::Invalid(_))));
        assert!(matches!(parse_book("[]"), Err(BookError::Invalid(_))));
    }

    #[test]
    fn serialize_book_round_trips() {
        let contacts = vec![agata(), Contact { id: "c2".into(), first_name: "Bruno".into(), ..Contact::default() }];
        assert_eq!(parse_book(&serialize_book(&contacts)), Ok(contacts));
    }

    #[test]
    fn serialize_book_writes_exactly_the_contract_keys() {
        let value: serde_json::Value = serde_json::from_str(&serialize_book(&[agata()])).unwrap();
        assert_eq!(value["version"], 1);
        let contact = value["contacts"][0].as_object().unwrap();
        let mut keys: Vec<&str> = contact.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            ["birthday", "company", "emails", "favorite", "first_name", "id", "last_name", "notes", "phones", "photo"]
        );
        assert_eq!(value["contacts"][0]["phones"][0], serde_json::json!({"kind": "celular", "number": "+55 67 99988-1234"}));
        assert_eq!(value["contacts"][0]["emails"][0], serde_json::json!({"kind": "pessoal", "address": "agata@exemplo.com.br"}));
    }

    #[test]
    fn serialize_book_of_nothing_is_an_empty_list() {
        let value: serde_json::Value = serde_json::from_str(&serialize_book(&[])).unwrap();
        assert_eq!(value, serde_json::json!({"version": 1, "contacts": []}));
    }

    #[test]
    fn normalize_kinds_accept_case_and_spaces() {
        assert_eq!(normalize_phone_kind(" Residencial "), "residencial");
        assert_eq!(normalize_phone_kind("pager"), "outro");
        assert_eq!(normalize_email_kind("Pessoal"), "pessoal");
        assert_eq!(normalize_email_kind("celular"), "outro");
    }

    #[test]
    fn build_id_differs_by_counter_and_clock() {
        assert_ne!(build_id(1000, 1), build_id(1000, 2));
        assert_ne!(build_id(1000, 1), build_id(1001, 1));
        assert!(!build_id(0, 0).is_empty());
    }

    #[test]
    fn ensure_ids_fills_only_the_missing_ones() {
        let mut contacts = vec![
            Contact { id: "keep".into(), ..Contact::default() },
            Contact::default(),
            Contact { id: "  ".into(), ..Contact::default() },
        ];
        let mut n = 0;
        ensure_ids(&mut contacts, || {
            n += 1;
            format!("new{n}")
        });
        let ids: Vec<&str> = contacts.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["keep", "new1", "new2"]);
    }

    #[test]
    fn upsert_replaces_by_id_or_appends() {
        let mut contacts = vec![agata()];
        let renamed = Contact { first_name: "Agata".into(), ..agata() };
        upsert(&mut contacts, renamed.clone());
        assert_eq!(contacts, vec![renamed.clone()]);

        let other = Contact { id: "c9".into(), ..Contact::default() };
        upsert(&mut contacts, other.clone());
        assert_eq!(contacts, vec![renamed, other]);
    }
}
